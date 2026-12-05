use app::models::{MenuItem, Order};
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use serde::Deserialize;

const DEFAULT_MENU_PATH: &str = "/restaurants/pauls-burgers/menus/main";
const NONAS_MENU_PATH: &str = "/restaurants/nonas-italian-grill/menus/dinner-menu";
const NONAS_LUNCH_MENU_PATH: &str = "/restaurants/nonas-italian-grill/menus/lunch-menu";
const NONAS_FIRST_DISPLAY_CATEGORIES: [&str; 4] =
    ["Appetizers", "Soups and Salads", "Sandwiches", "Nona's Classic Pastas"];

#[derive(Deserialize)]
struct MenuPhraseFixture {
    restaurant_slug: String,
    menu_slug: String,
    #[serde(default)]
    test_phrases: Vec<MenuTestPhrase>,
}

#[derive(Deserialize)]
struct MenuTestPhrase {
    phrase: String,
    expected_action: String,
    expected_item_id: i64,
    expected_item_name: String,
    expected_quantity: u32,
    expected_add: Vec<String>,
    expected_remove: Vec<String>,
}

async fn seeded_menu_id(restaurant_slug: &str, menu_slug: &str) -> laravel::Result<i64> {
    let restaurant_id: i64 = db::table("restaurants")
        .filter(db::col("slug").eq(restaurant_slug))
        .value("id")
        .await?
        .ok_or_else(|| std::io::Error::other(format!("Restaurant {restaurant_slug} was not seeded.")))?;
    db::table("menus")
        .filter(db::col("restaurant_id").eq(restaurant_id) & db::col("slug").eq(menu_slug))
        .value("id")
        .await?
        .ok_or_else(|| std::io::Error::other(format!("Menu {menu_slug} was not seeded for {restaurant_slug}.")))
        .map_err(Into::into)
}

#[laravel::test]
async fn configured_clickable_screens_allow_ordering(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    for path in [
        format!("{NONAS_MENU_PATH}/display/2"),
        "/restaurants/joes-seafood/menus/dinner-menu/display/2".to_owned(),
        "/restaurants/joes-seafood/menus/dinner-menu/display/3".to_owned(),
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .component("BurgerJoint")
            .equals("assignedDisplay", true)
            .equals("displayOnly", false)
            .equals("showOrderPanel", false);
    }

    app.get("/restaurants/joes-seafood/menus/dinner-menu")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("assignedDisplay", true)
        .scope("menu", |menu| menu.equals("item_columns", 5).etc())
        .equals("showOrderPanel", true);

    Ok(())
}

