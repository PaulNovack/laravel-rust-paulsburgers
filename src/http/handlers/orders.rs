use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

use crate::config::services::Speech;
use crate::services::ordering::{self, MenuDisplayMode, OrderLine};

#[derive(Serialize)]
pub struct OrderResponse {
    action: String,
    items: Vec<OrderLine>,
    #[serde(rename = "orderId", skip_serializing_if = "Option::is_none")]
    order_id: Option<i64>,
    #[serde(rename = "customizationItemId", skip_serializing_if = "Option::is_none")]
    customization_item_id: Option<i64>,
    #[serde(rename = "missingCustomizationGroups", skip_serializing_if = "Vec::is_empty")]
    missing_customization_groups: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct OrderCommand {
    #[validate(required, max_length(1000))]
    text: String,
    #[serde(default)]
    customization_complete: bool,
    edit_line: Option<EditOrderLineInput>,
}

#[laravel::input]
struct EditOrderLineInput {
    #[validate(required)]
    item_id: i64,
    size: Option<String>,
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
    #[serde(default)]
    customization_quantities: BTreeMap<String, u32>,
    #[serde(default)]
    patty_count: Option<u8>,
}

pub async fn state(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Json<OrderResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    Ok(Json(OrderResponse {
        action: "show".to_owned(),
        items: ordering::order(&session, context.menu.id).await?,
        order_id: None,
        customization_item_id: None,
        missing_customization_groups: Vec::new(),
    }))
}

pub async fn command(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    Valid(input): Valid<OrderCommand>,
) -> laravel::Result<Json<OrderResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let (action, items, customization_item_id, missing_customization_groups, order_id) =
        ordering::process_order_command(
            &session,
            context.restaurant.id,
            context.menu.id,
            &context.menu.name,
            &input.text,
            input.customization_complete,
            input.edit_line.map(|edit_line| ordering::OrderLineEdit {
                item_id: edit_line.item_id,
                size: edit_line.size,
                add: edit_line.add,
                remove: edit_line.remove,
                customization_quantities: edit_line.customization_quantities,
                patty_count: edit_line.patty_count,
            }),
        )
        .await?;
    Ok(Json(OrderResponse {
        action,
        items,
        order_id,
        customization_item_id,
        missing_customization_groups,
    }))
}

pub async fn clear(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Json<OrderResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let order_id = ordering::clear_order(&session, context.restaurant.id, context.menu.id, &context.menu.name).await?;
    Ok(Json(OrderResponse {
        action: "clear".to_owned(),
        items: Vec::new(),
        order_id,
        customization_item_id: None,
        missing_customization_groups: Vec::new(),
    }))
}

pub async fn submit(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Json<OrderResponse>> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let order_id = ordering::submit_order(&session, context.restaurant.id, context.menu.id, &context.menu.name).await?;

    Ok(Json(OrderResponse {
        action: "submitted".to_owned(),
        items: Vec::new(),
        order_id: Some(order_id),
        customization_item_id: None,
        missing_customization_groups: Vec::new(),
    }))
}

pub async fn show(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let display = ordering::menu_display(&context.menu, 1)?;
    page(session, context, "order", false, display, speech, None).await
}

pub async fn show_speak_order(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let display = ordering::menu_display(&context.menu, 1)?;
    page(
        session,
        context,
        "order",
        speech.voice_services_enabled,
        display,
        speech,
        None,
    )
    .await
}

pub async fn show_display(
    Params((restaurant_slug, menu_slug, display_id)): Params<(String, String, u8)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let display = ordering::menu_display(&context.menu, display_id)?.or_abort(404)?;
    page(session, context, "order", false, Some(display), speech, None).await
}

pub async fn show_rotating_display(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let mut settings = ordering::menu_display_settings(&context.menu)?.or_abort(404)?;
    settings.displays.first().or_abort(404)?;
    settings.displays.sort_by_key(|display| display.id);
    let speech_only = settings.rotation_show_order;

    page(session, context, "order", speech_only, None, speech, Some(settings)).await
}

pub async fn show_list(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
    speech: Section<Speech>,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let display = ordering::menu_display(&context.menu, 1)?;
    page(session, context, "list", false, display, speech, None).await
}

