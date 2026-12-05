use laravel::db::{self, seeder, values};
use laravel::model::create;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::models::User;
use crate::services::ordering::MenuDisplaySettings;

mod menu_data_files {
    include!(concat!(env!("OUT_DIR"), "/menu_data_files.rs"));
}

pub fn embedded_menu_data_files() -> &'static [(&'static str, &'static str)] {
    menu_data_files::MENU_DATA_FILES
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    menu().await?;

    Ok(())
}

#[derive(Deserialize)]
struct MenuData {
    tax_rate: f64,
    restaurant_name: String,
    restaurant_slug: String,
    menu_name: String,
    menu_slug: String,
    toppings: Vec<String>,
    #[serde(default)]
    modifier_aliases: std::collections::HashMap<String, Vec<String>>,
    #[serde(default)]
    speech_replacements: Vec<MenuSpeechReplacementData>,
    #[serde(default)]
    speech_phrase_replacements: Vec<MenuSpeechPhraseReplacementData>,
    #[serde(default)]
    item_customizations_enabled: bool,
    #[serde(default)]
    customization_groups: BTreeMap<String, CustomizationGroupData>,
    #[serde(default)]
    category_customizations: std::collections::HashMap<String, Vec<CustomizationGroupData>>,
    #[serde(default)]
    display_settings: Option<MenuDisplaySettings>,
    #[serde(default)]
    menu_settings: Option<MenuMenuSettings>,
    items: std::collections::BTreeMap<String, MenuDataItem>,
}

#[derive(Deserialize)]
struct MenuMenuSettings {
    #[serde(default = "default_active")]
    active: bool,
    primary_color: String,
    accent_color: String,
    background_color: String,
    surface_color: String,
    #[serde(default = "default_menu_text_color")]
    category_text_color: String,
    #[serde(default = "default_menu_text_color")]
    item_name_text_color: String,
    layout: String,
    #[serde(default = "default_item_columns")]
    item_columns: i8,
    #[serde(default = "default_customization_group_font_scale")]
    customization_group_font_scale: String,
}

#[derive(Clone, Deserialize, Serialize)]
struct CustomizationGroupData {
    name: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    min_selections: usize,
    max_selections: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    item_ids: Option<Vec<i64>>,
    options: Vec<CustomizationOptionData>,
}

#[derive(Clone, Deserialize, Serialize)]
struct CustomizationOptionData {
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    price_delta_cents: i64,
    #[serde(default)]
    allow_multiple: bool,
    #[serde(default)]
    min_quantity: u32,
    #[serde(default = "default_customization_max_quantity")]
    max_quantity: u32,
}

fn default_customization_max_quantity() -> u32 {
    1
}

#[derive(Deserialize)]
struct MenuSpeechReplacementData {
    heard_phrase: String,
    replacement_phrase: String,
}

#[derive(Deserialize)]
struct MenuSpeechPhraseReplacementData {
    heard_phrase: String,
    replacement_phrase: String,
}

#[derive(Deserialize)]
struct MenuDataItem {
    id: i64,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    category: String,
    #[serde(default)]
    description: Option<String>,
    size: Option<String>,
    #[serde(default)]
    order_in_group: Option<i64>,
    #[serde(default)]
    image_filename: Option<String>,
    #[serde(default = "default_image_display_size")]
    image_display_size: String,
    #[serde(default)]
    image_as_background: Option<bool>,
    price: f64,
    toppings: Option<Vec<String>>,
    #[serde(default)]
    aliases: Option<Vec<String>>,
    #[serde(default)]
    customization_groups: Option<Vec<CustomizationGroupData>>,
    #[serde(default)]
    customization_group_ids: Option<Vec<String>>,
    #[serde(default = "default_active")]
    active: bool,
}

#[seeder]
pub async fn menu() -> laravel::Result<()> {
    seed_menus(None).await
}

pub async fn load_menu(restaurant_slug: &str, menu_slug: &str) -> laravel::Result<()> {
    seed_menus(Some((restaurant_slug, menu_slug))).await
}