#[laravel::test]
async fn rotation_page_cycles_configured_screens_in_numeric_order(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let mut display_settings: serde_json::Value = db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .value("display_settings")
        .await?
        .unwrap();
    display_settings["displays"].as_array_mut().unwrap().reverse();
    display_settings
        .as_object_mut()
        .unwrap()
        .remove("rotation_interval_seconds");
    display_settings.as_object_mut().unwrap().remove("rotation_show_order");
    db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .update(values! { display_settings: display_settings.clone() })
        .await?;

    app.get(format!("{DEFAULT_MENU_PATH}/rotate"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("rotationMode", true)
        .equals("speechOnly", true)
        .equals("rotationIntervalSeconds", 10)
        .equals("rotationDisplays.0.id", 1)
        .equals("rotationDisplays.1.id", 2)
        .equals("rotationDisplays.2.id", 3)
        .equals("displayOnly", false)
        .equals("showOrderPanel", true);

    display_settings["rotation_show_order"] = json!(false);
    db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .update(values! { display_settings: display_settings })
        .await?;

    app.get(format!("{DEFAULT_MENU_PATH}/rotate"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("rotationMode", true)
        .equals("speechOnly", false)
        .equals("displayOnly", true)
        .equals("showOrderPanel", false);

    Ok(())
}

#[laravel::test]
async fn standalone_categorical_menu_displays_orderable_categories(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.get(format!("{DEFAULT_MENU_PATH}/categories"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("CategoricalMenu")
        .scope("menu", |menu| menu.equals("slug", "main").etc())
        .has("menuItems")
        .has("orderItems");

    Ok(())
}

#[laravel::test]
async fn selected_screen_shows_the_order_panel(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let mut display_settings: serde_json::Value = db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .value("display_settings")
        .await?
        .unwrap();
    display_settings["order_display_id"] = json!(3);
    display_settings["displays"][2]["show_order"] = json!(false);
    db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .update(values! { display_settings: display_settings })
        .await?;

    app.get("/restaurants/joes-seafood/menus/dinner-menu")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("showOrderPanel", false);
    app.get("/restaurants/joes-seafood/menus/dinner-menu/display/2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("showOrderPanel", false);
    app.get("/restaurants/joes-seafood/menus/dinner-menu/display/3")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("displayOnly", true)
        .equals("showOrderPanel", true);

    Ok(())
}

#[laravel::test]
async fn categorical_screen_shows_category_navigation_and_the_order(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let mut display_settings: serde_json::Value = db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .value("display_settings")
        .await?
        .unwrap();
    display_settings["order_display_id"] = json!(1);
    display_settings["displays"][1]["mode"] = json!("categorical");
    db::table("menus")
        .filter(db::col("id").eq(menu_id))
        .update(values! { display_settings: display_settings })
        .await?;

    app.get("/restaurants/joes-seafood/menus/dinner-menu")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("categorical", false)
        .equals("showOrderPanel", false);

    app.get("/restaurants/joes-seafood/menus/dinner-menu/display/2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("categorical", true)
        .equals("displayOnly", false)
        .equals("showOrderPanel", true)
        .has("menuItems");

    Ok(())
}

#[laravel::test]
async fn orders_added_on_screen_two_appear_on_screen_one_in_the_same_session(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Seafood Gumbo (Cup)"))
        .first()
        .await?
        .unwrap();
    let screen_two = app.get("/restaurants/joes-seafood/menus/dinner-menu/display/2").await;
    screen_two
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("displayOnly", false);

    let added = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&screen_two)
        .json(json!({ "text": format!("add #{}", item.item_number) }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": item.id,
            "name": item.name,
            "quantity": 1,
        }],
    }));

    app.get("/restaurants/joes-seafood/menus/dinner-menu")
        .with_cookies_from(&added)
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .has_count("orderItems", 1)
        .each("orderItems", |line| line.equals("item_id", item.id).etc());

    app.post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&added)
        .json(json!({ "text": format!("remove {}", item.name) }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn remove_by_menu_number_removes_one_matching_order_item(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::item_number.eq(37))
        .first()
        .await?
        .unwrap();
    let menu_path = "/restaurants/pauls-burgers/menus/main";
    let added = app
        .post(format!("{menu_path}/order/command"))
        .json(json!({ "text": format!("add #{}", item.item_number) }))
        .await;
    let added_twice = app
        .post(format!("{menu_path}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": format!("add #{}", item.item_number) }))
        .await;
    added_twice
        .assert_ok()
        .assert_json(json!({ "action": "add", "items": [{ "item_id": item.id, "quantity": 2 }] }));

    app.post(format!("{menu_path}/order/command"))
        .with_cookies_from(&added_twice)
        .json(json!({ "text": "Remove 37" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "remove",
            "items": [{ "item_id": item.id, "quantity": 1 }],
        }));

    Ok(())
}

#[laravel::test]
async fn concurrent_order_additions_are_not_lost(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let first_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Seafood Gumbo (Cup)"))
        .first()
        .await?
        .unwrap();
    let second_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Seafood Gumbo (Bowl)"))
        .first()
        .await?
        .unwrap();
    let menu_path = "/restaurants/joes-seafood/menus/dinner-menu";
    let screen = app.get(format!("{menu_path}/display/2")).await;
    screen.assert_ok();

    let first_add = app
        .post(format!("{menu_path}/order/command"))
        .with_cookies_from(&screen)
        .json(json!({ "text": format!("add #{}", first_item.item_number) }));
    let second_add = app
        .post(format!("{menu_path}/order/command"))
        .with_cookies_from(&screen)
        .json(json!({ "text": format!("add #{}", second_item.item_number) }));
    let (first_response, second_response) = tokio::join!(first_add, second_add);
    first_response.assert_ok().assert_json(json!({ "action": "add" }));
    second_response.assert_ok().assert_json(json!({ "action": "add" }));

    app.get(format!("{menu_path}/order/state"))
        .with_cookies_from(&screen)
        .await
        .assert_ok()
        .assert_json_count_at("items", 2)
        .assert_json_fragment(json!({ "name": first_item.name }))
        .assert_json_fragment(json!({ "name": second_item.name }));

    Ok(())
}

#[laravel::test]
async fn submitted_and_cancelled_orders_are_preserved_in_history(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "add #3 with Bacon and ketchup" }))
        .await;
    added.assert_ok().assert_json_fragment(json!({ "action": "add" }));

    let submitted = app
        .post(format!("{DEFAULT_MENU_PATH}/order/submit"))
        .with_cookies_from(&added)
        .json(json!({}))
        .await;
    submitted.assert_ok();
    let submitted_order = Order::query().order_by(Order::id.desc()).first().await?.unwrap();
    submitted.assert_ok().assert_json(json!({
        "action": "submitted",
        "items": [],
        "orderId": submitted_order.id,
    }));
    assert_eq!(submitted_order.status, "submitted");
    assert_eq!(submitted_order.menu_name, "Main Menu");
    assert_eq!(submitted_order.items[0]["name"], "Bacon Burger");
    assert_eq!(submitted_order.items[0]["add"], json!(["Ketchup"]));

    let order_state = app
        .get(format!("{DEFAULT_MENU_PATH}/order/state"))
        .with_cookies_from(&submitted)
        .await;
    order_state.assert_ok().assert_json(json!({
        "action": "show",
        "items": [],
    }));

    let added_again = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&submitted)
        .json(json!({ "text": "add #2 with Bacon" }))
        .await;
    added_again.assert_ok();
    let cancelled = app
        .post(format!("{DEFAULT_MENU_PATH}/order/clear"))
        .with_cookies_from(&added_again)
        .await;
    let cancelled_order = Order::query().order_by(Order::id.desc()).first().await?.unwrap();
    cancelled.assert_ok().assert_json(json!({
        "action": "clear",
        "items": [],
        "orderId": cancelled_order.id,
    }));
    assert_eq!(cancelled_order.status, "cancelled");
    assert_eq!(cancelled_order.items[0]["name"], "Cheeseburger");

    let added_before_voice_clear = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&cancelled)
        .json(json!({ "text": "add #2 with Bacon" }))
        .await;
    added_before_voice_clear.assert_ok();
    let voice_cleared = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&added_before_voice_clear)
        .json(json!({ "text": "clear order" }))
        .await;
    let voice_cancelled_order = Order::query().order_by(Order::id.desc()).first().await?.unwrap();
    voice_cleared.assert_ok().assert_json(json!({
        "action": "clear",
        "items": [],
        "orderId": voice_cancelled_order.id,
    }));
    assert_eq!(voice_cancelled_order.status, "cancelled");

    app.post(format!("{DEFAULT_MENU_PATH}/order/submit"))
        .with_cookies_from(&voice_cleared)
        .json(json!({}))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn voice_order_prompts_for_required_customization_by_menu_number(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::item_number.eq(4))
        .first()
        .await?
        .unwrap();

    let menu_path = "/restaurants/joes-seafood/menus/dinner-menu";
    let prompt = app
        .post(format!("{menu_path}/order/command"))
        .json(json!({ "text": "Add a number four." }))
        .await;
    prompt.assert_ok().assert_json(json!({
        "action": "customize",
        "customizationItemId": item.id,
        "missingCustomizationGroups": ["Starter Dips"],
        "items": [],
    }));

    app.post(format!("{menu_path}/order/command"))
        .with_cookies_from(&prompt)
        .json(json!({ "text": "Add #4 with Ranch." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "add": ["Ranch"],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn editing_an_order_item_replaces_its_customizations_and_preserves_quantity(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Hamburger"))
        .first()
        .await?
        .unwrap();
    let menu_path = "/restaurants/joes-seafood/menus/dinner-menu";
    let added = app
        .post(format!("{menu_path}/order/command"))
        .json(json!({ "text": format!("add #{} with Bacon and Mustard", item.item_number) }))
        .await;
    let repeated = app
        .post(format!("{menu_path}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": format!("add #{} with Bacon and Mustard", item.item_number) }))
        .await;
    repeated.assert_ok().assert_json_count_at("items", 1);

    app.post(format!("{menu_path}/order/command"))
        .with_cookies_from(&repeated)
        .json(json!({
            "text": format!("add #{} with Bacon and Tomatoe", item.item_number),
            "edit_line": {
                "item_id": item.id,
                "size": item.size,
                "add": ["Bacon"],
                "remove": [],
            },
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "update",
            "items": [{
                "item_id": item.id,
                "quantity": 2,
                "add": ["Bacon"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn removing_customized_item_does_not_require_repeating_customization(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Stuffed Jalapenos"))
        .first()
        .await?
        .unwrap();
    let menu_path = "/restaurants/joes-seafood/menus/dinner-menu";
    let added = app
        .post(format!("{menu_path}/order/command"))
        .json(json!({ "text": format!("add #{} with Ranch", item.item_number) }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": item.id,
            "name": item.name,
            "quantity": 1,
            "add": ["Ranch"],
        }],
    }));

    app.post(format!("{menu_path}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "remove Stuffed Jalapenos" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn speakorder_page_uses_speech_only_display(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let default_menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let default_menu_item_count = app::services::ordering::menu(default_menu_id).await?.len();

    app.get(DEFAULT_MENU_PATH)
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("speechOnly", false)
        .equals("displayOnly", false)
        .has_count("menuItems", default_menu_item_count);

    app.get(format!("{DEFAULT_MENU_PATH}/speakorder"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("speechOnly", true)
        .scope("menu", |menu| menu.equals("speech_display_scale", "normal").etc())
        .equals("voiceSilenceTimeoutMs", 1000)
        .equals("voiceSilencePollIntervalMs", 100)
        .equals("voiceMaxSegmentDurationMs", 30000);

    app.get(NONAS_MENU_PATH)
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .scope("restaurant", |restaurant| {
            restaurant
                .equals("slug", "nonas-italian-grill")
                .equals("name", "Nona's Italian Grill")
                .etc()
        })
        .scope("menu", |menu| menu.equals("slug", "dinner-menu").etc())
        .equals("displayOnly", false)
        .has_count("menuItems", 25)
        .each("menuItems", |item| {
            item.satisfies("category", |category: String| {
                NONAS_FIRST_DISPLAY_CATEGORIES.contains(&category.as_str())
            })
            .etc()
        });

    app.get(format!("{NONAS_MENU_PATH}/display/2"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("displayOnly", false)
        .has_count("menuItems", 33);

    let menu_id = seeded_menu_id("nonas-italian-grill", "dinner-menu").await?;
    let items = app::services::ordering::menu(menu_id).await?;
    assert_eq!(items.len(), 89);
    assert!(items.iter().any(|item| {
        item.name == "Mozzarella Sticks" && item.description.as_deref() == Some("Fried mozzarella served with marinara")
    }));

    Ok(())
}

#[laravel::test]
async fn legacy_restaurant_urls_redirect_to_nonas(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.get("/restaurants/ivetts-italian-grill/menus/lunch-menu/speakorder")
        .await
        .assert_redirect_to("/restaurants/nonas-italian-grill/menus/lunch-menu/speakorder");

    Ok(())
}

#[laravel::test]
async fn nonas_lunch_menu_is_available_and_orderable(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Restaurants/Index")
        .has("restaurants");

    app.get(NONAS_LUNCH_MENU_PATH)
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .scope("restaurant", |restaurant| {
            restaurant
                .equals("slug", "nonas-italian-grill")
                .equals("name", "Nona's Italian Grill")
                .etc()
        })
        .scope("menu", |menu| menu.equals("slug", "lunch-menu").etc())
        .has("menuItems");

    let menu_id: i64 = db::table("menus")
        .filter(db::col("slug").eq("lunch-menu"))
        .value("id")
        .await?
        .unwrap();
    let items = app::services::ordering::menu(menu_id).await?;
    assert_eq!(
        items.len(),
        36,
        "Loaded lunch item IDs: {:?}",
        items.iter().map(|item| item.id).collect::<Vec<_>>()
    );
    app.assert_database_has("menu_items", json!({ "menu_id": menu_id, "id": 163, "price": 7.99 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn item_numbers_start_at_one_for_each_restaurant(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    for (restaurant_slug, menu_slug, source_item_id) in
        [("nonas-italian-grill", "dinner-menu", 53), ("pauls-burgers", "main", 1)]
    {
        let menu_id = seeded_menu_id(restaurant_slug, menu_slug).await?;
        let items = app::services::ordering::menu(menu_id).await?;
        assert_eq!(
            items.iter().find(|item| item.item_number == 1).map(|item| item.id),
            Some(source_item_id)
        );
    }

    let dinner_menu_id = seeded_menu_id("nonas-italian-grill", "dinner-menu").await?;
    let dinner_items = app::services::ordering::menu(dinner_menu_id).await?;
    assert_eq!(dinner_items.iter().find(|item| item.id == 81).unwrap().item_number, 29);

    let lunch_menu_id: i64 = db::table("menus")
        .filter(db::col("slug").eq("lunch-menu"))
        .value("id")
        .await?
        .unwrap();
    let lunch_items = app::services::ordering::menu(lunch_menu_id).await?;
    assert_eq!(lunch_items.iter().find(|item| item.id == 143).unwrap().item_number, 90);

    Ok(())
}

#[laravel::test]
async fn ordering_uses_database_keywords_and_menu_aliases(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let items = app::services::ordering::menu(menu_id).await?;
    assert_eq!(items.len(), 52);
    assert_eq!(
        items.iter().find(|item| item.id == 3).unwrap().aliases,
        json!(["Bacon Burger", "number 3", "#3"])
    );

    db::table("command_keywords")
        .upsert(
            values! {
                context: "order",
                action: "add",
                phrase: "put in",
            },
            ["context", "phrase"],
            ["action"],
        )
        .await?;

    let added = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "put in two #3 with ketchup" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 3,
            "name": "Bacon Burger",
            "quantity": 2,
            "add": ["Ketchup"],
            "remove": [],
        }],
    }));

    let removed = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "remove one #3 with ketchup" }))
        .await;
    removed.assert_ok().assert_json(json!({
        "action": "remove",
        "items": [{
            "item_id": 3,
            "name": "Bacon Burger",
            "quantity": 1,
            "add": ["Ketchup"],
            "remove": [],
        }],
    }));

    let cleared = app
        .post(format!("{DEFAULT_MENU_PATH}/order/clear"))
        .with_cookies_from(&removed)
        .await;
    cleared
        .assert_ok()
        .assert_json(json!({ "action": "clear", "items": [] }));

    let number_two = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&cleared)
        .json(json!({ "text": "add #2" }))
        .await;
    number_two.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 2,
            "name": "Cheeseburger",
            "quantity": 1,
        }],
    }));

    db::table("command_keywords")
        .filter(db::col("context").eq("order") & db::col("phrase").eq("cancel"))
        .delete()
        .await?;

    let cancelled = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&number_two)
        .json(json!({ "text": "(silence) Cancel number two." }))
        .await;
    cancelled
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    db::table("command_keywords")
        .filter(db::col("context").eq("order") & db::col("phrase").eq("adding"))
        .delete()
        .await?;

    let number_six = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&cancelled)
        .json(json!({ "text": "Adding number six." }))
        .await;
    number_six.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 6,
            "name": "Double Cheeseburger",
            "quantity": 1,
        }],
    }));

    let number_five = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&number_six)
        .json(json!({ "text": "Add a number of five." }))
        .await;
    number_five.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 6,
                "name": "Double Cheeseburger",
                "quantity": 1,
            },
            {
                "item_id": 5,
                "name": "BBQ Burger",
                "quantity": 1,
            },
        ],
    }));

    let cleared_after_numbered_items = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&number_five)
        .json(json!({ "text": "Cancel all orders." }))
        .await;
    cleared_after_numbered_items
        .assert_ok()
        .assert_json(json!({ "action": "clear", "items": [] }));

    let fries = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&cleared_after_numbered_items)
        .json(json!({ "text": "add large chili cheese fries" }))
        .await;
    fries.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 14,
            "name": "Chili Cheese Fries",
            "size": "Large",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&fries)
        .json(json!({ "text": "get me two number three with ketchup" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 14,
                "name": "Chili Cheese Fries",
                "size": "Large",
                "quantity": 1,
                "add": [],
                "remove": [],
            }, {
                "item_id": 3,
                "name": "Bacon Burger",
                "quantity": 2,
                "add": ["Ketchup"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn item_customizations_are_scoped_and_change_the_order_price(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let sandwich = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "I want a chicken parmesan sandwich." }))
        .await;
    sandwich.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 68,
            "name": "Chicken Parmigiana Sandwich",
            "quantity": 1,
        }],
    }));

    let pizza = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&sandwich)
        .json(json!({ "text": "add #47 with mushrooms and sausage" }))
        .await;
    pizza.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 68,
                "name": "Chicken Parmigiana Sandwich",
                "quantity": 1,
            },
            {
                "item_id": 99,
                "name": "14\" Cheese Pie",
                "quantity": 1,
                "price": "13.99",
                "add": ["Mushrooms", "Sausage"],
            },
        ],
    }));

    let invalid_pizza_option = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&pizza)
        .json(json!({ "text": "add #16 with pepperoni" }))
        .await;
    invalid_pizza_option.assert_ok().assert_json(json!({
        "action": "noop",
        "items": [
            {
                "item_id": 68,
                "name": "Chicken Parmigiana Sandwich",
                "quantity": 1,
            },
            {
                "item_id": 99,
                "name": "14\" Cheese Pie",
                "quantity": 1,
                "price": "13.99",
                "add": ["Mushrooms", "Sausage"],
            },
        ],
    }));

    Ok(())
}

