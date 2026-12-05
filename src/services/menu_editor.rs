use laravel::db::{self, values};
use laravel::model::update;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::models::{Menu, MenuItem, Restaurant};
use crate::services::ordering::{MenuDisplayMode, MenuDisplaySettings};

#[derive(Clone, Deserialize, Serialize)]
pub struct MenuDocument {
    pub tax_rate: f64,
    pub restaurant_name: String,
    pub restaurant_slug: String,
    pub menu_name: String,
    pub menu_slug: String,
    #[serde(default)]
    pub toppings: Vec<String>,
    #[serde(default)]
    pub modifier_aliases: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub speech_replacements: Vec<SpeechReplacement>,
    #[serde(default)]
    pub speech_phrase_replacements: Vec<SpeechReplacement>,
    #[serde(default)]
    pub item_customizations_enabled: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub customization_groups: BTreeMap<String, CustomizationGroup>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub category_customizations: HashMap<String, Vec<LegacyCategoryCustomizationGroup>>,
    #[serde(default)]
    pub display_settings: Option<MenuDisplaySettings>,
    #[serde(default)]
    pub menu_settings: Option<MenuSettings>,
    #[serde(default)]
    pub items: BTreeMap<String, MenuDocumentItem>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct MenuDocumentItem {
    pub id: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub category: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_in_group: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_filename: Option<String>,
    #[serde(default = "default_image_display_size")]
    pub image_display_size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_as_background: Option<bool>,
    pub price: f64,
    #[serde(default)]
    pub toppings: Option<Vec<String>>,
    #[serde(default)]
    pub aliases: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customization_groups: Option<Vec<CustomizationGroup>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub customization_group_ids: Vec<String>,
    #[serde(default = "default_active")]
    pub active: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct SpeechReplacement {
    pub heard_phrase: String,
    pub replacement_phrase: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct CustomizationGroup {
    pub name: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub read_options_aloud: bool,
    #[serde(default)]
    pub min_selections: usize,
    #[serde(default)]
    pub max_selections: Option<usize>,
    pub options: Vec<CustomizationOption>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct LegacyCategoryCustomizationGroup {
    #[serde(flatten)]
    pub group: CustomizationGroup,
    #[serde(default)]
    pub item_ids: Option<Vec<i64>>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct CustomizationOption {
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub price_delta_cents: i64,
    #[serde(default)]
    pub allow_multiple: bool,
    #[serde(default)]
    pub min_quantity: u32,
    #[serde(default = "default_customization_max_quantity")]
    pub max_quantity: u32,
}

fn default_customization_max_quantity() -> u32 {
    1
}

#[derive(Clone, Deserialize, Serialize)]
pub struct MenuSettings {
    #[serde(default = "default_active")]
    pub active: bool,
    pub primary_color: String,
    pub accent_color: String,
    pub background_color: String,
    pub surface_color: String,
    #[serde(default = "default_menu_text_color")]
    pub category_text_color: String,
    #[serde(default = "default_menu_text_color")]
    pub item_name_text_color: String,
    #[serde(default = "default_item_label_background_color")]
    pub item_label_background_color: String,
    #[serde(default = "default_item_label_background_mode")]
    pub item_label_background_mode: String,
    #[serde(default = "default_display_item_number")]
    pub display_item_number: bool,
    #[serde(default = "default_menu_font_id")]
    pub order_panel_font: i16,
    #[serde(default = "default_menu_font_id")]
    pub other_panel_font: i16,
    pub layout: String,
    #[serde(default = "default_item_columns")]
    pub item_columns: i8,
    #[serde(default = "default_speech_display_scale")]
    pub speech_display_scale: String,
    #[serde(default = "default_customization_group_font_scale")]
    pub customization_group_font_scale: String,
}

pub fn document(restaurant: &Restaurant, menu: &Menu) -> laravel::Result<MenuDocument> {
    let path = source_path(restaurant, menu)?;
    let mut document = if path.exists() {
        let contents = fs::read_to_string(path)?;
        serde_json::from_str::<MenuDocument>(&contents)?
    } else {
        MenuDocument {
            tax_rate: restaurant
                .tax_rate
                .to_string()
                .parse::<f64>()
                .map_err(std::io::Error::other)?,
            restaurant_name: restaurant.name.clone(),
            restaurant_slug: restaurant.slug.clone(),
            menu_name: menu.name.clone(),
            menu_slug: menu.slug.clone(),
            toppings: Vec::new(),
            modifier_aliases: HashMap::new(),
            speech_replacements: Vec::new(),
            speech_phrase_replacements: Vec::new(),
            item_customizations_enabled: false,
            customization_groups: BTreeMap::new(),
            category_customizations: HashMap::new(),
            display_settings: menu.display_settings.clone().map(serde_json::from_value).transpose()?,
            menu_settings: None,
            items: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    };

    document.menu_settings = Some(MenuSettings {
        active: menu.active,
        primary_color: menu.primary_color.clone(),
        accent_color: menu.accent_color.clone(),
        background_color: menu.background_color.clone(),
        surface_color: menu.surface_color.clone(),
        category_text_color: menu.category_text_color.clone(),
        item_name_text_color: menu.item_name_text_color.clone(),
        item_label_background_color: menu.item_label_background_color.clone(),
        item_label_background_mode: menu.item_label_background_mode.clone(),
        display_item_number: menu.display_item_number,
        order_panel_font: menu.order_panel_font,
        other_panel_font: menu.other_panel_font,
        layout: menu.layout.clone(),
        item_columns: menu.item_columns,
        speech_display_scale: menu.speech_display_scale.clone(),
        customization_group_font_scale: menu.customization_group_font_scale.clone(),
    });
    migrate_customization_groups(&mut document);

    Ok(document)
}

pub async fn update_item_image(
    restaurant: &Restaurant,
    menu: &Menu,
    mut menu_item: MenuItem,
    filename: &str,
) -> laravel::Result<Option<String>> {
    if menu_item.menu_id != Some(menu.id) {
        return Err(laravel::abort(404));
    }
    if !crate::services::menu_item_images::is_valid_filename(filename) {
        return Err(std::io::Error::other("The generated image filename is invalid.").into());
    }

    let mut document = document(restaurant, menu)?;
    let item_document = document
        .items
        .get_mut(&menu_item.id.to_string())
        .ok_or(laravel::abort(404))?;
    let old_filename = item_document.image_filename.replace(filename.to_owned());
    let image_as_background = item_document.image_as_background.unwrap_or(true);
    item_document.image_as_background = Some(image_as_background);
    let image_display_size = if item_document.image_display_size == "off" {
        "64px".to_owned()
    } else {
        item_document.image_display_size.clone()
    };
    item_document.image_display_size = image_display_size.clone();
    let source = source_path(restaurant, menu)?;
    let previous_contents = source.exists().then(|| fs::read(&source)).transpose()?;
    let contents = serde_json::to_vec_pretty(&document)?;
    write_atomically(&source, &contents)?;

    if let Err(error) = update!(menu_item {
        image_filename: Some(filename.to_owned()),
        image_display_size,
        image_as_background
    })
    .await
    {
        let rollback = restore_source(&source, previous_contents);
        return match rollback {
            Ok(()) => Err(error),
            Err(rollback_error) => Err(std::io::Error::other(format!(
                "Could not save the image metadata ({error}) or restore {} ({rollback_error}).",
                source.display()
            ))
            .into()),
        };
    }

    Ok(old_filename)
}

pub async fn save(restaurant: &Restaurant, menu: &Menu, mut document: MenuDocument) -> laravel::Result<()> {
    migrate_customization_groups(&mut document);
    let source = source_path(restaurant, menu)?;
    let previous_contents = source.exists().then(|| fs::read(&source)).transpose()?;
    let source_item_ids = match previous_contents.as_deref() {
        Some(contents) => serde_json::from_slice::<MenuDocument>(contents)?
            .items
            .values()
            .map(|item| item.id)
            .collect(),
        None => HashSet::new(),
    };

    if let Some(settings) = &mut document.display_settings {
        let categorical_display_id = settings
            .displays
            .iter()
            .filter(|display| display.mode == MenuDisplayMode::Categorical)
            .map(|display| display.id)
            .collect::<Vec<_>>();
        if let [display_id] = categorical_display_id.as_slice() {
            if let Some(display) = settings.displays.iter_mut().find(|display| display.id == *display_id) {
                display.show_order = true;
            }
            settings.order_display_id = Some(*display_id);
        }
    }

    let restaurant_menu_ids = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id))
        .get()
        .await?
        .into_iter()
        .map(|menu| menu.id)
        .collect::<Vec<_>>();
    let mut restaurant_items = Vec::new();
    for restaurant_menu_id in &restaurant_menu_ids {
        restaurant_items.extend(
            MenuItem::query()
                .filter(MenuItem::menu_id.eq(Some(*restaurant_menu_id)))
                .get()
                .await?,
        );
    }
    let existing_ids = restaurant_items
        .iter()
        .filter(|item| item.menu_id == Some(menu.id))
        .map(|item| item.id)
        .collect::<std::collections::HashSet<_>>();
    let mut item_numbers = restaurant_items
        .iter()
        .map(|item| (item.id, item.item_number))
        .collect::<HashMap<_, _>>();
    let mut next_item_number = item_numbers.values().copied().max().unwrap_or(0);
    let stale_item_ids = document
        .items
        .values()
        .filter_map(|item| {
            (item.id > 0 && !existing_ids.contains(&item.id) && source_item_ids.contains(&item.id)).then_some(item.id)
        })
        .collect::<HashSet<_>>();

    validate(&document, restaurant, menu, &existing_ids, &stale_item_ids)?;
    if Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq(&document.menu_slug))
        .get()
        .await?
        .iter()
        .any(|candidate| candidate.id != menu.id)
    {
        let mut errors = laravel::validation::InvalidInput::new();
        errors.add(
            "document.menu_slug",
            "A menu with this slug already exists for the restaurant.",
        );
        return Err(errors.into());
    }

    let mut next_id = db::table("menu_items").max("id").await?.unwrap_or(0);
    let mut normalized_items = BTreeMap::new();
    let mut normalized_item_ids = HashMap::new();
    for (_, mut item) in std::mem::take(&mut document.items) {
        if item.id <= 0 || stale_item_ids.contains(&item.id) {
            let temporary_id = item.id;
            next_id += 1;
            next_item_number += 1;
            item.id = next_id;
            item_numbers.insert(item.id, next_item_number);
            normalized_item_ids.insert(temporary_id, item.id);
        }
        normalized_items.insert(item.id.to_string(), item);
    }
    document.items = normalized_items;
    let new_item_ids = normalized_item_ids
        .iter()
        .filter_map(|(temporary_id, item_id)| (*temporary_id <= 0).then_some(*item_id))
        .collect::<HashSet<_>>();
    let item_categories = document
        .items
        .values()
        .map(|item| (item.id, item.category.clone()))
        .collect::<HashMap<_, _>>();
    if let Some(settings) = &mut document.display_settings {
        let item_ids = item_categories.keys().copied().collect::<HashSet<_>>();
        for display in &mut settings.displays {
            if let Some(display_item_ids) = &mut display.item_ids {
                for item_id in display_item_ids.iter_mut() {
                    if let Some(normalized_id) = normalized_item_ids.get(item_id) {
                        *item_id = *normalized_id;
                    }
                }
                display_item_ids.retain(|item_id| item_ids.contains(item_id));
                let displayed_categories = display_item_ids
                    .iter()
                    .filter_map(|item_id| item_categories.get(item_id))
                    .cloned()
                    .collect::<HashSet<_>>();
                display_item_ids.extend(document.items.values().filter_map(|item| {
                    (new_item_ids.contains(&item.id) && displayed_categories.contains(&item.category))
                        .then_some(item.id)
                }));
                display_item_ids.sort_unstable();
                display_item_ids.dedup();
            }
        }
    }
    let contents = serde_json::to_vec_pretty(&document)?;
    write_atomically(&source, &contents)?;

    if let Err(error) = sync_database(restaurant, menu, &document, &item_numbers).await {
        let rollback = restore_source(&source, previous_contents);
        return match rollback {
            Ok(()) => Err(error),
            Err(rollback_error) => Err(std::io::Error::other(format!(
                "Could not save menu data to the database ({error}) or restore {} ({rollback_error}).",
                source.display()
            ))
            .into()),
        };
    }

    Ok(())
}

fn migrate_customization_groups(document: &mut MenuDocument) {
    let mut item_group_overrides = HashSet::new();
    for item in document.items.values_mut() {
        if !item.customization_group_ids.is_empty() {
            item_group_overrides.insert(item.id);
        }
        if let Some(groups) = item.customization_groups.take() {
            item_group_overrides.insert(item.id);
            for (index, group) in groups.into_iter().enumerate() {
                let id = unique_customization_group_id(
                    &document.customization_groups,
                    &format!("legacy-item-{}-{}-{}", item.id, index + 1, group.name),
                );
                document.customization_groups.insert(id.clone(), group);
                item.customization_group_ids.push(id);
            }
        }
    }

    for (category, groups) in std::mem::take(&mut document.category_customizations) {
        for (index, legacy_group) in groups.into_iter().enumerate() {
            let target_item_ids = legacy_group.item_ids.map_or_else(
                || {
                    document
                        .items
                        .values()
                        .filter(|item| item.category == category)
                        .map(|item| item.id)
                        .collect::<HashSet<_>>()
                },
                |item_ids| item_ids.into_iter().collect(),
            );
            let id = unique_customization_group_id(
                &document.customization_groups,
                &format!("legacy-category-{category}-{}-{}", index + 1, legacy_group.group.name),
            );
            document.customization_groups.insert(id.clone(), legacy_group.group);
            for item in document.items.values_mut() {
                if !item_group_overrides.contains(&item.id)
                    && item.category == category
                    && target_item_ids.contains(&item.id)
                {
                    item.customization_group_ids.push(id.clone());
                }
            }
        }
    }

    for item in document.items.values_mut() {
        let mut assigned_groups = HashSet::new();
        item.customization_group_ids
            .retain(|group_id| assigned_groups.insert(group_id.clone()));
    }
}

fn unique_customization_group_id(groups: &BTreeMap<String, CustomizationGroup>, base: &str) -> String {
    let mut normalized = String::new();
    let mut separator = false;
    for character in base.chars() {
        if character.is_ascii_alphanumeric() {
            normalized.push(character.to_ascii_lowercase());
            separator = false;
        } else if !separator && !normalized.is_empty() {
            normalized.push('-');
            separator = true;
        }
    }
    while normalized.ends_with('-') {
        normalized.pop();
    }
    if normalized.is_empty() {
        normalized.push_str("customization-group");
    }

    let base_id = normalized;
    let mut id = base_id.clone();
    let mut suffix = 2;
    while groups.contains_key(&id) {
        id = format!("{base_id}-{suffix}");
        suffix += 1;
    }
    id
}

fn validate(
    document: &MenuDocument,
    restaurant: &Restaurant,
    menu: &Menu,
    existing_ids: &std::collections::HashSet<i64>,
    stale_item_ids: &HashSet<i64>,
) -> laravel::Result<()> {
    let mut errors = laravel::validation::InvalidInput::new();
    if document.restaurant_slug != restaurant.slug {
        errors.add(
            "document.restaurant_slug",
            "The restaurant slug cannot be changed here.",
        );
    }
    if document.restaurant_name.trim().is_empty() || document.restaurant_name.len() > 255 {
        errors.add(
            "document.restaurant_name",
            "Enter a restaurant name of at most 255 characters.",
        );
    }
    if !document.tax_rate.is_finite() || !(0.0..=1.0).contains(&document.tax_rate) {
        errors.add("document.tax_rate", "The tax rate must be between 0 and 1.");
    }
    if document.menu_name.trim().is_empty() || document.menu_name.len() > 255 {
        errors.add("document.menu_name", "Enter a menu name of at most 255 characters.");
    }
    if document.menu_slug.trim().is_empty()
        || document.menu_slug.len() > 255
        || !document
            .menu_slug
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    {
        errors.add(
            "document.menu_slug",
            "The menu slug may contain only letters, numbers, hyphens, and underscores.",
        );
    }
    if document.items.len() > 500 {
        errors.add("document.items", "A menu cannot contain more than 500 items.");
    }
    if document.toppings.len() > 200 {
        errors.add(
            "document.toppings",
            "A menu cannot contain more than 200 condiments or toppings.",
        );
    }
    for (index, topping) in document.toppings.iter().enumerate() {
        if topping.trim().is_empty() || topping.len() > 255 {
            errors.add(
                format!("document.toppings.{index}"),
                "Each condiment or topping needs a name of at most 255 characters.",
            );
        }
        if document.toppings[..index]
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(topping))
        {
            errors.add(
                format!("document.toppings.{index}"),
                "Condiment and topping names must be unique.",
            );
        }
    }
    for (topping, aliases) in &document.modifier_aliases {
        if !document.toppings.contains(topping) {
            errors.add(
                format!("document.modifier_aliases.{topping}"),
                "Aliases must belong to a condiment or topping on this menu.",
            );
        }
        if aliases.len() > 100 || aliases.iter().any(|alias| alias.trim().is_empty() || alias.len() > 255) {
            errors.add(
                format!("document.modifier_aliases.{topping}"),
                "Each modifier may have up to 100 non-empty aliases of at most 255 characters.",
            );
        }
    }
    if document.customization_groups.len() > 500 {
        errors.add(
            "document.customization_groups",
            "A menu can have at most 500 reusable customization groups.",
        );
    }
    for (group_id, group) in &document.customization_groups {
        if group_id.is_empty()
            || group_id.len() > 255
            || !group_id
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
        {
            errors.add(
                format!("document.customization_groups.{group_id}"),
                "Customization group IDs may contain only letters, numbers, hyphens, and underscores.",
            );
        }
        validate_customization_groups(
            &mut errors,
            format!("document.customization_groups.{group_id}"),
            std::slice::from_ref(group),
        );
    }
    for (key, item) in &document.items {
        if item.customization_group_ids.len() > 100 {
            errors.add(
                format!("document.items.{key}.customization_group_ids"),
                "A menu item may use at most 100 customization groups.",
            );
        }
        let mut group_ids = HashSet::new();
        for group_id in &item.customization_group_ids {
            if !document.customization_groups.contains_key(group_id) {
                errors.add(
                    format!("document.items.{key}.customization_group_ids"),
                    "Every assigned customization group must exist on this menu.",
                );
                break;
            }
            if !group_ids.insert(group_id) {
                errors.add(
                    format!("document.items.{key}.customization_group_ids"),
                    "A menu item cannot use the same customization group more than once.",
                );
                break;
            }
        }
    }
    if let Some(settings) = &document.display_settings {
        if !(1..=300).contains(&settings.rotation_interval_seconds) {
            errors.add(
                "document.display_settings.rotation_interval_seconds",
                "The screen rotation interval must be between 1 and 300 seconds.",
            );
        }
        if settings.displays.len() > 10 {
            errors.add(
                "document.display_settings.displays",
                "A menu can have at most 10 screens.",
            );
        }
        let mut display_ids = HashSet::new();
        let item_ids = document.items.values().map(|item| item.id).collect::<HashSet<_>>();
        if settings
            .order_display_id
            .is_some_and(|order_display_id| !settings.displays.iter().any(|display| display.id == order_display_id))
        {
            errors.add(
                "document.display_settings.order_display_id",
                "The order display must be a configured screen.",
            );
        }
        for (index, display) in settings.displays.iter().enumerate() {
            let field = format!("document.display_settings.displays.{index}");
            if display.id == 0 || !display_ids.insert(display.id) {
                errors.add(
                    format!("{field}.id"),
                    "Display IDs must be unique numbers from 1 to 255.",
                );
            }
            if display.categories.len() > 500
                || display
                    .categories
                    .iter()
                    .any(|category| category.trim().is_empty() || category.len() > 255)
            {
                errors.add(
                    format!("{field}.categories"),
                    "Display categories must contain up to 500 non-empty names of at most 255 characters.",
                );
            }
            let mut category_order = HashSet::new();
            if display.category_order.len() > 500
                || display.category_order.iter().any(|category| {
                    category.trim().is_empty() || category.len() > 255 || !category_order.insert(category)
                })
            {
                errors.add(
                    format!("{field}.category_order"),
                    "Category order must contain up to 500 unique, non-empty names of at most 255 characters.",
                );
            }
            if let Some(display_item_ids) = &display.item_ids {
                let mut unique_item_ids = HashSet::new();
                if display_item_ids.len() > 500
                    || display_item_ids
                        .iter()
                        .any(|item_id| !item_ids.contains(item_id) || !unique_item_ids.insert(*item_id))
                {
                    errors.add(
                        format!("{field}.item_ids"),
                        "Display item assignments must contain unique IDs for items on this menu.",
                    );
                }
            }
            if settings
                .displays
                .iter()
                .filter(|display| display.mode == MenuDisplayMode::Categorical)
                .count()
                > 1
            {
                errors.add(
                    "document.display_settings.displays",
                    "A menu can have only one categorical screen.",
                );
            }
        }
    }
    let mut group_orders = HashMap::<(&str, i64), Vec<&str>>::new();
    for (key, item) in &document.items {
        if let Some(order) = item.order_in_group {
            if order < 1 {
                errors.add(
                    format!("document.items.{key}.order_in_group"),
                    "Order in category must be a positive whole number.",
                );
            } else {
                group_orders
                    .entry((item.category.as_str(), order))
                    .or_default()
                    .push(key.as_str());
            }
        }
        if item
            .image_filename
            .as_deref()
            .is_some_and(|filename| !crate::services::menu_item_images::is_valid_filename(filename))
        {
            errors.add(
                format!("document.items.{key}.image_filename"),
                "The image filename must be a UUID-based WebP filename.",
            );
        }
        if !matches!(
            item.image_display_size.as_str(),
            "off" | "32px" | "64px" | "96px" | "128px" | "212px" | "256px"
        ) {
            errors.add(
                format!("document.items.{key}.image_display_size"),
                "Choose Off or one of the available image display sizes.",
            );
        }
        for (field, values) in [("toppings", &item.toppings), ("aliases", &item.aliases)] {
            if values.as_ref().is_some_and(|values| {
                values.len() > 100 || values.iter().any(|value| value.trim().is_empty() || value.len() > 255)
            }) {
                errors.add(
                    format!("document.items.{key}.{field}"),
                    "Each item may have up to 100 non-empty values of at most 255 characters.",
                );
            }
        }
        if let Some(groups) = &item.customization_groups {
            validate_customization_groups(
                &mut errors,
                format!("document.items.{key}.customization_groups"),
                groups,
            );
        }
    }
    for item_keys in group_orders.values().filter(|item_keys| item_keys.len() > 1) {
        for item_key in item_keys {
            errors.add(
                format!("document.items.{item_key}.order_in_group"),
                "Each category order number must be unique.",
            );
        }
    }
    if let Some(settings) = &document.menu_settings {
        for (field, color) in [
            ("primary_color", settings.primary_color.as_str()),
            ("accent_color", settings.accent_color.as_str()),
            ("background_color", settings.background_color.as_str()),
            ("surface_color", settings.surface_color.as_str()),
            ("category_text_color", settings.category_text_color.as_str()),
            ("item_name_text_color", settings.item_name_text_color.as_str()),
            (
                "item_label_background_color",
                settings.item_label_background_color.as_str(),
            ),
        ] {
            if color.len() != 7
                || !color.starts_with('#')
                || !color[1..].chars().all(|character| character.is_ascii_hexdigit())
            {
                errors.add(
                    format!("document.menu_settings.{field}"),
                    "Enter a six-digit hexadecimal color.",
                );
            }
        }
        if !matches!(settings.item_label_background_mode.as_str(), "color" | "overlay") {
            errors.add(
                "document.menu_settings.item_label_background_mode",
                "Choose a colored background or transparent text overlay.",
            );
        }
        if settings.layout.trim().is_empty() || settings.layout.len() > 100 {
            errors.add(
                "document.menu_settings.layout",
                "Enter a layout name of at most 100 characters.",
            );
        }
        if !(2..=6).contains(&settings.item_columns) {
            errors.add(
                "document.menu_settings.item_columns",
                "Choose between 2 and 6 item columns.",
            );
        }
        if !matches!(
            settings.speech_display_scale.as_str(),
            "x-small" | "small" | "medium" | "large" | "x-large" | "normal"
        ) {
            errors.add(
                "document.menu_settings.speech_display_scale",
                "Choose x-small, small, medium, large, or x-large menu text and tile sizes.",
            );
        }
        if !matches!(
            settings.customization_group_font_scale.as_str(),
            "x-small" | "small" | "medium" | "large" | "x-large"
        ) {
            errors.add(
                "document.menu_settings.customization_group_font_scale",
                "Choose x-small, small, medium, large, or x-large customization group text.",
            );
        }
        for (field, font_id) in [
            ("order_panel_font", settings.order_panel_font),
            ("other_panel_font", settings.other_panel_font),
        ] {
            if !(0..=100).contains(&font_id) {
                errors.add(
                    format!("document.menu_settings.{field}"),
                    "Choose a font from the available options.",
                );
            }
        }
    } else {
        errors.add("document.menu_settings", "Menu settings are required.");
    }
    for (key, item) in &document.items {
        if key != &item.id.to_string() {
            errors.add(format!("document.items.{key}.id"), "The item ID must match its key.");
        }
        if item.id > 0 && !existing_ids.contains(&item.id) && !stale_item_ids.contains(&item.id) {
            errors.add(
                format!("document.items.{key}.id"),
                "An item ID cannot be changed or moved from another menu.",
            );
        }
        if item.name.trim().is_empty()
            || item.name.len() > 255
            || item.kind.trim().is_empty()
            || item.kind.len() > 255
            || item.category.trim().is_empty()
            || item.category.len() > 255
        {
            errors.add(
                format!("document.items.{key}"),
                "Each item needs a name, type, and category of at most 255 characters.",
            );
        }
        if !item.price.is_finite() || !(0.0..=999_999.99).contains(&item.price) {
            errors.add(
                format!("document.items.{key}.price"),
                "The item price must be between 0 and 999999.99.",
            );
        }
        if item.description.as_ref().is_some_and(|value| value.len() > 5000)
            || item.size.as_ref().is_some_and(|value| value.len() > 255)
        {
            errors.add(
                format!("document.items.{key}"),
                "Descriptions may contain at most 5000 characters and sizes at most 255.",
            );
        }
    }
    let slug_is_safe = |slug: &str| {
        !slug.is_empty()
            && slug
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    };
    if !slug_is_safe(&restaurant.slug) {
        errors.add(
            "document.restaurant_slug",
            "The restaurant slug contains unsupported characters.",
        );
    }
    if !slug_is_safe(&menu.slug) {
        errors.add(
            "document.menu_slug",
            "The current menu slug contains unsupported characters.",
        );
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}

fn validate_customization_groups(
    errors: &mut laravel::validation::InvalidInput,
    field: String,
    groups: &[CustomizationGroup],
) {
    if groups.len() > 100 {
        errors.add(field, "A menu section can have at most 100 choice groups.");
        return;
    }
    for (group_index, group) in groups.iter().enumerate() {
        let group_field = format!("{field}.{group_index}");
        if group.name.trim().is_empty() || group.name.len() > 255 {
            errors.add(
                format!("{group_field}.name"),
                "Each choice group needs a name of at most 255 characters.",
            );
        }
        if group.options.len() > 200 {
            errors.add(
                format!("{group_field}.options"),
                "A choice group can have at most 200 options.",
            );
            continue;
        }
        if group.min_selections > group.options.len()
            || group
                .max_selections
                .is_some_and(|maximum| maximum < group.min_selections)
        {
            errors.add(
                group_field.clone(),
                "Minimum choices must fit the available options, and maximum cannot be below minimum.",
            );
        }
        for (option_index, option) in group.options.iter().enumerate() {
            let option_field = format!("{group_field}.options.{option_index}");
            if option.name.trim().is_empty() || option.name.len() > 255 {
                errors.add(
                    format!("{option_field}.name"),
                    "Each choice needs a name of at most 255 characters.",
                );
            }
            if option.aliases.len() > 100
                || option
                    .aliases
                    .iter()
                    .any(|alias| alias.trim().is_empty() || alias.len() > 255)
            {
                errors.add(
                    format!("{option_field}.aliases"),
                    "Each choice may have up to 100 non-empty aliases of at most 255 characters.",
                );
            }
            if !(-999_999..=999_999).contains(&option.price_delta_cents) {
                errors.add(
                    format!("{option_field}.price_delta_cents"),
                    "A choice price adjustment must be between -999999 and 999999 cents.",
                );
            }
            if option.min_quantity > option.max_quantity || option.max_quantity > 100 {
                errors.add(
                    format!("{option_field}.max_quantity"),
                    "A quantity range must be ordered and cannot exceed 100.",
                );
            }
        }
    }
}

async fn sync_database(
    restaurant: &Restaurant,
    menu: &Menu,
    document: &MenuDocument,
    item_numbers: &HashMap<i64, i64>,
) -> laravel::Result<()> {
    let tax_rate = document.tax_rate.to_string().parse::<Decimal>()?;
    let menu_settings = document
        .menu_settings
        .as_ref()
        .ok_or_else(|| std::io::Error::other("Menu settings are missing."))?;
    let display_settings = document
        .display_settings
        .as_ref()
        .map(serde_json::to_value)
        .transpose()?;

    db::transaction(async |tx| {
        db::table("restaurants")
            .filter(db::col("id").eq(restaurant.id))
            .update(values! {
                name: document.restaurant_name.clone(),
                tax_rate: tax_rate,
                updated_at: laravel::now(),
            })
            .await?;
        db::table("menus")
            .filter(db::col("id").eq(menu.id))
            .update(values! {
                name: document.menu_name.clone(),
                slug: document.menu_slug.clone(),
                active: menu_settings.active,
                primary_color: menu_settings.primary_color.clone(),
                accent_color: menu_settings.accent_color.clone(),
                background_color: menu_settings.background_color.clone(),
                surface_color: menu_settings.surface_color.clone(),
                category_text_color: menu_settings.category_text_color.clone(),
                item_name_text_color: menu_settings.item_name_text_color.clone(),
                item_label_background_color: menu_settings.item_label_background_color.clone(),
                item_label_background_mode: menu_settings.item_label_background_mode.clone(),
                display_item_number: menu_settings.display_item_number,
                order_panel_font: menu_settings.order_panel_font,
                other_panel_font: menu_settings.other_panel_font,
                layout: menu_settings.layout.clone(),
                item_columns: menu_settings.item_columns,
                speech_display_scale: menu_settings.speech_display_scale.clone(),
                customization_group_font_scale: menu_settings.customization_group_font_scale.clone(),
                display_settings: display_settings.clone(),
                updated_at: laravel::now(),
            })
            .await?;

        db::query!(tx, "UPDATE menu_items SET active = false WHERE menu_id = {menu.id}")
            .statement()
            .await?;

        let mut item_rows = Vec::with_capacity(document.items.len());
        for item in document.items.values() {
            let item_number = item_numbers.get(&item.id).copied().unwrap_or(item.id);
            let image_as_background = item.image_as_background.unwrap_or(false);
            let aliases = item.aliases.clone().unwrap_or_else(|| vec![item.name.clone()]);
            let mut aliases = aliases
                .into_iter()
                .map(|alias| remap_item_alias(alias, item.id, item_number))
                .collect::<Vec<_>>();
            for alias in [format!("number {item_number}"), format!("#{item_number}")] {
                if !aliases.iter().any(|existing| existing.eq_ignore_ascii_case(&alias)) {
                    aliases.push(alias);
                }
            }
            let customization_groups = item
                .customization_group_ids
                .iter()
                .map(|group_id| {
                    document.customization_groups.get(group_id).cloned().ok_or_else(|| {
                        std::io::Error::other(format!(
                            "Missing customization group `{group_id}` assigned to menu item {}.",
                            item.id
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let customization_groups = (!customization_groups.is_empty()).then_some(customization_groups);
            let price = format!("{:.2}", item.price).parse::<Decimal>()?;
            item_rows.push(values! {
                id: item.id,
                item_number: item_number,
                menu_id: menu.id,
                name: item.name.clone(),
                kind: item.kind.clone(),
                category: item.category.clone(),
                description: item.description.clone(),
                size: item.size.clone(),
                order_in_group: item.order_in_group,
                image_filename: item.image_filename.clone(),
                image_display_size: item.image_display_size.clone(),
                image_as_background: image_as_background,
                price: price,
                customization_groups: customization_groups.map(serde_json::to_value).transpose()?,
                toppings: serde_json::json!(item.toppings.clone().unwrap_or_default()),
                aliases: serde_json::json!(aliases),
                active: item.active,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            });
        }
        if !item_rows.is_empty() {
            db::table("menu_items")
                .upsert(
                    item_rows,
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
                        "updated_at",
                    ],
                )
                .await?;
        }

        let topping_rows = document
            .toppings
            .iter()
            .map(|name| {
                let aliases = document
                    .modifier_aliases
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| vec![name.to_lowercase()]);
                values! { name: name.clone(), aliases: serde_json::json!(aliases) }
            })
            .collect::<Vec<_>>();
        if !topping_rows.is_empty() {
            db::table("menu_toppings")
                .upsert(topping_rows, ["name"], ["aliases"])
                .await?;
        }

        db::table("menu_modifiers")
            .filter(db::col("menu_id").eq(menu.id))
            .delete()
            .await?;
        let modifier_rows = document
            .toppings
            .iter()
            .map(|name| {
                let aliases = document
                    .modifier_aliases
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| vec![name.to_lowercase()]);
                values! {
                    menu_id: menu.id,
                    name: name.clone(),
                    aliases: serde_json::json!(aliases),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();
        if !modifier_rows.is_empty() {
            db::table("menu_modifiers").insert(modifier_rows).await?;
        }

        db::table("menu_speech_replacements")
            .filter(db::col("menu_id").eq(menu.id))
            .delete()
            .await?;
        let replacement_rows = document
            .speech_replacements
            .iter()
            .map(|replacement| {
                values! {
                    menu_id: menu.id,
                    heard_phrase: replacement.heard_phrase.clone(),
                    replacement_phrase: replacement.replacement_phrase.clone(),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();
        if !replacement_rows.is_empty() {
            db::table("menu_speech_replacements").insert(replacement_rows).await?;
        }

        db::table("menu_speech_phrase_replacements")
            .filter(db::col("menu_id").eq(menu.id))
            .delete()
            .await?;
        let phrase_replacement_rows = document
            .speech_phrase_replacements
            .iter()
            .map(|replacement| {
                values! {
                    menu_id: menu.id,
                    heard_phrase: replacement.heard_phrase.clone(),
                    replacement_phrase: remap_item_number(&replacement.replacement_phrase, item_numbers),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                }
            })
            .collect::<Vec<_>>();
        if !phrase_replacement_rows.is_empty() {
            db::table("menu_speech_phrase_replacements")
                .insert(phrase_replacement_rows)
                .await?;
        }

        Ok(())
    })
    .await
}

fn source_path(restaurant: &Restaurant, menu: &Menu) -> laravel::Result<PathBuf> {
    let directory = menu_directory();
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        if entry.path().extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let Ok(contents) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&contents) else {
            continue;
        };
        if value.get("restaurant_slug").and_then(Value::as_str) == Some(&restaurant.slug)
            && value.get("menu_slug").and_then(Value::as_str) == Some(&menu.slug)
        {
            return Ok(entry.path());
        }
    }

    let path = directory.join(format!("admin-{}-{}.json", restaurant.slug, menu.slug));
    if path.exists() {
        return Err(std::io::Error::other(format!(
            "The menu data file {} exists but does not belong to this menu.",
            path.display()
        ))
        .into());
    }
    Ok(path)
}

fn menu_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("database/data/menus")
}

fn write_atomically(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    static NEXT_TEMP_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let temp_path = path.with_extension(format!(
        "{}.{}.{}.tmp",
        path.extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("json"),
        std::process::id(),
        NEXT_TEMP_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::write(&temp_path, contents)?;
    if let Err(error) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }
    Ok(())
}

fn restore_source(path: &Path, previous_contents: Option<Vec<u8>>) -> std::io::Result<()> {
    match previous_contents {
        Some(contents) => write_atomically(path, &contents),
        None => fs::remove_file(path),
    }
}

fn remap_item_alias(alias: String, item_id: i64, item_number: i64) -> String {
    if alias == format!("number {item_id}") {
        return format!("number {item_number}");
    }
    if alias == format!("#{item_id}") {
        return format!("#{item_number}");
    }
    alias
}

fn remap_item_number(phrase: &str, item_numbers: &HashMap<i64, i64>) -> String {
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
        let Ok(item_id) = number[..digits_len].parse::<i64>() else {
            continue;
        };
        let Some(item_number) = item_numbers.get(&item_id) else {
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

fn default_speech_display_scale() -> String {
    "medium".to_owned()
}

fn default_customization_group_font_scale() -> String {
    "small".to_owned()
}

fn default_menu_text_color() -> String {
    "#18181B".to_owned()
}

fn default_item_label_background_color() -> String {
    "#000000".to_owned()
}

fn default_item_label_background_mode() -> String {
    "color".to_owned()
}

fn default_display_item_number() -> bool {
    true
}

fn default_menu_font_id() -> i16 {
    0
}

fn default_image_display_size() -> String {
    "off".to_owned()
}