async fn seed_menus(filter: Option<(&str, &str)>) -> laravel::Result<()> {
    let item_numbers = restaurant_item_numbers()?;
    let mut matched_menu = filter.is_none();
    for (filename, menu_json) in menu_data_files::MENU_DATA_FILES {
        let data: MenuData = serde_json::from_str(menu_json)
            .map_err(|error| std::io::Error::other(format!("Could not parse {filename}: {error}")))?;
        if let Some((restaurant_slug, menu_slug)) = filter {
            if data.restaurant_slug != restaurant_slug || data.menu_slug != menu_slug {
                continue;
            }
            matched_menu = true;
        }
        let mut group_orders = HashMap::<(&str, i64), &str>::new();
        for item in data.items.values() {
            if let Some(order) = item.order_in_group {
                if order < 1 {
                    return Err(std::io::Error::other(format!(
                        "Menu item `{}` has a non-positive category order.",
                        item.name
                    ))
                    .into());
                }
                if let Some(duplicate_name) = group_orders.insert((item.category.as_str(), order), &item.name) {
                    return Err(std::io::Error::other(format!(
                        "Category `{}` has duplicate order {order} for `{duplicate_name}` and `{}`.",
                        item.category, item.name
                    ))
                    .into());
                }
            }
        }
        let tax_rate = data.tax_rate.to_string().parse::<laravel::numeric::Decimal>()?;
        let restaurant_slug = data.restaurant_slug.clone();
        let menu_settings = data.menu_settings.as_ref();

        db::table("restaurants")
            .upsert(
                values! {
                    name: data.restaurant_name.clone(),
                    slug: data.restaurant_slug.clone(),
                    tax_rate: tax_rate,
                    active: true,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                ["slug"],
                ["name", "tax_rate", "active"],
            )
            .await?;

        let restaurant_id: i64 = db::table("restaurants")
            .filter(db::col("slug").eq(&data.restaurant_slug))
            .value("id")
            .await?
            .ok_or_else(|| std::io::Error::other("The seeded restaurant could not be found."))?;

        db::table("menus")
            .upsert(
                values! {
                    restaurant_id: restaurant_id,
                    name: data.menu_name.clone(),
                    slug: data.menu_slug.clone(),
                    active: menu_settings.is_none_or(|settings| settings.active),
                    primary_color: menu_settings.map_or("#C2410C", |settings| &settings.primary_color),
                    accent_color: menu_settings.map_or("#FFEDD5", |settings| &settings.accent_color),
                    background_color: menu_settings.map_or("#FAFAFA", |settings| &settings.background_color),
                    surface_color: menu_settings.map_or("#FFFFFF", |settings| &settings.surface_color),
                    category_text_color: menu_settings.map_or("#18181B", |settings| &settings.category_text_color),
                    item_name_text_color: menu_settings.map_or("#18181B", |settings| &settings.item_name_text_color),
                    layout: menu_settings.map_or("classic", |settings| &settings.layout),
                    item_columns: menu_settings.map_or(3, |settings| settings.item_columns),
                    customization_group_font_scale: menu_settings
                        .map_or("small", |settings| &settings.customization_group_font_scale),
                    display_settings: data.display_settings.as_ref().map(serde_json::to_value).transpose()?,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                ["restaurant_id", "slug"],
                [
                    "name",
                    "active",
                    "primary_color",
                    "accent_color",
                    "background_color",
                    "surface_color",
                    "category_text_color",
                    "item_name_text_color",
                    "layout",
                    "item_columns",
                    "customization_group_font_scale",
                    "display_settings",
                ],
            )
            .await?;

        let menu_id: i64 = db::table("menus")
            .filter(db::col("restaurant_id").eq(restaurant_id) & db::col("slug").eq(&data.menu_slug))
            .value("id")
            .await?
            .ok_or_else(|| std::io::Error::other("The seeded menu could not be found."))?;

        let topping_rows = data
            .toppings
            .iter()
            .map(|name| {
                let aliases = data
                    .modifier_aliases
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| vec![name.to_lowercase()]);
                let aliases = serde_json::json!(aliases);
                values! { name: name, aliases: aliases }
            })
            .collect::<Vec<_>>();

        if !topping_rows.is_empty() {
            db::table("menu_toppings")
                .upsert(topping_rows, ["name"], ["aliases"])
                .await?;
        }

        let menu_modifier_rows = data
            .toppings
            .iter()
            .map(|name| {
                let aliases = data
                    .modifier_aliases
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| vec![name.to_lowercase()]);
                let aliases = serde_json::json!(aliases);
                values! {
                    menu_id: menu_id,
                    name: name,
                    aliases: aliases,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();

        if !menu_modifier_rows.is_empty() {
            db::table("menu_modifiers")
                .upsert(menu_modifier_rows, ["menu_id", "name"], ["aliases", "updated_at"])
                .await?;
        }

        let speech_replacement_rows = data
            .speech_replacements
            .iter()
            .map(|replacement| {
                values! {
                    menu_id: menu_id,
                    heard_phrase: replacement.heard_phrase.clone(),
                    replacement_phrase: replacement.replacement_phrase.clone(),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();

        if !speech_replacement_rows.is_empty() {
            db::table("menu_speech_replacements")
                .upsert(
                    speech_replacement_rows,
                    ["menu_id", "heard_phrase"],
                    ["replacement_phrase", "updated_at"],
                )
                .await?;
        }

        let speech_phrase_replacement_rows = data
            .speech_phrase_replacements
            .iter()
            .map(|replacement| {
                let replacement_phrase =
                    remap_item_number(&replacement.replacement_phrase, &restaurant_slug, &item_numbers);
                values! {
                    menu_id: menu_id,
                    heard_phrase: replacement.heard_phrase.clone(),
                    replacement_phrase: replacement_phrase,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();

        if !speech_phrase_replacement_rows.is_empty() {
            db::table("menu_speech_phrase_replacements")
                .upsert(
                    speech_phrase_replacement_rows,
                    ["menu_id", "heard_phrase"],
                    ["replacement_phrase", "updated_at"],
                )
                .await?;
        }

        let item_customizations_enabled = data.item_customizations_enabled;
        let reusable_customization_groups = data.customization_groups;
        let category_customizations = data.category_customizations.clone();
        let items = data
            .items
            .into_values()
            .map(|item| {
                let image_as_background = item.image_as_background.unwrap_or(false);
                let item_number = item_numbers
                    .get(&(restaurant_slug.clone(), item.id))
                    .copied()
                    .ok_or_else(|| {
                        std::io::Error::other(format!(
                            "No item number assigned to {} menu item {}",
                            restaurant_slug, item.id
                        ))
                    })?;
                let mut aliases = item.aliases.unwrap_or_else(|| vec![item.name.clone()]);
                for alias in &mut aliases {
                    if alias == &format!("number {}", item.id) {
                        *alias = format!("number {item_number}");
                    } else if alias == &format!("#{}", item.id) {
                        *alias = format!("#{item_number}");
                    }
                }
                for alias in [format!("number {item_number}"), format!("#{item_number}")] {
                    if !aliases.iter().any(|existing| existing.eq_ignore_ascii_case(&alias)) {
                        aliases.push(alias);
                    }
                }
                let aliases = serde_json::json!(aliases);
                let toppings = serde_json::json!(item.toppings.unwrap_or_default());
                let price = format!("{:.2}", item.price).parse::<laravel::numeric::Decimal>()?;
                let category_customization_groups = category_customizations.get(&item.category).and_then(|groups| {
                    let groups = groups
                        .iter()
                        .filter(|group| match &group.item_ids {
                            Some(item_ids) => item_ids.contains(&item.id),
                            None => true,
                        })
                        .cloned()
                        .map(|mut group| {
                            group.item_ids = None;
                            group
                        })
                        .collect::<Vec<_>>();
                    (!groups.is_empty()).then_some(groups)
                });
                let customization_groups = match item.customization_groups {
                    Some(groups) => Some(groups),
                    None => match item.customization_group_ids {
                        Some(group_ids) => Some(
                            group_ids
                                .into_iter()
                                .map(|group_id| {
                                    reusable_customization_groups.get(&group_id).cloned().ok_or_else(|| {
                                        std::io::Error::other(format!(
                                            "Missing customization group `{group_id}` assigned to menu item {}.",
                                            item.id
                                        ))
                                    })
                                })
                                .collect::<Result<Vec<_>, _>>()?,
                        ),
                        None => category_customization_groups.or_else(|| item_customizations_enabled.then(Vec::new)),
                    },
                }
                .map(serde_json::to_value)
                .transpose()?;

                Ok(values! {
                    id: item.id,
                    item_number: item_number,
                    menu_id: menu_id,
                    name: item.name,
                    kind: item.kind,
                    category: item.category,
                    description: item.description,
                    size: item.size,
                    order_in_group: item.order_in_group,
                    image_filename: item.image_filename,
                    image_display_size: item.image_display_size,
                    image_as_background: image_as_background,
                    price: price,
                    customization_groups: customization_groups,
                    toppings: toppings,
                    aliases: aliases,
                    active: item.active,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                })
            })
            .collect::<laravel::Result<Vec<_>>>()?;

        db::table("menu_items")
            .filter(db::col("menu_id").eq(menu_id))
            .update(values! { active: false })
            .await?;

        db::table("menu_items")
            .upsert(
                items,
                ["id"],
                [
                    "menu_id",
                    "item_number",
                    "name",
                    "kind",
                    "category",
                    "description",
                    "size",
                    "order_in_group",
                    "image_filename",
                    "image_display_size",
                    "image_as_background",
                    "price",
                    "customization_groups",
                    "toppings",
                    "aliases",
                    "active",
                ],
            )
            .await?;
    }

    if let Some((restaurant_slug, menu_slug)) = filter.filter(|_| !matched_menu) {
        return Err(std::io::Error::other(format!(
            "No embedded menu found for restaurant `{restaurant_slug}` and menu `{menu_slug}`."
        ))
        .into());
    }

    let command_keywords = [
        ("order", "add", "add"),
        ("order", "add", "adding"),
        ("order", "add", "and"),
        ("order", "add", "and at"),
        ("order", "add", "also"),
        ("order", "add", "plus"),
        ("order", "add", "yeah"),
        ("order", "add", "yep"),
        ("order", "add", "ok"),
        ("order", "add", "okay"),
        ("order", "add", "uh"),
        ("order", "add", "um"),
        ("order", "add", "please"),
        ("order", "add", "then"),
        ("order", "add", "at"),
        ("order", "add", "i want"),
        ("order", "add", "i like"),
        ("order", "add", "i like to"),
        ("order", "add", "i'd like"),
        ("order", "add", "i'd like to"),
        ("order", "add", "give me"),
        ("order", "add", "get me"),
        ("order", "add", "gimme"),
        ("order", "add", "include"),
        ("order", "add", "i would like"),
        ("order", "add", "i would like to"),
        ("order", "add", "i'll have"),
        ("order", "add", "can i get"),
        ("order", "add", "could i have"),
        ("order", "add", "may i have"),
        ("order", "add", "i need"),
        ("order", "remove", "remove"),
        ("order", "remove", "delete"),
        ("order", "remove", "drop"),
        ("order", "remove", "minus"),
        ("order", "remove", "take off"),
        ("order", "remove", "i don't want"),
        ("order", "remove", "cancel"),
        ("order", "clear", "clear order"),
        ("order", "clear", "clear my order"),
        ("order", "clear", "clear all orders"),
        ("order", "clear", "cancel all orders"),
        ("order", "clear", "cancel order"),
        ("list", "add", "add"),
        ("list", "add", "add to my list"),
        ("list", "add", "put on my list"),
        ("list", "add", "i need"),
        ("list", "add", "i want"),
        ("list", "remove", "remove"),
        ("list", "remove", "delete"),
        ("list", "remove", "drop"),
        ("list", "clear", "clear list"),
        ("list", "clear", "clear my list"),
        ("list", "clear", "reset list"),
        ("order_size", "regular", "regular"),
        ("order_size", "large", "large"),
        ("order_size", "cup", "cup"),
        ("order_size", "bowl", "bowl"),
        ("order_modifier", "with", "with"),
        ("order_modifier", "with", "extra"),
        ("order_modifier", "without", "without"),
        ("order_modifier", "without", "no"),
        ("order_modifier", "without", "hold"),
    ]
    .into_iter()
    .map(|(context, action, phrase)| {
        values! {
            context: context,
            action: action,
            phrase: phrase,
        }
    })
    .collect::<Vec<_>>();

    db::table("command_keywords")
        .upsert(command_keywords, ["context", "phrase"], ["action"])
        .await?;

    let mut quantity_terms = [
        ("a", 1),
        ("an", 1),
        ("another", 1),
        ("some", 1),
        ("one", 1),
        ("two", 2),
        ("to", 2),
        ("too", 2),
        ("couple", 2),
        ("a couple", 2),
        ("three", 3),
        ("four", 4),
        ("for", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
        ("ten", 10),
        ("eleven", 11),
        ("twelve", 12),
        ("dozen", 12),
        ("thirteen", 13),
        ("fourteen", 14),
        ("fifteen", 15),
        ("sixteen", 16),
        ("seventeen", 17),
        ("eighteen", 18),
        ("nineteen", 19),
        ("twenty", 20),
    ]
    .into_iter()
    .map(|(phrase, quantity)| (phrase.to_owned(), quantity))
    .collect::<Vec<_>>();

    let units = [
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
    ];
    let tens = [
        ("twenty", 20),
        ("thirty", 30),
        ("forty", 40),
        ("fifty", 50),
        ("sixty", 60),
        ("seventy", 70),
        ("eighty", 80),
        ("ninety", 90),
    ];
    for (tens_word, tens_value) in tens {
        for (unit_word, unit_value) in units {
            quantity_terms.push((format!("{tens_word} {unit_word}"), tens_value + unit_value));
        }
    }

    let quantity_terms = quantity_terms
        .into_iter()
        .map(|(phrase, quantity)| values! { phrase: phrase, quantity: quantity })
        .collect::<Vec<_>>();

    db::table("quantity_terms")
        .upsert(quantity_terms, ["phrase"], ["quantity"])
        .await?;

    Ok(())
}

fn restaurant_item_numbers() -> laravel::Result<HashMap<(String, i64), i64>> {
    let mut item_ids = HashMap::<String, BTreeSet<i64>>::new();
    for (filename, menu_json) in menu_data_files::MENU_DATA_FILES {
        let data: MenuData = serde_json::from_str(menu_json)
            .map_err(|error| std::io::Error::other(format!("Could not parse {filename}: {error}")))?;
        item_ids
            .entry(data.restaurant_slug)
            .or_default()
            .extend(data.items.into_values().map(|item| item.id));
    }

    Ok(item_ids
        .into_iter()
        .flat_map(|(restaurant_slug, ids)| {
            ids.into_iter()
                .enumerate()
                .map(move |(index, id)| ((restaurant_slug.clone(), id), index as i64 + 1))
        })
        .collect())
}

fn remap_item_number(phrase: &str, restaurant_slug: &str, item_numbers: &HashMap<(String, i64), i64>) -> String {
    let mut words = phrase.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    for index in 0..words.len() {
        let number_index = if matches!(words[index].as_str(), "number" | "no") {
            index + 1
        } else if words[index].starts_with('#') {
            index
        } else {
            continue;
        };
        let Some(token) = words.get(number_index) else {
            continue;
        };
        let (prefix, number) = token
            .strip_prefix('#')
            .map_or(("", token.as_str()), |number| ("#", number));
        let digits_len = number.chars().take_while(char::is_ascii_digit).count();
        let Ok(source_id) = number[..digits_len].parse::<i64>() else {
            continue;
        };
        let Some(item_number) = item_numbers.get(&(restaurant_slug.to_owned(), source_id)) else {
            continue;
        };
        words[number_index] = format!("{prefix}{item_number}{}", &number[digits_len..]);
    }
    words.join(" ")
}

fn default_active() -> bool {
    true
}

fn default_item_columns() -> i8 {
    3
}

fn default_customization_group_font_scale() -> String {
    "small".to_owned()
}

fn default_menu_text_color() -> String {
    "#18181B".to_owned()
}

fn default_image_display_size() -> String {
    "off".to_owned()
}