#[laravel::test]
async fn hamburger_accepts_multiple_customization_choices_together(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add hamburger with catch up and Mustard and Bacon" }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 246,
            "name": "Hamburger",
            "quantity": 1,
            "add": ["Ketchup", "Bacon"],
        }],
    }));

    Ok(())
}

#[laravel::test]
async fn joe_lee_burger_topping_additions_only_charge_for_non_default_toppings(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add hamburger with bacon" }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 246,
            "name": "Hamburger",
            "quantity": 1,
            "price": "11.98",
            "add": ["Bacon"],
            "remove": [],
        }],
    }));

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&response)
        .json(json!({ "text": "add S.S.B.G. Super Burger with grilled onions" }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 246,
                "name": "Hamburger",
                "quantity": 1,
                "price": "11.98",
                "add": ["Bacon"],
                "remove": [],
            },
            {
                "item_id": 245,
                "name": "S.S.B.G. Super Burger",
                "quantity": 1,
                "price": "14.39",
                "add": [],
                "remove": [],
            },
        ],
    }));

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add cheeseburger on hamburger bun with bacon" }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 247,
            "name": "Cheeseburger on Hamburger Bun",
            "quantity": 1,
            "price": "11.98",
            "add": ["Bacon"],
            "remove": [],
        }],
    }));

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add cheeseburger on wheat bun with bacon" }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 248,
            "name": "Cheeseburger on Wheat Bun",
            "quantity": 1,
            "price": "11.98",
            "add": ["Bacon"],
            "remove": [],
        }],
    }));

    Ok(())
}