pub async fn show_categories(
    Params((restaurant_slug, menu_slug)): Params<(String, String)>,
    session: Session,
) -> laravel::Result<Page> {
    let context = ordering::menu_context(&restaurant_slug, &menu_slug).await?;
    let menu_items = ordering::menu(context.menu.id).await?;
    let order_items = ordering::order(&session, context.menu.id).await?;

    Ok(inertia::render(
        "CategoricalMenu",
        props! {
            restaurant => context.restaurant,
            menu => context.menu,
            menuItems => menu_items,
            orderItems => order_items,
            taxRate => context.tax_rate,
        },
    ))
}

async fn page(
    session: Session,
    context: ordering::MenuContext,
    active_tab: &'static str,
    speech_only: bool,
    display: Option<ordering::MenuDisplay>,
    speech: Section<Speech>,
    rotation_settings: Option<ordering::MenuDisplaySettings>,
) -> laravel::Result<Page> {
    let rotation_mode = rotation_settings.is_some();
    let rotation_show_order = rotation_settings
        .as_ref()
        .is_some_and(|settings| settings.rotation_show_order);
    let categorical = display
        .as_ref()
        .is_some_and(|display| display.mode == MenuDisplayMode::Categorical);
    let display_only = !categorical
        && (display.as_ref().is_some_and(|display| !display.show_order) || (rotation_mode && !rotation_show_order));
    let display_id = display.as_ref().map_or(1, |display| display.id);
    let show_order_panel = if rotation_mode {
        rotation_show_order
    } else if speech_only {
        true
    } else {
        ordering::order_display_id(&context.menu)?.is_some_and(|id| id == display_id)
    };
    if !display_only
        && speech.voice_services_enabled
        && (speech.voice_silence_timeout_ms == 0
            || speech.voice_silence_poll_interval_ms == 0
            || speech.voice_max_segment_duration_ms == 0)
    {
        return Err(std::io::Error::other(
            "VOICE_SILENCE_TIMEOUT_MS, VOICE_SILENCE_POLL_INTERVAL_MS, and VOICE_MAX_SEGMENT_DURATION_MS must be greater than zero.",
        )
        .into());
    }

    let menu_id = context.menu.id;
    let complete_phrase_corrections = ordering::complete_phrase_corrections(menu_id).await?;
    let order_menu_items = ordering::menu(menu_id).await?;
    let mut menu_items = order_menu_items.clone();
    if let Some(display) = &display {
        if let Some(item_ids) = &display.item_ids {
            menu_items.retain(|item| item_ids.contains(&item.id));
        } else {
            menu_items.retain(|item| display.categories.contains(&item.category));
        }
    }
    let category_order = display
        .as_ref()
        .map_or_else(Vec::new, |display| display.category_order.clone());
    let order_items = ordering::order(&session, menu_id).await?;

    Ok(inertia::render(
        "BurgerJoint",
        props! {
            restaurant => context.restaurant,
            menu => context.menu,
            menuItems => menu_items,
            orderMenuItems => if show_order_panel { order_menu_items } else { Vec::new() },
            completePhraseCorrections => complete_phrase_corrections,
            taxRate => context.tax_rate,
            orderItems => order_items,
            listItems => ordering::shopping_list(&session, menu_id).await,
            activeTab => active_tab,
            speechOnly => speech_only,
            voiceServicesEnabled => speech.voice_services_enabled,
            displayOnly => display_only,
            assignedDisplay => display.is_some(),
            categorical,
            showOrderPanel => show_order_panel,
            categoryOrder => category_order,
            rotationMode => rotation_mode,
            rotationDisplays => rotation_settings
                .as_ref()
                .map_or_else(Vec::new, |settings| settings.displays.clone()),
            rotationIntervalSeconds => rotation_settings
                .as_ref()
                .map_or(10, |settings| settings.rotation_interval_seconds),
            voiceSilenceTimeoutMs => speech.voice_silence_timeout_ms,
            voiceSilencePollIntervalMs => speech.voice_silence_poll_interval_ms,
            voiceMaxSegmentDurationMs => speech.voice_max_segment_duration_ms,
        },
    ))
}
