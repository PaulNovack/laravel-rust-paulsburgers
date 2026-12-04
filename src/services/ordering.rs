use laravel::db::{self, values};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

use crate::models::{
    Menu, MenuItem, MenuModifier, MenuSpeechPhraseReplacement, MenuSpeechReplacement, Order, Restaurant,
    SpeechPhraseReplacement as GlobalSpeechPhraseReplacement, SpeechReplacement as GlobalSpeechReplacement,
};

mod parser;

const LIST_KEY: &str = "burgerjoint.shopping_list";
const ORDER_KEY: &str = "burgerjoint.order";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OrderLine {
    pub item_id: i64,
    pub name: String,
    pub size: Option<String>,
    pub quantity: u32,
    pub price: Decimal,
    pub add: Vec<String>,
    pub remove: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub customization_quantities: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patty_count: Option<u8>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OrderLineEdit {
    pub item_id: i64,
    pub size: Option<String>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
    #[serde(default)]
    pub customization_quantities: BTreeMap<String, u32>,
    #[serde(default)]
    pub patty_count: Option<u8>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShoppingListLine {
    pub name: String,
    pub quantity: u32,
}

#[derive(Serialize)]
pub struct RestaurantChoice {
    name: String,
    slug: String,
    menus: Vec<MenuChoice>,
}

#[derive(Serialize)]
pub struct MenuChoice {
    name: String,
    slug: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MenuDisplaySettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_display_id: Option<u8>,
    #[serde(default = "default_rotation_interval_seconds")]
    pub rotation_interval_seconds: u16,
    #[serde(default = "default_rotation_show_order")]
    pub rotation_show_order: bool,
    pub displays: Vec<MenuDisplay>,
}

fn default_rotation_interval_seconds() -> u16 {
    10
}

fn default_rotation_show_order() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuDisplayMode {
    #[default]
    Menu,
    Categorical,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MenuDisplay {
    pub id: u8,
    pub show_order: bool,
    #[serde(default)]
    pub mode: MenuDisplayMode,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub item_ids: Option<Vec<i64>>,
    #[serde(default)]
    pub category_order: Vec<String>,
}

pub struct MenuContext {
    pub restaurant: Restaurant,
    pub menu: Menu,
    pub tax_rate: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletePhraseCorrection {
    pub heard_phrase: String,
    pub replacement_phrase: String,
}

pub async fn restaurant_choices() -> laravel::Result<Vec<RestaurantChoice>> {
    let restaurants = Restaurant::query()
        .filter(Restaurant::active.eq(true))
        .order_by(Restaurant::name)
        .get()
        .await?;

    let mut choices = Vec::with_capacity(restaurants.len());
    for restaurant in restaurants {
        let menus = Menu::query()
            .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::active.eq(true))
            .order_by(Menu::name)
            .get()
            .await?
            .into_iter()
            .map(|menu| MenuChoice {
                name: menu.name,
                slug: menu.slug,
            })
            .collect();
        choices.push(RestaurantChoice {
            name: restaurant.name,
            slug: restaurant.slug,
            menus,
        });
    }

    Ok(choices)
}

pub async fn menu_context(restaurant_slug: &str, menu_slug: &str) -> laravel::Result<MenuContext> {
    let restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq(restaurant_slug) & Restaurant::active.eq(true))
        .first()
        .await?
        .or_abort(404)?;
    let menu = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq(menu_slug) & Menu::active.eq(true))
        .first()
        .await?
        .or_abort(404)?;
    let tax_rate = restaurant
        .tax_rate
        .to_string()
        .parse::<f64>()
        .map_err(std::io::Error::other)?;

    Ok(MenuContext {
        restaurant,
        menu,
        tax_rate,
    })
}

pub fn menu_display(menu: &Menu, display_id: u8) -> laravel::Result<Option<MenuDisplay>> {
    let Some(settings) = menu_display_settings(menu)? else {
        return Ok(None);
    };
    let display = settings
        .displays
        .into_iter()
        .find(|display| display.id == display_id)
        .or_abort(404)?;

    Ok(Some(display))
}

pub fn menu_display_settings(menu: &Menu) -> laravel::Result<Option<MenuDisplaySettings>> {
    menu.display_settings
        .as_ref()
        .map(|settings| serde_json::from_value(settings.clone()))
        .transpose()
        .map_err(Into::into)
}

pub fn order_display_id(menu: &Menu) -> laravel::Result<Option<u8>> {
    let Some(settings) = menu_display_settings(menu)? else {
        return Ok(Some(1));
    };
    let selected = settings
        .displays
        .iter()
        .find(|display| display.mode == MenuDisplayMode::Categorical)
        .map(|display| display.id)
        .or_else(|| {
            settings
                .order_display_id
                .filter(|id| settings.displays.iter().any(|display| display.id == *id))
        })
        .or_else(|| {
            settings
                .displays
                .iter()
                .find(|display| display.id == 1)
                .map(|display| display.id)
        })
        .or_else(|| settings.displays.first().map(|display| display.id));

    Ok(selected)
}

pub async fn menu(menu_id: i64) -> laravel::Result<Vec<MenuItem>> {
    db::table("menu_items")
        .filter(db::col("menu_id").eq(menu_id) & db::col("active").eq(true))
        .order_by(db::col("item_number"))
        .get()
        .await
}

pub async fn order(session: &Session, menu_id: i64) -> laravel::Result<Vec<OrderLine>> {
    let session_id = session.id();
    let Some(items) = db::table("order_states")
        .filter(db::col("session_id").eq(&session_id) & db::col("menu_id").eq(menu_id))
        .use_write_connection()
        .value::<String>("items")
        .await?
    else {
        let legacy_lines: Vec<OrderLine> = session.get(&order_key(menu_id)).unwrap_or_default();
        ensure_order_state(&session_id, menu_id, &legacy_lines).await?;
        return Ok(legacy_lines);
    };

    Ok(serde_json::from_str(&items)?)
}

pub async fn shopping_list(session: &Session, menu_id: i64) -> Vec<ShoppingListLine> {
    session.get(&list_key(menu_id)).unwrap_or_default()
}

pub async fn process_order_command(
    session: &Session,
    restaurant_id: i64,
    menu_id: i64,
    menu_name: &str,
    text: &str,
    customization_complete: bool,
    edit_line: Option<OrderLineEdit>,
) -> laravel::Result<(String, Vec<OrderLine>, Option<i64>, Vec<String>, Option<i64>)> {
    let session_id = session.id();
    let legacy_lines: Vec<OrderLine> = session.get(&order_key(menu_id)).unwrap_or_default();
    ensure_order_state(&session_id, menu_id, &legacy_lines).await?;

    db::transaction(async |_| {
        let items: String = db::table("order_states")
            .filter(db::col("session_id").eq(&session_id) & db::col("menu_id").eq(menu_id))
            .lock_for_update()
            .value("items")
            .await?
            .ok_or_else(|| std::io::Error::other("The order state row could not be loaded."))?;
        let mut lines: Vec<OrderLine> = serde_json::from_str(&items)?;
        let ordered_item_ids = lines.iter().map(|line| line.item_id).collect::<Vec<_>>();
        let vocabulary = order_vocabulary(menu_id).await?;

        match parser::parse_order(text, &vocabulary, &ordered_item_ids, customization_complete) {
            parser::ParsedOrderCommand::Clear if edit_line.is_some() => {
                Ok(("noop".to_owned(), lines, None, Vec::new(), None))
            }
            parser::ParsedOrderCommand::Clear => {
                let order_id = create_order_record(restaurant_id, menu_id, menu_name, "cancelled", &lines).await?;
                save_order_state(&session_id, menu_id, &[]).await?;
                Ok(("clear".to_owned(), Vec::new(), None, Vec::new(), order_id))
            }
            parser::ParsedOrderCommand::NeedsCustomization(item, groups) => {
                Ok(("customize".to_owned(), lines, Some(item.id), groups, None))
            }
            parser::ParsedOrderCommand::Noop => Ok(("noop".to_owned(), lines, None, Vec::new(), None)),
            parser::ParsedOrderCommand::Add(command) => {
                if let Some(edit_line) = &edit_line {
                    let Some(source_index) = lines.iter().position(|line| {
                        line.item_id == edit_line.item_id
                            && line.size == edit_line.size
                            && line.add == edit_line.add
                            && line.remove == edit_line.remove
                            && line.customization_quantities == edit_line.customization_quantities
                            && line.patty_count == edit_line.patty_count
                    }) else {
                        return Err(std::io::Error::other(
                            "This order item is no longer available to edit. Refresh the order and try again.",
                        )
                        .into());
                    };
                    if command.item.id != edit_line.item_id || command.item.size != edit_line.size {
                        return Err(
                            std::io::Error::other("The selected menu item does not match the order item.").into(),
                        );
                    }

                    let replacement = OrderLine {
                        item_id: command.item.id,
                        name: command.item.name,
                        size: command.item.size,
                        quantity: lines[source_index].quantity,
                        price: command.item.price.clone()
                            + Decimal::from(command.price_delta_cents) / Decimal::from(100),
                        add: command.add,
                        remove: if command.remove.is_empty() {
                            edit_line.remove.clone()
                        } else {
                            command.remove
                        },
                        customization_quantities: command.customization_quantities,
                        patty_count: None,
                    };
                    if let Some(target_index) = lines.iter().enumerate().find_map(|(index, line)| {
                        (index != source_index
                            && line.item_id == replacement.item_id
                            && line.size == replacement.size
                            && line.add == replacement.add
                            && line.remove == replacement.remove
                            && order_line_customizations_match(
                                line,
                                &replacement.customization_quantities,
                                &command.default_customization_quantities,
                            ))
                        .then_some(index)
                    }) {
                        lines[target_index].quantity =
                            lines[target_index].quantity.saturating_add(replacement.quantity);
                        lines[target_index].price = replacement.price;
                        lines.remove(source_index);
                    } else {
                        lines[source_index] = replacement;
                    }
                    save_order_state(&session_id, menu_id, &lines).await?;
                    return Ok(("update".to_owned(), lines, None, Vec::new(), None));
                }

                if let Some(line) = lines.iter_mut().find(|line| {
                    line.item_id == command.item.id
                        && line.size == command.item.size
                        && line.add == command.add
                        && line.remove == command.remove
                        && order_line_customizations_match(
                            line,
                            &command.customization_quantities,
                            &command.default_customization_quantities,
                        )
                }) {
                    line.quantity = line.quantity.saturating_add(command.quantity);
                    line.price =
                        command.item.price.clone() + Decimal::from(command.price_delta_cents) / Decimal::from(100);
                } else {
                    lines.push(OrderLine {
                        item_id: command.item.id,
                        name: command.item.name,
                        size: command.item.size,
                        quantity: command.quantity,
                        price: command.item.price.clone()
                            + Decimal::from(command.price_delta_cents) / Decimal::from(100),
                        add: command.add,
                        remove: command.remove,
                        customization_quantities: command.customization_quantities,
                        patty_count: None,
                    });
                }
                save_order_state(&session_id, menu_id, &lines).await?;
                Ok(("add".to_owned(), lines, None, Vec::new(), None))
            }
            parser::ParsedOrderCommand::Remove(_) if edit_line.is_some() => {
                Ok(("noop".to_owned(), lines, None, Vec::new(), None))
            }
            parser::ParsedOrderCommand::Remove(command) => {
                if !remove_order_quantity(&mut lines, &command) {
                    return Ok(("noop".to_owned(), lines, None, Vec::new(), None));
                }
                save_order_state(&session_id, menu_id, &lines).await?;
                Ok(("remove".to_owned(), lines, None, Vec::new(), None))
            }
        }
    })
    .await
}

fn remove_order_quantity(lines: &mut Vec<OrderLine>, command: &parser::ParsedItemCommand) -> bool {
    let mut remaining = command.quantity;
    let requested = remaining;
    let mut index = 0;

    while index < lines.len() && remaining > 0 {
        let matches = {
            let line = &lines[index];
            line.item_id == command.item.id
                && line.size == command.item.size
                && command.add.iter().all(|modifier| line.add.contains(modifier))
                && command.remove.iter().all(|modifier| line.remove.contains(modifier))
                && customization_quantities_match(
                    line,
                    &command.customization_quantities,
                    &command.default_customization_quantities,
                )
        };
        if !matches {
            index += 1;
            continue;
        }

        let removed = lines[index].quantity.min(remaining);
        lines[index].quantity -= removed;
        remaining -= removed;
        if lines[index].quantity == 0 {
            lines.remove(index);
        } else {
            index += 1;
        }
    }

    remaining < requested
}

fn customization_quantities_match(
    line: &OrderLine,
    requested: &BTreeMap<String, u32>,
    defaults: &BTreeMap<String, u32>,
) -> bool {
    requested.iter().all(|(name, requested_quantity)| {
        line_customization_quantity(line, name, defaults) == Some(*requested_quantity)
    })
}

fn order_line_customizations_match(
    line: &OrderLine,
    requested: &BTreeMap<String, u32>,
    defaults: &BTreeMap<String, u32>,
) -> bool {
    defaults
        .keys()
        .chain(requested.keys())
        .chain(line.customization_quantities.keys())
        .all(|name| {
            let expected = requested.get(name).or_else(|| defaults.get(name)).copied().unwrap_or(0);
            line_customization_quantity(line, name, defaults) == Some(expected)
        })
}

fn line_customization_quantity(line: &OrderLine, name: &str, defaults: &BTreeMap<String, u32>) -> Option<u32> {
    line.customization_quantities
        .get(name)
        .copied()
        .or_else(|| {
            let normalized = parser::normalize(name);
            (normalized.contains("beef") && (normalized.contains("paddy") || normalized.contains("patty")))
                .then(|| line.patty_count.map(u32::from))
                .flatten()
        })
        .or_else(|| defaults.get(name).copied())
}

pub async fn clear_order(
    session: &Session,
    restaurant_id: i64,
    menu_id: i64,
    menu_name: &str,
) -> laravel::Result<Option<i64>> {
    finalize_order(session, restaurant_id, menu_id, menu_name, "cancelled", false).await
}

pub async fn submit_order(
    session: &Session,
    restaurant_id: i64,
    menu_id: i64,
    menu_name: &str,
) -> laravel::Result<i64> {
    finalize_order(session, restaurant_id, menu_id, menu_name, "submitted", true)
        .await?
        .ok_or_else(|| laravel::Error::msg("A submitted order must have an ID."))
}

async fn finalize_order(
    session: &Session,
    restaurant_id: i64,
    menu_id: i64,
    menu_name: &str,
    status: &str,
    require_items: bool,
) -> laravel::Result<Option<i64>> {
    let session_id = session.id();
    let legacy_lines: Vec<OrderLine> = session.get(&order_key(menu_id)).unwrap_or_default();
    ensure_order_state(&session_id, menu_id, &legacy_lines).await?;

    db::transaction(async |_| {
        let items: String = db::table("order_states")
            .filter(db::col("session_id").eq(&session_id) & db::col("menu_id").eq(menu_id))
            .lock_for_update()
            .value("items")
            .await?
            .ok_or_else(|| std::io::Error::other("The order state row could not be loaded."))?;
        let lines: Vec<OrderLine> = serde_json::from_str(&items)?;
        if require_items && lines.is_empty() {
            return Err(laravel::abort_with(422, "There are no items to submit."));
        }

        let order_id = create_order_record(restaurant_id, menu_id, menu_name, status, &lines).await?;
        save_order_state(&session_id, menu_id, &[]).await?;
        Ok(order_id)
    })
    .await
}

async fn create_order_record(
    restaurant_id: i64,
    menu_id: i64,
    menu_name: &str,
    status: &str,
    lines: &[OrderLine],
) -> laravel::Result<Option<i64>> {
    if lines.is_empty() {
        return Ok(None);
    }

    let order = create!(Order {
        restaurant_id,
        menu_id,
        menu_name,
        status,
        items: serde_json::to_value(lines)?,
    })
    .await?;

    Ok(Some(order.id))
}

pub async fn clear_shopping_list(session: &Session, menu_id: i64) -> Vec<ShoppingListLine> {
    session.put(&list_key(menu_id), Vec::<ShoppingListLine>::new());
    Vec::new()
}

pub async fn process_list_command(
    session: &Session,
    menu_id: i64,
    text: &str,
) -> laravel::Result<(String, Vec<ShoppingListLine>)> {
    let key = list_key(menu_id);
    let keywords = keywords("list").await?;
    let terms = quantity_terms().await?;
    match parser::parse_list(text, &keywords, &terms) {
        parser::ParsedListCommand::Clear => {
            session.put(&key, Vec::<ShoppingListLine>::new());
            Ok(("clear".to_owned(), Vec::new()))
        }
        parser::ParsedListCommand::Noop => Ok(("noop".to_owned(), shopping_list(session, menu_id).await)),
        parser::ParsedListCommand::Add { name, quantity } => {
            let mut items = shopping_list(session, menu_id).await;
            let name_key = parser::normalize(&name);
            if let Some(item) = items.iter_mut().find(|item| parser::normalize(&item.name) == name_key) {
                item.quantity = item.quantity.saturating_add(quantity);
            } else {
                items.push(ShoppingListLine {
                    name: title_case(&name),
                    quantity,
                });
            }
            session.put(&key, &items);
            Ok(("add".to_owned(), items))
        }
        parser::ParsedListCommand::Remove { name, quantity } => {
            let mut items = shopping_list(session, menu_id).await;
            let name_key = parser::normalize(&name);
            let Some(index) = items.iter().position(|item| parser::normalize(&item.name) == name_key) else {
                return Ok(("noop".to_owned(), items));
            };
            if items[index].quantity <= quantity {
                items.remove(index);
            } else {
                items[index].quantity -= quantity;
            }
            session.put(&key, &items);
            Ok(("remove".to_owned(), items))
        }
    }
}

pub async fn complete_phrase_corrections(menu_id: i64) -> laravel::Result<Vec<CompletePhraseCorrection>> {
    let mut corrections = GlobalSpeechPhraseReplacement::query()
        .order_by(GlobalSpeechPhraseReplacement::id)
        .get()
        .await?
        .into_iter()
        .map(|replacement| CompletePhraseCorrection {
            heard_phrase: replacement.heard_phrase,
            replacement_phrase: replacement.replacement_phrase,
        })
        .collect::<Vec<_>>();
    for replacement in MenuSpeechPhraseReplacement::query()
        .filter(MenuSpeechPhraseReplacement::menu_id.eq(menu_id))
        .order_by(MenuSpeechPhraseReplacement::id)
        .get()
        .await?
        .into_iter()
        .map(|replacement| CompletePhraseCorrection {
            heard_phrase: replacement.heard_phrase,
            replacement_phrase: replacement.replacement_phrase,
        })
    {
        let heard_phrase = parser::normalize(&replacement.heard_phrase);
        if let Some(index) = corrections
            .iter()
            .position(|shared| parser::normalize(&shared.heard_phrase) == heard_phrase)
        {
            corrections[index] = replacement;
        } else {
            corrections.push(replacement);
        }
    }

    Ok(corrections)
}

async fn order_vocabulary(menu_id: i64) -> laravel::Result<parser::OrderVocabulary> {
    let order_keywords = keywords("order").await?;
    let quantity_terms = quantity_terms().await?;
    let size_keywords = keywords("order_size").await?;
    let modifier_keywords = keywords("order_modifier").await?;
    let shared_modifiers = shared_modifiers().await?;
    let menu_modifiers = MenuModifier::query()
        .filter(MenuModifier::menu_id.eq(menu_id))
        .order_by(MenuModifier::name)
        .get()
        .await?
        .into_iter()
        .map(|modifier| parser::Modifier {
            name: modifier.name,
            aliases: modifier.aliases,
        })
        .collect();
    let mut speech_replacements = GlobalSpeechReplacement::query()
        .order_by(GlobalSpeechReplacement::id)
        .get()
        .await?
        .into_iter()
        .map(|replacement| parser::SpeechReplacement {
            heard_phrase: replacement.heard_phrase,
            replacement_phrase: replacement.replacement_phrase,
        })
        .collect::<Vec<_>>();
    for replacement in MenuSpeechReplacement::query()
        .filter(MenuSpeechReplacement::menu_id.eq(menu_id))
        .order_by(MenuSpeechReplacement::id)
        .get()
        .await?
        .into_iter()
        .map(|replacement| parser::SpeechReplacement {
            heard_phrase: replacement.heard_phrase,
            replacement_phrase: replacement.replacement_phrase,
        })
    {
        let heard_phrase = parser::normalize(&replacement.heard_phrase);
        if let Some(index) = speech_replacements
            .iter()
            .position(|shared| parser::normalize(&shared.heard_phrase) == heard_phrase)
        {
            speech_replacements[index] = replacement;
        } else {
            speech_replacements.push(replacement);
        }
    }
    let speech_phrase_replacements = complete_phrase_corrections(menu_id)
        .await?
        .into_iter()
        .map(|correction| parser::SpeechPhraseReplacement {
            heard_phrase: correction.heard_phrase,
            replacement_phrase: correction.replacement_phrase,
        })
        .collect();
    let items = menu(menu_id).await?;
    let item_customizations = items
        .iter()
        .filter_map(|item| {
            item.customization_groups
                .as_ref()
                .map(|groups| (item.id, groups.clone()))
        })
        .map(|(item_id, groups)| {
            let groups = serde_json::from_value::<Vec<parser::CustomizationGroup>>(groups).map_err(|error| {
                std::io::Error::other(format!("Invalid customization groups for menu item {item_id}: {error}"))
            })?;
            Ok((item_id, groups))
        })
        .collect::<std::result::Result<HashMap<_, _>, std::io::Error>>()?;

    Ok(parser::OrderVocabulary {
        order_keywords,
        quantity_terms,
        size_keywords,
        modifier_keywords,
        shared_modifiers,
        menu_modifiers,
        speech_replacements,
        speech_phrase_replacements,
        items,
        item_customizations,
    })
}

async fn keywords(context: &str) -> laravel::Result<Vec<parser::Keyword>> {
    db::table("command_keywords")
        .filter(db::col("context").eq(context))
        .select(["action", "phrase"])
        .order_by(db::col("id"))
        .get()
        .await
}

async fn quantity_terms() -> laravel::Result<Vec<parser::QuantityTerm>> {
    db::table("quantity_terms").order_by(db::col("id")).get().await
}

async fn shared_modifiers() -> laravel::Result<Vec<parser::Modifier>> {
    db::table("menu_toppings")
        .select(["name", "aliases"])
        .order_by(db::col("id"))
        .get()
        .await
}

async fn ensure_order_state(session_id: &str, menu_id: i64, lines: &[OrderLine]) -> laravel::Result<()> {
    let items = serde_json::to_string(lines)?;
    db::table("order_states")
        .insert_or_ignore(values! {
            session_id: session_id,
            menu_id: menu_id,
            items: items,
        })
        .await?;

    Ok(())
}

fn order_key(menu_id: i64) -> String {
    format!("{ORDER_KEY}.{menu_id}")
}

async fn save_order_state(session_id: &str, menu_id: i64, lines: &[OrderLine]) -> laravel::Result<()> {
    let items = serde_json::to_string(lines)?;
    db::table("order_states")
        .filter(db::col("session_id").eq(session_id) & db::col("menu_id").eq(menu_id))
        .update(values! { items: items })
        .await?;

    Ok(())
}

fn list_key(menu_id: i64) -> String {
    format!("{LIST_KEY}.{menu_id}")
}

fn title_case(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