#[laravel::test]
async fn kemah_combo_accepts_three_selections_with_the_crawfish_surcharge(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let response = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({
            "text": "add #21 with Popcorn shrimp (1/4 lb) and Oysters (3-5) and Crawfish tails (1/4 lb)"
        }))
        .await;

    response.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 200,
            "name": "Kemah Combo Dinner",
            "quantity": 1,
            "price": "22.99",
            "add": [
                "Popcorn shrimp (1/4 lb)",
                "Oysters (3-5)",
                "Crawfish tails (1/4 lb)",
            ],
            "remove": [],
        }],
    }));

    Ok(())
}

#[laravel::test]
async fn regular_in_a_menu_item_name_is_not_parsed_as_a_size_when_removing(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add #10" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 188,
            "name": "Regular Fried Popcorn Shrimp Dinner",
            "quantity": 1,
        }],
    }));

    app.post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&added)
        .json(json!({ "text": "remove Regular Fried Popcorn Shrimp Dinner" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn number_leading_menu_item_names_are_not_parsed_as_quantities(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add 9 Butterfly Shrimp Dinner" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 186,
            "name": "9 Butterfly Shrimp Dinner",
            "quantity": 1,
        }],
    }));

    let removed = app
        .post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&added)
        .json(json!({ "text": "remove 9 Butterfly Shrimp Dinner" }))
        .await;
    removed
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    app.post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .with_cookies_from(&removed)
        .json(json!({ "text": "add 2 9 Butterfly Shrimp Dinner" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 186,
                "name": "9 Butterfly Shrimp Dinner",
                "quantity": 2,
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn loading_one_menu_does_not_seed_the_other_menus(_app: Application) -> laravel::Result<()> {
    app::seeders::load_menu("nonas-italian-grill", "dinner-menu").await?;

    let loaded_menu = seeded_menu_id("nonas-italian-grill", "dinner-menu").await?;
    assert!(loaded_menu > 0);

    let other_restaurant: Option<i64> = db::table("restaurants")
        .filter(db::col("slug").eq("pauls-burgers"))
        .value("id")
        .await?;
    assert!(other_restaurant.is_none());

    Ok(())
}

#[laravel::test]
async fn loading_a_menu_persists_item_group_order(_app: Application) -> laravel::Result<()> {
    app::seeders::load_menu("joes-seafood", "dinner-menu").await?;

    let menu_id = seeded_menu_id("joes-seafood", "dinner-menu").await?;
    for (name, order) in [
        ("Monday Regular Catfish Dinner", 1),
        ("Tuesday Butterfly Shrimp Dinner", 2),
        ("Wednesday Combination Dinner", 3),
        ("Thursday Regular Popcorn Shrimp Dinner", 4),
        ("Friday Stuffed Shrimp Dinner", 5),
    ] {
        let item = MenuItem::query()
            .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq(name))
            .first()
            .await?
            .unwrap();
        assert_eq!(item.order_in_group, Some(order));
    }

    Ok(())
}

#[laravel::test]
async fn restaurant_specific_test_phrases_match_their_menu_items(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    for (filename, menu_json) in app::seeders::embedded_menu_data_files() {
        let fixture: MenuPhraseFixture = serde_json::from_str(menu_json)?;
        if filename.starts_with("admin-") && fixture.test_phrases.is_empty() {
            continue;
        }
        assert!(
            !fixture.test_phrases.is_empty(),
            "Menu data in {filename} must include restaurant-specific test_phrases."
        );
        let menu_path = format!("/restaurants/{}/menus/{}", fixture.restaurant_slug, fixture.menu_slug);

        for phrase in fixture.test_phrases {
            let response = app
                .post(format!("{menu_path}/order/command"))
                .json(json!({ "text": phrase.phrase }))
                .await;
            response.assert_ok().assert_json(json!({
                "action": phrase.expected_action,
                "items": [{
                    "item_id": phrase.expected_item_id,
                    "name": phrase.expected_item_name,
                    "quantity": phrase.expected_quantity,
                    "add": phrase.expected_add,
                    "remove": phrase.expected_remove,
                }],
            }));

            app.post(format!("{menu_path}/order/clear"))
                .with_cookies_from(&response)
                .await
                .assert_ok();
        }
    }

    Ok(())
}

#[laravel::test]
async fn pause_markers_do_not_prevent_canceling_a_menu_item(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add #25" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 77,
            "name": "Lasagna",
            "quantity": 1,
        }],
    }));

    let removed = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "[ Pause ] >> Cancel number 25." }))
        .await;
    removed
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn remove_commands_match_asr_errors_to_items_already_on_the_order(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add #29" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 81,
            "name": "Baked Ziti Siciliana",
            "quantity": 1,
        }],
    }));

    let removed_ziti = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "Remove big ziti siciolana." }))
        .await;
    removed_ziti
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    let zucchini = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&removed_ziti)
        .json(json!({ "text": "Add Fried Zucchini" }))
        .await;
    zucchini.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 58,
            "name": "Fried Zucchini",
            "quantity": 1,
        }],
    }));

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&zucchini)
        .json(json!({ "text": "Remove zucchini." }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn complete_phrase_replacements_are_exact_and_menu_specific(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("nonas-italian-grill", "dinner-menu").await?;
    db::table("speech_phrase_replacements")
        .insert(values! {
            heard_phrase: "remove the pasta",
            replacement_phrase: "remove #29",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("menu_speech_phrase_replacements")
        .insert(values! {
            menu_id: menu_id,
            heard_phrase: "remove the pasta",
            replacement_phrase: "remove #22",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    let ziti = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add #29", "customization_complete": true }))
        .await;
    let order = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&ziti)
        .json(json!({ "text": "add #22", "customization_complete": true }))
        .await;

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&order)
        .json(json!({ "text": "remove the pasta" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "remove",
            "items": [{
                "item_id": 81,
                "name": "Baked Ziti Siciliana",
                "quantity": 1,
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn shopping_list_commands_keep_quantities_in_the_session(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/list/command"))
        .json(json!({ "text": "add 2 apples" }))
        .await;
    let second = app
        .post(format!("{DEFAULT_MENU_PATH}/list/command"))
        .with_cookies_from(&first)
        .json(json!({ "text": "remove apples" }))
        .await;

    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{ "name": "Apples", "quantity": 2 }],
    }));
    second.assert_ok().assert_json(json!({
        "action": "remove",
        "items": [{ "name": "Apples", "quantity": 1 }],
    }));

    Ok(())
}

#[laravel::test]
async fn spoken_order_phrases_add_items_without_an_action_prefix(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "two number three with ketchup" }))
        .await;
    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 3,
            "name": "Bacon Burger",
            "quantity": 2,
            "add": ["Ketchup"],
            "remove": [],
        }],
    }));

    let second = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({ "text": "Add two number ones." }))
        .await;
    second.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 3,
                "name": "Bacon Burger",
                "quantity": 2,
                "add": ["Ketchup"],
                "remove": [],
            },
            {
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 2,
                "add": [],
                "remove": [],
            },
        ],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&second)
        .json(json!({ "text": "add classic hamburgr" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [
                {
                    "item_id": 3,
                    "name": "Bacon Burger",
                    "quantity": 2,
                    "add": ["Ketchup"],
                    "remove": [],
                },
                {
                    "item_id": 1,
                    "name": "Classic Hamburger",
                    "quantity": 3,
                    "add": [],
                    "remove": [],
                },
            ],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_commands_normalize_lead_ins_numbers_and_modifiers(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "I like a number one with ranch dressing." }))
        .await;
    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 1,
            "name": "Classic Hamburger",
            "quantity": 1,
            "add": ["Ranch Dressing"],
            "remove": [],
        }],
    }));

    let second = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({ "text": "I'd like to number one with ranch dressing." }))
        .await;
    second.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 1,
            "name": "Classic Hamburger",
            "quantity": 2,
            "add": ["Ranch Dressing"],
            "remove": [],
        }],
    }));

    let third = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&second)
        .json(json!({ "text": "remove one number one with ranch dressing" }))
        .await;
    third.assert_ok().assert_json(json!({
        "action": "remove",
        "items": [{
            "item_id": 1,
            "name": "Classic Hamburger",
            "quantity": 1,
            "add": ["Ranch Dressing"],
            "remove": [],
        }],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&third)
        .json(json!({ "text": "remove a number one" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn voice_order_adds_another_item_by_menu_number(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "Add another 12." }))
        .await;
    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 12,
            "name": "Classic Double",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({ "text": "Add a number 12." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 12,
                "name": "Classic Double",
                "quantity": 2,
                "add": [],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_handles_paused_number_command_with_disfluency_and_repeat(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::item_number.eq(41))
        .first()
        .await?
        .unwrap();

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "[ Pause ] >> Add in number 41. Add a Number 41" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{ "item_id": item.id, "quantity": 1 }],
        }));

    Ok(())
}

#[laravel::test]
async fn customization_preserves_default_toppings_without_charging_as_additions(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Cheeseburger"))
        .first()
        .await?
        .unwrap();
    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": format!("add #{} with Chedder Cheese", item.item_number) }))
        .await;

    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": item.id,
            "name": item.name,
            "price": "6.49",
            "add": [],
        }],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({
            "text": format!("add #{} without Chedder Cheese", item.item_number),
            "edit_line": {
                "item_id": item.id,
                "size": item.size,
                "add": [],
                "remove": [],
            },
        }))
        .await
        .assert_ok()
        .assert_json(json!({
        "action": "update",
        "items": [{
                "item_id": item.id,
                "name": item.name,
                "price": "6.49",
                "add": [],
                "remove": ["Chedder Cheese"],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn beef_patty_quantity_phrases_adjust_from_default_count_and_price(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let cheeseburger = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Cheeseburger"))
        .first()
        .await?
        .unwrap();
    let double = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Classic Double"))
        .first()
        .await?
        .unwrap();

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": format!("add #{} with 2 Beef Paddies", cheeseburger.item_number) }))
        .await;

    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": cheeseburger.id,
            "name": cheeseburger.name,
            "quantity": 1,
            "price": "9.49",
            "add": [],
            "remove": [],
            "customization_quantities": { "Beef Paddy": 2 },
        }],
    }));

    let second = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({
            "text": format!("add #{} with Beef Patty times 3", cheeseburger.item_number),
        }))
        .await;

    second.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": cheeseburger.id,
                "name": cheeseburger.name,
                "quantity": 1,
                "price": "9.49",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 2 },
            },
            {
                "item_id": cheeseburger.id,
                "name": cheeseburger.name,
                "quantity": 1,
                "price": "12.49",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 3 },
            },
        ],
    }));

    let third = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&second)
        .json(json!({ "text": format!("add #{} with 1 Beef Patty", double.item_number) }))
        .await;

    third.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": cheeseburger.id,
                "name": cheeseburger.name,
                "quantity": 1,
                "price": "9.49",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 2 },
            },
            {
                "item_id": cheeseburger.id,
                "name": cheeseburger.name,
                "quantity": 1,
                "price": "12.49",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 3 },
            },
            {
                "item_id": double.id,
                "name": double.name,
                "quantity": 1,
                "price": "5.19",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 1 },
            },
        ],
    }));

    Ok(())
}

#[laravel::test]
async fn beef_patty_count_removal_targets_the_matching_order_line(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let double = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Classic Double"))
        .first()
        .await?
        .unwrap();

    let reduced = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": format!("add #{} with 1 Beef Patty", double.item_number) }))
        .await;
    reduced.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": double.id,
            "name": double.name,
            "quantity": 1,
            "price": "5.19",
            "add": [],
            "remove": [],
            "customization_quantities": { "Beef Paddy": 1 },
        }],
    }));

    let default = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&reduced)
        .json(json!({ "text": format!("add #{} with 2 Beef Patties", double.item_number) }))
        .await;
    default.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": double.id,
                "name": double.name,
                "quantity": 1,
                "price": "5.19",
                "add": [],
                "remove": [],
                "customization_quantities": { "Beef Paddy": 1 },
            },
            {
                "item_id": double.id,
                "name": double.name,
                "quantity": 1,
                "price": "8.19",
                "add": [],
                "remove": [],
            },
        ],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&default)
        .json(json!({ "text": format!("remove #{} with 1 Beef Patty", double.item_number) }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "remove",
            "items": [{
                "item_id": double.id,
                "name": double.name,
                "quantity": 1,
                "price": "8.19",
                "add": [],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn countable_customizations_use_configured_limits_and_per_unit_pricing(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Cheeseburger"))
        .first()
        .await?
        .unwrap();
    db::table("menu_items")
        .filter(db::col("id").eq(item.id))
        .update(values! {
            toppings: json!(["2 Meatballs"]),
            customization_groups: json!([{
                "name": "Pasta Add-ons",
                "required": false,
                "min_selections": 0,
                "max_selections": 1,
                "options": [{
                    "name": "Meatballs",
                    "aliases": ["meatball"],
                    "price_delta_cents": 75,
                    "allow_multiple": true,
                    "min_quantity": 0,
                    "max_quantity": 6
                }]
            }]),
            updated_at: laravel::now(),
        })
        .await?;

    let extra = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": format!("add #{} with 4 Meatballs", item.item_number) }))
        .await;
    extra.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": item.id,
            "name": item.name,
            "quantity": 1,
            "price": "7.99",
            "add": [],
            "remove": [],
            "customization_quantities": { "Meatballs": 4 },
        }],
    }));

    let defaults = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&extra)
        .json(json!({ "text": format!("add #{} with 2 Meatballs", item.item_number) }))
        .await;
    defaults.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "7.99",
                "add": [],
                "remove": [],
                "customization_quantities": { "Meatballs": 4 },
            },
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "6.49",
                "add": [],
                "remove": [],
            }
        ],
    }));

    let removed = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&defaults)
        .json(json!({ "text": format!("remove #{} with 4 Meatballs", item.item_number) }))
        .await;
    removed.assert_ok().assert_json(json!({
        "action": "remove",
        "items": [{
            "item_id": item.id,
            "name": item.name,
            "quantity": 1,
            "price": "6.49",
            "add": [],
            "remove": [],
        }],
    }));

    let cleared = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&removed)
        .json(json!({ "text": format!("add #{} without Meatballs", item.item_number) }))
        .await;
    cleared.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "6.49",
                "add": [],
                "remove": [],
            },
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "4.99",
                "add": [],
                "remove": [],
                "customization_quantities": { "Meatballs": 0 },
            }
        ],
    }));

    let out_of_range = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&cleared)
        .json(json!({ "text": format!("add #{} with 7 Meatballs", item.item_number) }))
        .await;
    out_of_range.assert_ok().assert_json(json!({
        "action": "noop",
        "items": [
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "6.49",
                "add": [],
                "remove": [],
            },
            {
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
                "price": "4.99",
                "add": [],
                "remove": [],
                "customization_quantities": { "Meatballs": 0 },
            }
        ],
    }));

    Ok(())
}

#[laravel::test]
async fn voice_order_prompts_for_topping_customization_until_the_customer_confirms(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::item_number.eq(5))
        .first()
        .await?
        .unwrap();
    let prompt = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": format!("add a number {}", item.item_number) }))
        .await;

    prompt.assert_ok().assert_json(json!({
        "action": "customize",
        "items": [],
        "customizationItemId": item.id,
        "missingCustomizationGroups": ["Burger Toppings"],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&prompt)
        .json(json!({
            "text": format!("add #{}", item.item_number),
            "customization_complete": true,
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": item.id,
                "quantity": 1,
                "price": "7.59",
                "add": [],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_strips_transcription_silence_markers(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("nonas-italian-grill", "dinner-menu").await?;
    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::item_number.eq(51))
        .first()
        .await?
        .ok_or_else(|| std::io::Error::other("Nona's dinner menu is missing item number 51."))?;

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "[silence] Add a number 51. [BLANK_AUDIO]" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": item.id,
                "name": item.name,
                "quantity": 1,
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_interprets_plural_number_as_two_items(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "I would like to number 2's with ranch dressing." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 2,
                "name": "Cheeseburger",
                "quantity": 2,
                "add": ["Ranch Dressing"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_matches_cherry_cheese_to_cheddar_cheese(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "I would like a number one with cherry cheese." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 1,
                "add": ["Cheddar Cheese"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_defaults_unspecified_cheese_to_cheddar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "Add a number one with cheese." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 1,
                "add": ["Cheddar Cheese"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn voice_order_defaults_unspecified_tater_tots_size_to_regular(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    for text in ["I want some tater tots.", "Give me some tater tots."] {
        app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
            .json(json!({ "text": text }))
            .await
            .assert_ok()
            .assert_json(json!({
                "action": "add",
                "items": [{
                    "item_id": 35,
                    "name": "Tater Tots",
                    "size": "Regular",
                    "quantity": 1,
                    "add": [],
                    "remove": [],
                }],
            }));
    }

    Ok(())
}

#[laravel::test]
async fn voice_order_i_would_like_a_adds_an_item(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "I would like a classic hamburger." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 1,
                "add": [],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn barbecue_bacon_burger_synonym_resolves_to_the_correct_item(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let menu_id = seeded_menu_id("pauls-burgers", "main").await?;
    let bbq_bacon_burger = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("BBQ Bacon Burger"))
        .first()
        .await?
        .unwrap();
    let bacon_burger = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu_id)) & MenuItem::name.eq("Bacon Burger"))
        .first()
        .await?
        .unwrap();
    assert!(bbq_bacon_burger.aliases.as_array().is_some_and(|aliases| {
        aliases
            .iter()
            .any(|alias| alias.as_str() == Some("barbecue bacon burger"))
    }));

    for (phrase, item_id) in [
        ("BBQ Bacon Burger", bbq_bacon_burger.id),
        ("I want a barbecue bacon burger.", bbq_bacon_burger.id),
        ("Bacon Burger", bacon_burger.id),
    ] {
        app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
            .json(json!({ "text": phrase }))
            .await
            .assert_ok()
            .assert_json(json!({
                "action": "customize",
                "items": [],
                "customizationItemId": item_id,
                "missingCustomizationGroups": ["Burger Toppings"],
            }));
    }

    Ok(())
}

#[laravel::test]
async fn menu_speech_replacements_normalize_asr_variants(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let hamburger = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "add classic hamburgr" }))
        .await;
    hamburger.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 1,
            "name": "Classic Hamburger",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    let shake = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&hamburger)
        .json(json!({ "text": "add large chocolate milk shake" }))
        .await;
    shake.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
            {
                "item_id": 38,
                "name": "Chocolate Milkshake",
                "size": "Large",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
        ],
    }));

    let coke = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&shake)
        .json(json!({ "text": "add coke" }))
        .await;
    coke.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 1,
                "name": "Classic Hamburger",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
            {
                "item_id": 38,
                "name": "Chocolate Milkshake",
                "size": "Large",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
            {
                "item_id": 39,
                "name": "Coca-Cola",
                "size": "Regular",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
        ],
    }));

    Ok(())
}

#[laravel::test]
async fn speakorder_page_includes_complete_phrase_corrections(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.get(format!("{DEFAULT_MENU_PATH}/speakorder"))
        .await
        .assert_inertia()
        .component("BurgerJoint")
        .contains(
            "completePhraseCorrections",
            json!({
                "heardPhrase": "Okay, now.",
                "replacementPhrase": "Pay Now",
            }),
        );

    Ok(())
}

#[laravel::test]
async fn joe_lee_salad_dressing_can_be_selected_by_item_number(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    app.post("/restaurants/joes-seafood/menus/dinner-menu/order/command")
        .json(json!({ "text": "add #32 with Ranch" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{
                "item_id": 211,
                "name": "Small Dinner Salad",
                "quantity": 1,
                "price": "5.75",
                "add": ["Ranch"],
                "remove": [],
            }],
        }));

    Ok(())
}

#[laravel::test]
async fn global_speech_replacement_corrects_castel_to_cancel(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "add classic hamburger" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 1,
            "name": "Classic Hamburger",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "castel classic hamburger" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn global_speech_replacement_corrects_castle_to_cancel_for_numbered_items(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add number 2" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 54,
            "name": "Classic Calamari",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "Castle number 2" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn global_speech_replacement_corrects_council_after_okay(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add number 19" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 71,
            "name": "Veal Cutlet Sandwich",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "Okay. Council number 19." }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn global_speech_replacement_corrects_move_to_remove(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add number 10" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 62,
            "name": "Herbs and Oil",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "Move number 10." }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn nonas_speech_replacement_cancels_veal_cutlet_sandwich(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add number 19" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 71,
            "name": "Veal Cutlet Sandwich",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": "Cancel view cutlet sound." }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn nonas_speech_replacement_cancels_new_york_sandwich(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    let added = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .json(json!({ "text": "add number 22" }))
        .await;
    added.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 74,
            "name": "New York Sandwich",
            "quantity": 1,
            "add": [],
            "remove": [],
        }],
    }));

    let removed = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added)
        .json(json!({ "text": ": Remove New York Salish." }))
        .await;
    removed
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    let added_again = app
        .post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&removed)
        .json(json!({ "text": "add number 22" }))
        .await;
    added_again.assert_ok();

    app.post(format!("{NONAS_MENU_PATH}/order/command"))
        .with_cookies_from(&added_again)
        .json(json!({ "text": "Remove New York" }))
        .await
        .assert_ok()
        .assert_json(json!({ "action": "remove", "items": [] }));

    Ok(())
}

#[laravel::test]
async fn restaurant_and_menu_urls_scope_order_state(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::menu).await;

    db::table("restaurants")
        .insert(values! {
            name: "Second Restaurant",
            slug: "second-restaurant",
            tax_rate: "0.10".parse::<laravel::numeric::Decimal>()?,
            active: true,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    let restaurant_id: i64 = db::table("restaurants")
        .filter(db::col("slug").eq("second-restaurant"))
        .value("id")
        .await?
        .unwrap();

    db::table("menus")
        .insert(values! {
            restaurant_id: restaurant_id,
            name: "Dinner",
            slug: "dinner",
            active: true,
            primary_color: "#1D4ED8",
            accent_color: "#DBEAFE",
            background_color: "#EFF6FF",
            surface_color: "#FFFFFF",
            category_text_color: "#7C3AED",
            item_name_text_color: "#047857",
            layout: "cards",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    let menu_id: i64 = db::table("menus")
        .filter(db::col("restaurant_id").eq(restaurant_id))
        .value("id")
        .await?
        .unwrap();

    db::table("menu_items")
        .insert(values! {
            id: 100,
            menu_id: menu_id,
            name: "Veggie Burger",
            kind: "burger",
            category: "food",
            size: Option::<String>::None,
            price: "9.99".parse::<laravel::numeric::Decimal>()?,
            toppings: json!([]),
            aliases: json!(["#3", "veggie burger", "garden burger"]),
            active: true,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("menu_modifiers")
        .insert(values! {
            menu_id: menu_id,
            name: "Garden Sauce",
            aliases: json!(["garden sauce", "herb sauce"]),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("menu_speech_replacements")
        .insert(values! {
            menu_id: menu_id,
            heard_phrase: "green burger",
            replacement_phrase: "veggie burger",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("speech_replacements")
        .insert(values! {
            heard_phrase: "green burger",
            replacement_phrase: "bacon burger",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Restaurants/Index")
        .has("restaurants");

    app.get("/restaurants/second-restaurant/menus/dinner")
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .has("restaurant")
        .scope("menu", |menu| {
            menu.equals("layout", "cards")
                .equals("primary_color", "#1D4ED8")
                .equals("category_text_color", "#7C3AED")
                .equals("item_name_text_color", "#047857")
                .etc()
        })
        .has("menuItems");

    let first = app
        .post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .json(json!({ "text": "add #3" }))
        .await;
    first.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{ "item_id": 3, "name": "Bacon Burger", "quantity": 1 }],
    }));

    let second = app
        .post("/restaurants/second-restaurant/menus/dinner/order/command")
        .with_cookies_from(&first)
        .json(json!({ "text": "add #3 with garden sauce" }))
        .await;
    second.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{
            "item_id": 100,
            "name": "Veggie Burger",
            "quantity": 1,
            "add": ["Garden Sauce"],
            "remove": [],
        }],
    }));

    let alias_order = app
        .post("/restaurants/second-restaurant/menus/dinner/order/command")
        .with_cookies_from(&second)
        .json(json!({ "text": "add garden burger" }))
        .await;
    alias_order.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 100,
                "name": "Veggie Burger",
                "quantity": 1,
                "add": ["Garden Sauce"],
                "remove": [],
            },
            {
                "item_id": 100,
                "name": "Veggie Burger",
                "quantity": 1,
                "add": [],
                "remove": [],
            },
        ],
    }));

    let replacement_order = app
        .post("/restaurants/second-restaurant/menus/dinner/order/command")
        .with_cookies_from(&alias_order)
        .json(json!({ "text": "add green burger" }))
        .await;
    replacement_order.assert_ok().assert_json(json!({
        "action": "add",
        "items": [
            {
                "item_id": 100,
                "name": "Veggie Burger",
                "quantity": 1,
                "add": ["Garden Sauce"],
                "remove": [],
            },
            {
                "item_id": 100,
                "name": "Veggie Burger",
                "quantity": 2,
                "add": [],
                "remove": [],
            },
        ],
    }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&first)
        .json(json!({ "text": "add garden burger" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "noop",
            "items": [{ "item_id": 3, "name": "Bacon Burger", "quantity": 1 }],
        }));

    app.post(format!("{DEFAULT_MENU_PATH}/order/command"))
        .with_cookies_from(&replacement_order)
        .json(json!({ "text": "add green burger" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "add",
            "items": [{ "item_id": 3, "name": "Bacon Burger", "quantity": 2 }],
        }));

    let second_list = app
        .post("/restaurants/second-restaurant/menus/dinner/list/command")
        .with_cookies_from(&alias_order)
        .json(json!({ "text": "add apples" }))
        .await;
    second_list.assert_ok().assert_json(json!({
        "action": "add",
        "items": [{ "name": "Apples", "quantity": 1 }],
    }));

    app.get(format!("{DEFAULT_MENU_PATH}/list/state"))
        .with_cookies_from(&second_list)
        .await
        .assert_ok()
        .assert_json(json!({ "action": "show", "items": [] }));

    app.get("/restaurants/second-restaurant/menus/dinner/list/state")
        .with_cookies_from(&second_list)
        .await
        .assert_ok()
        .assert_json(json!({
            "action": "show",
            "items": [{ "name": "Apples", "quantity": 1 }],
        }));

    app.get("/restaurants/pauls-burgers/menus/dinner")
        .await
        .assert_not_found();

    Ok(())
}
