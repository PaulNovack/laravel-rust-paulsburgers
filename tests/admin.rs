use app::models::{Menu, MenuItem, Order, Restaurant, User};
use laravel::db::{self, values};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use std::path::PathBuf;

struct RemoveMenuJson(PathBuf);

impl Drop for RemoveMenuJson {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

async fn admin_user() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user { is_admin: true }).await?;
    Ok(user)
}

#[laravel::test]
async fn guests_and_non_admins_cannot_manage_restaurants(app: Application) -> laravel::Result<()> {
    app.get("/admin/restaurants").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/admin/restaurants").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_create_restaurants_and_their_menus(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;

    app.get("/admin/restaurants")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Index");

    app.post("/admin/restaurants")
        .acting_as(&admin)
        .form([
            ("name", "Paul's Burgers"),
            ("slug", "pauls-burgers"),
            ("tax_rate", "0.0825"),
        ])
        .await
        .assert_redirect_to("/admin/restaurants/pauls-burgers/menus");

    let restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq("pauls-burgers"))
        .first()
        .await?
        .unwrap();
    app.assert_database_has(
        "restaurants",
        json!({
            "id": restaurant.id,
            "name": "Paul's Burgers",
            "tax_rate": 0.0825,
        }),
    )
    .await;

    app.get("/admin/restaurants/pauls-burgers/menus")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Menus")
        .scope("restaurant", |restaurant| {
            restaurant.equals("slug", "pauls-burgers").etc()
        });

    app.post("/admin/restaurants/pauls-burgers/menus")
        .acting_as(&admin)
        .form([("name", "Main Menu"), ("slug", "main")])
        .await
        .assert_redirect_to("/admin/restaurants/pauls-burgers/menus");

    app.assert_database_has(
        "menus",
        json!({
            "restaurant_id": restaurant.id,
            "name": "Main Menu",
            "slug": "main",
            "active": true,
            "layout": "classic",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn assigned_restaurant_admins_can_browse_recent_orders(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;
    app.post("/admin/restaurants")
        .acting_as(&admin)
        .form([
            ("name", "Order History Test"),
            ("slug", "order-history-test"),
            ("tax_rate", "0.0800"),
        ])
        .await
        .assert_redirect_to("/admin/restaurants/order-history-test/menus");
    let restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq("order-history-test"))
        .first()
        .await?
        .unwrap();
    app.post("/admin/restaurants/order-history-test/menus")
        .acting_as(&admin)
        .form([("name", "Lunch"), ("slug", "lunch")])
        .await
        .assert_redirect_to("/admin/restaurants/order-history-test/menus");
    let menu = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq("lunch"))
        .first()
        .await?
        .unwrap();
    let _order = create!(Order {
        restaurant_id: restaurant.id,
        menu_id: menu.id,
        menu_name: &menu.name,
        status: "submitted",
        items: json!([{
            "item_id": 1,
            "name": "History Test Burger",
            "size": null,
            "quantity": 2,
            "price": "12.50",
            "add": ["Ketchup"],
            "remove": [],
        }]),
    })
    .await?;
    let cancelled_order = create!(Order {
        restaurant_id: restaurant.id,
        menu_id: menu.id,
        menu_name: &menu.name,
        status: "cancelled",
        items: json!([{
            "item_id": 1,
            "name": "Cancelled Test Burger",
            "size": null,
            "quantity": 1,
            "price": "12.50",
            "add": [],
            "remove": [],
        }]),
    })
    .await?;

    let assigned_user = User::factory().create().await?;
    db::table("restaurant_user")
        .insert(values! {
            user_id: assigned_user.id,
            restaurant_id: restaurant.id,
        })
        .await?;

    app.get("/admin/restaurants/order-history-test/orders")
        .await
        .assert_redirect_to("/login");
    app.get("/admin/restaurants/order-history-test/orders")
        .acting_as(&assigned_user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Orders")
        .scope("restaurant", |restaurant| {
            restaurant.equals("slug", "order-history-test").etc()
        })
        .each("orders", |order| order.equals("menu_name", "Lunch").etc());
    app.get("/admin/restaurants/order-history-test/orders?status=submitted")
        .acting_as(&assigned_user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Orders")
        .each("orders", |order| order.equals("status", "submitted").etc());
    app.get("/admin/restaurants/order-history-test/orders?status=cancelled")
        .acting_as(&assigned_user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Orders")
        .each("orders", |order| order.equals("status", "cancelled").etc());
    app.post(format!(
        "/admin/restaurants/order-history-test/orders/{}/complete",
        cancelled_order.id
    ))
    .await
    .assert_redirect_to("/login");
    app.post(format!(
        "/admin/restaurants/order-history-test/orders/{}/complete?status=submitted",
        _order.id
    ))
    .acting_as(&assigned_user)
    .await
    .assert_redirect_to("/admin/restaurants/order-history-test/orders?status=submitted");
    app.assert_database_has(
        "orders",
        json!({
            "id": _order.id,
            "status": "completed",
        }),
    )
    .await;
    app.post(format!(
        "/admin/restaurants/order-history-test/orders/{}/complete",
        cancelled_order.id
    ))
    .acting_as(&assigned_user)
    .await
    .assert_status(409);
    app.get("/admin/restaurants/order-history-test/orders?status=completed")
        .acting_as(&assigned_user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/Orders")
        .each("orders", |order| order.equals("status", "completed").etc());

    Ok(())
}

#[laravel::test]
async fn admins_can_edit_menu_json_and_database_items(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;
    let public_disk = storage::fake("public")?;
    let restaurant_slug = format!("menu-editor-test-{}", std::process::id());
    let menu_slug = "lunch";
    let source_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("database/data/menus")
        .join(format!("admin-{restaurant_slug}-{menu_slug}.json"));
    let _remove_source = RemoveMenuJson(source_path);

    app.post("/admin/restaurants")
        .acting_as(&admin)
        .form([
            ("name", "Menu Editor Test"),
            ("slug", restaurant_slug.as_str()),
            ("tax_rate", "0.0800"),
        ])
        .await
        .assert_redirect_to(format!("/admin/restaurants/{restaurant_slug}/menus"));
    app.post(format!("/admin/restaurants/{restaurant_slug}/menus"))
        .acting_as(&admin)
        .form([("name", "Lunch"), ("slug", menu_slug)])
        .await
        .assert_redirect_to(format!("/admin/restaurants/{restaurant_slug}/menus"));

    let restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq(&restaurant_slug))
        .first()
        .await?
        .unwrap();
    let menu = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq(menu_slug))
        .first()
        .await?
        .unwrap();
    assert_eq!(menu.customization_group_font_scale, "small");
    assert_eq!(menu.category_text_color, "#18181B");
    assert_eq!(menu.item_name_text_color, "#18181B");
    assert_eq!(menu.item_label_background_color, "#000000");
    assert_eq!(menu.item_label_background_mode, "color");
    assert!(menu.display_item_number);
    assert_eq!(menu.order_panel_font, 0);
    assert_eq!(menu.other_panel_font, 0);
    let edit_url = format!("/admin/restaurants/{restaurant_slug}/menus/{}/edit", menu.id);

    app.get(&edit_url).await.assert_redirect_to("/login");
    app.get(&edit_url)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/MenuEditor");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", "not-json")])
        .await
        .assert_redirect_back_with_errors(&["document"]);

    let document = serde_json::json!({
        "tax_rate": 0.0825,
        "restaurant_name": "Menu Editor Test",
        "restaurant_slug": restaurant_slug,
        "menu_name": "Lunch Menu",
        "menu_slug": menu_slug,
        "toppings": ["Ranch"],
        "modifier_aliases": {"Ranch": ["ranch dressing"]},
        "speech_replacements": [{"heard_phrase": "soda pop", "replacement_phrase": "soda"}],
        "speech_phrase_replacements": [],
        "customization_groups": {
            "burger-toppings": {
                "name": "Choose toppings",
                "required": false,
                "read_options_aloud": true,
                "min_selections": 0,
                "max_selections": 3,
                "options": [
                    {
                        "name": "Extra cheese",
                        "aliases": ["cheese"],
                        "price_delta_cents": 75,
                        "allow_multiple": true,
                        "min_quantity": 0,
                        "max_quantity": 3
                    }
                ]
            }
        },
        "display_settings": {
            "rotation_interval_seconds": 18,
            "rotation_show_order": false,
            "displays": [
                {
                    "id": 1,
                    "show_order": true,
                    "categories": [],
                    "item_ids": [],
                    "category_order": ["Burgers"]
                },
                {
                    "id": 2,
                    "show_order": false,
                    "categories": [],
                    "item_ids": [-1],
                    "category_order": ["Burgers", "Desserts"]
                },
                {
                    "id": 3,
                    "show_order": false,
                    "categories": [],
                    "item_ids": []
                },
                {
                    "id": 4,
                    "show_order": false,
                    "categories": [],
                    "item_ids": []
                },
                {
                    "id": 5,
                    "show_order": false,
                    "categories": [],
                    "item_ids": []
                }
            ]
        },
        "menu_settings": {
            "active": true,
            "primary_color": "#112233",
            "accent_color": "#223344",
            "background_color": "#F0F0F0",
            "surface_color": "#FFFFFF",
            "category_text_color": "#334455",
            "item_name_text_color": "#445566",
            "item_label_background_color": "#556677",
            "item_label_background_mode": "overlay",
            "display_item_number": false,
            "order_panel_font": 23,
            "other_panel_font": 62,
            "layout": "classic",
            "item_columns": 6,
            "speech_display_scale": "x-small",
            "customization_group_font_scale": "x-large"
        },
        "items": {
            "-1": {
                "id": -1,
                "name": "Test Burger",
                "type": "burger",
                "category": "Burgers",
                "description": "A test item",
                "size": null,
                "order_in_group": 2,
                "image_display_size": "212px",
                "image_as_background": true,
                "price": 12.5,
                "toppings": ["Ranch"],
                "aliases": ["test burger"],
                "customization_group_ids": ["burger-toppings"],
                "active": true
            },
            "-2": {
                "id": -2,
                "name": "Second Test Burger",
                "type": "burger",
                "category": "Burgers",
                "description": null,
                "size": null,
                "image_filename": "b84b03e0-8d3e-4e31-b13f-1978a97eb945.webp",
                "image_display_size": "212px",
                "price": 13.5,
                "toppings": [],
                "aliases": ["second test burger"],
                "customization_group_ids": ["burger-toppings"],
                "active": true
            },
            "-3": {
                "id": -3,
                "name": "Third Test Burger",
                "type": "burger",
                "category": "Burgers",
                "description": null,
                "size": null,
                "price": 14.5,
                "toppings": [],
                "aliases": ["third test burger"],
                "active": true
            }
        },
        "test_phrases": [{"phrase": "Add a test burger."}]
    });
    let mut invalid_customization_groups = document.clone();
    invalid_customization_groups["items"]["-1"]["customization_group_ids"] = json!(["missing-group"]);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_customization_groups.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.items.-1.customization_group_ids"]);
    let mut invalid_quantity_range = document.clone();
    invalid_quantity_range["customization_groups"]["burger-toppings"]["options"][0]["min_quantity"] = json!(4);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_quantity_range.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.customization_groups.burger-toppings.0.options.0.max_quantity"]);
    let mut invalid_image_display_size = document.clone();
    invalid_image_display_size["items"]["-1"]["image_display_size"] = json!("512px");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_image_display_size.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.items.-1.image_display_size"]);
    let mut invalid_order_in_group = document.clone();
    invalid_order_in_group["items"]["-1"]["order_in_group"] = json!(0);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_order_in_group.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.items.-1.order_in_group"]);
    let mut duplicate_order_in_group = document.clone();
    duplicate_order_in_group["items"]["-2"]["order_in_group"] = json!(2);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", duplicate_order_in_group.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.items.-1.order_in_group", "document.items.-2.order_in_group"]);
    let mut invalid_item_columns = document.clone();
    invalid_item_columns["menu_settings"]["item_columns"] = json!(7);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_item_columns.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.item_columns"]);
    let mut invalid_category_text_color = document.clone();
    invalid_category_text_color["menu_settings"]["category_text_color"] = json!("blue");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_category_text_color.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.category_text_color"]);
    let mut invalid_item_name_text_color = document.clone();
    invalid_item_name_text_color["menu_settings"]["item_name_text_color"] = json!("blue");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_item_name_text_color.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.item_name_text_color"]);
    let mut invalid_item_label_background_color = document.clone();
    invalid_item_label_background_color["menu_settings"]["item_label_background_color"] = json!("blue");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_item_label_background_color.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.item_label_background_color"]);
    let mut invalid_item_label_background_mode = document.clone();
    invalid_item_label_background_mode["menu_settings"]["item_label_background_mode"] = json!("transparent");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_item_label_background_mode.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.item_label_background_mode"]);
    let mut invalid_order_panel_font = document.clone();
    invalid_order_panel_font["menu_settings"]["order_panel_font"] = json!(101);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_order_panel_font.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.order_panel_font"]);
    let mut invalid_speech_display_scale = document.clone();
    invalid_speech_display_scale["menu_settings"]["speech_display_scale"] = json!("extra-small");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_speech_display_scale.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.speech_display_scale"]);
    let mut invalid_customization_group_font_scale = document.clone();
    invalid_customization_group_font_scale["menu_settings"]["customization_group_font_scale"] = json!("extra-large");
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_customization_group_font_scale.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.menu_settings.customization_group_font_scale"]);
    let mut invalid_rotation_interval = document.clone();
    invalid_rotation_interval["display_settings"]["rotation_interval_seconds"] = json!(301);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", invalid_rotation_interval.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.display_settings.rotation_interval_seconds"]);
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", document.to_string().as_str())])
        .await
        .assert_redirect_to(&edit_url);
    let saved_menu = Menu::query().filter(Menu::id.eq(menu.id)).first().await?.unwrap();
    assert_eq!(saved_menu.item_columns, 6);
    assert_eq!(saved_menu.speech_display_scale, "x-small");
    assert_eq!(saved_menu.customization_group_font_scale, "x-large");
    assert_eq!(saved_menu.category_text_color, "#334455");
    assert_eq!(saved_menu.item_name_text_color, "#445566");
    assert_eq!(saved_menu.item_label_background_color, "#556677");
    assert_eq!(saved_menu.item_label_background_mode, "overlay");
    assert!(!saved_menu.display_item_number);
    assert_eq!(saved_menu.order_panel_font, 23);
    assert_eq!(saved_menu.other_panel_font, 62);
    assert_eq!(
        saved_menu.display_settings.as_ref().unwrap()["displays"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert_eq!(
        saved_menu.display_settings.as_ref().unwrap()["rotation_interval_seconds"],
        json!(18)
    );
    assert_eq!(
        saved_menu.display_settings.as_ref().unwrap()["rotation_show_order"],
        json!(false)
    );
    let saved_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu.id)) & MenuItem::name.eq("Test Burger"))
        .first()
        .await?
        .unwrap();
    assert_eq!(saved_item.order_in_group, Some(2));
    assert_eq!(
        saved_item.customization_groups.as_ref().unwrap()[0]["options"][0]["max_quantity"],
        json!(3)
    );
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/speakorder"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .scope("menu", |menu| {
            menu.equals("item_columns", 6)
                .equals("speech_display_scale", "x-small")
                .equals("customization_group_font_scale", "x-large")
                .equals("category_text_color", "#334455")
                .equals("item_name_text_color", "#445566")
                .equals("item_label_background_color", "#556677")
                .equals("item_label_background_mode", "overlay")
                .equals("display_item_number", false)
                .equals("order_panel_font", 23)
                .equals("other_panel_font", 62)
                .etc()
        });
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/rotate"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .scope("menu", |menu| {
            menu.equals("item_label_background_color", "#556677")
                .equals("item_label_background_mode", "overlay")
                .equals("display_item_number", false)
                .equals("order_panel_font", 23)
                .equals("other_panel_font", 62)
                .etc()
        });
    let mut renamed_category: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    let test_burger_id = renamed_category["items"]
        .as_object()
        .unwrap()
        .iter()
        .find_map(|(id, item)| (item["name"] == "Test Burger").then(|| id.clone()))
        .unwrap();
    renamed_category["items"][&test_burger_id]["category"] = json!("Edited Burgers");
    let renamed_category = renamed_category.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", renamed_category.as_str())])
        .await
        .assert_redirect_to(&edit_url);

    let mut ten_screens: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    for id in 6..=10 {
        ten_screens["display_settings"]["displays"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id": id,
                "show_order": false,
                "categories": [],
                "item_ids": []
            }));
    }
    let ten_screens = ten_screens.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", ten_screens.as_str())])
        .await
        .assert_redirect_to(&edit_url);

    let mut too_many_screens: serde_json::Value = serde_json::from_str(&ten_screens)?;
    too_many_screens["display_settings"]["displays"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": 11,
            "show_order": false,
            "categories": [],
            "item_ids": []
        }));
    let too_many_screens = too_many_screens.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", too_many_screens.as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.display_settings.displays"]);

    let mut duplicate_category_order = document.clone();
    duplicate_category_order["display_settings"]["displays"][1]["category_order"] = json!(["Burgers", "Burgers"]);
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", duplicate_category_order.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.display_settings.displays.1.category_order"]);

    let item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu.id)) & MenuItem::name.eq("Test Burger"))
        .first()
        .await?
        .unwrap();
    let second_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu.id)) & MenuItem::name.eq("Second Test Burger"))
        .first()
        .await?
        .unwrap();
    let third_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu.id)) & MenuItem::name.eq("Third Test Burger"))
        .first()
        .await?
        .unwrap();
    assert_eq!(item.name, "Test Burger");
    assert_eq!(item.category, "Edited Burgers");
    assert_eq!(item.price.to_string(), "12.50");
    assert_eq!(item.item_number, 1);
    assert_eq!(item.image_display_size, "212px");
    assert!(item.image_as_background);
    assert!(item.active);
    assert_eq!(item.toppings[0], "Ranch");
    assert_eq!(
        item.customization_groups.as_ref().unwrap()[0]["options"][0]["name"],
        "Extra cheese"
    );
    assert_eq!(
        item.customization_groups.as_ref().unwrap()[0]["read_options_aloud"],
        true
    );
    assert!(item.customization_groups.as_ref().unwrap()[0].get("item_ids").is_none());
    assert_eq!(second_item.customization_groups, item.customization_groups);
    assert_eq!(third_item.customization_groups, None);
    assert_eq!(second_item.image_display_size, "212px");
    assert_eq!(third_item.image_display_size, "off");
    assert!(!second_item.image_as_background);
    assert!(!third_item.image_as_background);
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/display/2"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("displayOnly", true)
        .equals("categoryOrder", json!(["Burgers", "Desserts"]))
        .has_count("menuItems", 3);
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/display/3"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .has_count("menuItems", 0);
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/speakorder"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .equals("speechOnly", false)
        .equals("voiceServicesEnabled", false)
        .equals("categoryOrder", json!(["Burgers"]));

    let mut categorical_document: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    categorical_document["display_settings"]["displays"][1]["mode"] = json!("categorical");
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", categorical_document.to_string().as_str())])
        .await
        .assert_redirect_to(&edit_url);
    let menu_after_categorical_update = Menu::query().filter(Menu::id.eq(menu.id)).first().await?.unwrap();
    assert_eq!(
        menu_after_categorical_update.display_settings.as_ref().unwrap()["order_display_id"],
        json!(2)
    );
    assert_eq!(
        menu_after_categorical_update.display_settings.as_ref().unwrap()["displays"][1]["show_order"],
        json!(true)
    );
    assert_eq!(menu_after_categorical_update.item_columns, 6);

    app.assert_database_has("menu_modifiers", json!({ "menu_id": menu.id, "name": "Ranch" }))
        .await;
    app.assert_database_has("menu_toppings", json!({ "name": "Ranch" }))
        .await;
    app.assert_database_has(
        "menus",
        json!({
            "id": menu.id,
            "name": "Lunch Menu",
            "primary_color": "#112233",
            "category_text_color": "#334455",
            "item_name_text_color": "#445566",
        }),
    )
    .await;
    app.assert_database_has(
        "menu_speech_replacements",
        json!({
            "menu_id": menu.id,
            "heard_phrase": "soda pop",
            "replacement_phrase": "soda",
        }),
    )
    .await;

    let upload_url = format!("{edit_url}/items/{}/image", item.id);
    app.post(&upload_url)
        .acting_as(&admin)
        .from(&edit_url)
        .attach("image", Attachment::fake("not-an-image.txt", 1))
        .await
        .assert_redirect_back_with_errors(&["image"]);
    app.post(&upload_url)
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("dish.png", 800, 400))
        .await
        .assert_redirect_to(&edit_url);
    let mut document: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    document["items"]["999999"] = json!({
        "id": 999999,
        "name": "Stale menu item",
        "type": "food",
        "category": "Legacy",
        "price": 0.0,
    });
    std::fs::write(&_remove_source.0, serde_json::to_vec_pretty(&document)?)?;
    let webp = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(512, 512, image::Rgb([0, 128, 255])));
    let mut webp_bytes = std::io::Cursor::new(Vec::new());
    webp.write_to(&mut webp_bytes, image::ImageFormat::WebP)?;
    let webp_bytes = webp_bytes.into_inner();
    assert!(webp_bytes.len() < 100 * 1024);
    app.post(&upload_url)
        .acting_as(&admin)
        .attach("image", Attachment::from_data(webp_bytes, "dish.webp"))
        .await
        .assert_redirect_to(&edit_url);
    let webp_item = MenuItem::query()
        .filter(MenuItem::id.eq(item.id))
        .first()
        .await?
        .unwrap();
    let webp_filename = webp_item.image_filename.as_deref().unwrap();
    assert!(webp_filename.ends_with(".webp"));
    let webp_path = format!("restaurants/{restaurant_slug}/menu-items/{webp_filename}");
    public_disk.assert_exists(&webp_path).await;
    let webp_bytes = storage::disk("public")?.get(&webp_path).await?;
    let resized_webp = image::load_from_memory(webp_bytes.as_ref())?;
    assert_eq!(resized_webp.width(), 640);
    assert_eq!(resized_webp.height(), 640);
    let avif = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(800, 400, image::Rgb([255, 0, 0])));
    let mut avif_bytes = std::io::Cursor::new(Vec::new());
    avif.write_to(&mut avif_bytes, image::ImageFormat::Avif)?;
    app.post(&upload_url)
        .acting_as(&admin)
        .attach("image", Attachment::from_data(avif_bytes.into_inner(), "dish.avif"))
        .await
        .assert_redirect_to(&edit_url);

    let item = MenuItem::query()
        .filter(MenuItem::id.eq(item.id))
        .first()
        .await?
        .unwrap();
    let filename = item.image_filename.as_deref().unwrap();
    assert!(filename.ends_with(".webp"));
    assert_eq!(item.image_display_size, "212px");
    let image_path = format!("restaurants/{restaurant_slug}/menu-items/{filename}");
    public_disk.assert_exists(&image_path).await;
    let image_bytes = storage::disk("public")?.get(&image_path).await?;
    let image = image::load_from_memory(image_bytes.as_ref())?;
    assert_eq!(image.width(), 640);
    assert_eq!(image.height(), 640);
    app.get(format!("/restaurants/{restaurant_slug}/menus/{menu_slug}/display/2"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("BurgerJoint")
        .has_count("menuItems", 3);

    let mut saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    assert_eq!(saved["items"][item.id.to_string()]["price"], 12.5);
    assert_eq!(saved["items"][item.id.to_string()]["category"], "Edited Burgers");
    assert_eq!(
        saved["customization_groups"]["burger-toppings"]["name"],
        "Choose toppings"
    );
    assert_eq!(
        saved["items"][item.id.to_string()]["customization_group_ids"],
        json!(["burger-toppings"])
    );
    assert_eq!(saved["items"][item.id.to_string()]["image_filename"], filename);
    assert_eq!(saved["items"][item.id.to_string()]["image_display_size"], "212px");
    assert_eq!(
        saved["items"][second_item.id.to_string()]["customization_group_ids"],
        json!(["burger-toppings"])
    );
    assert_eq!(saved["test_phrases"][0]["phrase"], "Add a test burger.");

    let mut unrecognized_item_id = saved.clone();
    unrecognized_item_id["items"]["888888"] = json!({
        "id": 888888,
        "name": "Unrecognized item",
        "type": "food",
        "category": "Legacy",
        "price": 0.0,
    });
    let unrecognized_document = unrecognized_item_id.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .from(&edit_url)
        .form([("document", unrecognized_document.as_str())])
        .await
        .assert_redirect_back_with_errors(&["document.items.888888.id"]);

    saved["items"][item.id.to_string()]["image_display_size"] = json!("64px");
    let updated_document = saved.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", updated_document.as_str())])
        .await
        .assert_redirect_to(&edit_url);

    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&_remove_source.0)?)?;
    assert_eq!(saved["items"][item.id.to_string()]["image_display_size"], "64px");
    assert_eq!(saved["items"][item.id.to_string()]["image_as_background"], json!(true));
    assert!(saved["items"].get("999999").is_none());
    let stale_item = MenuItem::query()
        .filter(MenuItem::menu_id.eq(Some(menu.id)) & MenuItem::name.eq("Stale menu item"))
        .first()
        .await?
        .unwrap();
    assert_ne!(stale_item.id, 999999);
    app.assert_database_has(
        "menu_items",
        json!({ "id": item.id, "image_display_size": "64px", "image_as_background": true }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn menu_slugs_are_unique_within_a_restaurant(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;

    app.post("/admin/restaurants")
        .acting_as(&admin)
        .form([("name", "First Restaurant"), ("slug", "first"), ("tax_rate", "0.0800")])
        .await
        .assert_redirect_to("/admin/restaurants/first/menus");
    app.post("/admin/restaurants")
        .acting_as(&admin)
        .form([
            ("name", "Second Restaurant"),
            ("slug", "second"),
            ("tax_rate", "0.0800"),
        ])
        .await
        .assert_redirect_to("/admin/restaurants/second/menus");

    for restaurant in ["first", "second"] {
        app.post(format!("/admin/restaurants/{restaurant}/menus"))
            .acting_as(&admin)
            .form([("name", "Main Menu"), ("slug", "main")])
            .await
            .assert_redirect_to(format!("/admin/restaurants/{restaurant}/menus"));
    }

    app.post("/admin/restaurants/first/menus")
        .acting_as(&admin)
        .from("/admin/restaurants/first/menus")
        .form([("name", "Duplicate Menu"), ("slug", "main")])
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn administrators_can_sign_in_and_sign_out(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;

    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");

    let login = app
        .post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/admin/restaurants");

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn admins_can_open_joe_lee_menu_editor(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;
    app.seed(app::seeders::menu).await;

    let restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq("joes-seafood"))
        .first()
        .await?
        .unwrap();
    let menu = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq("dinner-menu"))
        .first()
        .await?
        .unwrap();

    app.get(format!("/admin/restaurants/joes-seafood/menus/{}/edit", menu.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Restaurants/MenuEditor")
        .satisfies("document", |source: String| {
            let Ok(document) = serde_json::from_str::<serde_json::Value>(&source) else {
                return false;
            };
            document
                .get("customization_groups")
                .and_then(serde_json::Value::as_object)
                .is_some_and(|groups| !groups.is_empty())
                && document.get("category_customizations").is_none()
                && document
                    .get("items")
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(|items| {
                        items.values().any(|item| {
                            item.get("customization_group_ids")
                                .and_then(serde_json::Value::as_array)
                                .is_some_and(|group_ids| !group_ids.is_empty())
                        })
                    })
        });

    Ok(())
}

#[laravel::test]
async fn admins_can_upload_webp_to_a_seeded_menu_item(app: Application) -> laravel::Result<()> {
    let admin = admin_user().await?;
    let public_disk = storage::fake("public")?;
    app.seed(app::seeders::menu).await;

    let mut restaurant = Restaurant::query()
        .filter(Restaurant::slug.eq("joes-seafood"))
        .first()
        .await?
        .unwrap();
    let mut menu = Menu::query()
        .filter(Menu::restaurant_id.eq(restaurant.id) & Menu::slug.eq("dinner-menu"))
        .first()
        .await?
        .unwrap();
    let item = MenuItem::query().filter(MenuItem::id.eq(245)).first().await?.unwrap();
    assert_eq!(item.menu_id, Some(menu.id));

    let restaurant_slug = format!("joes-seafood-upload-test-{}", std::process::id());
    let menu_slug = "dinner-menu-upload-test";
    let original_source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("database/data/menus")
        .join("admin-joes-seafood-dinner-menu.json");
    let mut document: serde_json::Value = serde_json::from_slice(&std::fs::read(original_source)?)?;
    document["restaurant_slug"] = serde_json::json!(restaurant_slug);
    document["menu_slug"] = serde_json::json!(menu_slug);
    let source_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("database/data/menus")
        .join(format!("admin-{restaurant_slug}-{menu_slug}.json"));
    let _remove_source = RemoveMenuJson(source_path.clone());
    std::fs::write(&source_path, serde_json::to_vec_pretty(&document)?)?;

    update!(restaurant {
        slug: restaurant_slug.clone()
    })
    .await?;
    update!(menu { slug: menu_slug }).await?;

    let image = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(512, 512, image::Rgb([0, 128, 255])));
    let mut image_bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut image_bytes, image::ImageFormat::WebP)?;
    let image_bytes = image_bytes.into_inner();
    assert!(image_bytes.len() < 100 * 1024);

    let edit_url = format!("/admin/restaurants/{restaurant_slug}/menus/{}/edit", menu.id);
    app.post(format!("{edit_url}/items/{}/image", item.id))
        .acting_as(&admin)
        .attach("image", Attachment::from_data(image_bytes, "dish.webp"))
        .await
        .assert_redirect_to(&edit_url);

    let item = MenuItem::query()
        .filter(MenuItem::id.eq(item.id))
        .first()
        .await?
        .unwrap();
    let filename = item.image_filename.as_deref().unwrap();
    assert!(filename.ends_with(".webp"));
    assert_eq!(item.image_display_size, "212px");
    let image_path = format!("restaurants/{restaurant_slug}/menu-items/{filename}");
    public_disk.assert_exists(&image_path).await;
    let uploaded_image = storage::disk("public")?.get(&image_path).await?;
    let uploaded_image = image::load_from_memory(uploaded_image.as_ref())?;
    assert_eq!(uploaded_image.width(), 640);
    assert_eq!(uploaded_image.height(), 640);

    let mut document: serde_json::Value = serde_json::from_slice(&std::fs::read(&source_path)?)?;
    document["items"]["245"]["image_display_size"] = json!("128px");
    let document = document.to_string();
    app.put(&edit_url)
        .acting_as(&admin)
        .form([("document", document.as_str())])
        .await
        .assert_redirect_to(&edit_url);
    let item = MenuItem::query()
        .filter(MenuItem::id.eq(item.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(item.image_display_size, "128px");

    Ok(())
}

#[laravel::test]
async fn global_admins_manage_restaurant_admin_access(app: Application) -> laravel::Result<()> {
    let global_admin = admin_user().await?;

    for (name, slug) in [("First Restaurant", "first"), ("Second Restaurant", "second")] {
        app.post("/admin/restaurants")
            .acting_as(&global_admin)
            .form([("name", name), ("slug", slug), ("tax_rate", "0.0800")])
            .await
            .assert_redirect_to(format!("/admin/restaurants/{slug}/menus"));
    }
    app.post("/admin/restaurants/first/menus")
        .acting_as(&global_admin)
        .form([("name", "Main Menu"), ("slug", "main")])
        .await
        .assert_redirect_to("/admin/restaurants/first/menus");

    let first = Restaurant::query()
        .filter(Restaurant::slug.eq("first"))
        .first()
        .await?
        .unwrap();
    let first_menu = Menu::query()
        .filter(Menu::restaurant_id.eq(first.id))
        .first()
        .await?
        .unwrap();
    let second = Restaurant::query()
        .filter(Restaurant::slug.eq("second"))
        .first()
        .await?
        .unwrap();
    let first_id = first.id.to_string();
    let second_id = second.id.to_string();

    app.get("/admin/users")
        .acting_as(&global_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index");

    app.post("/admin/users")
        .acting_as(&global_admin)
        .form([
            ("name", "Restaurant Manager"),
            ("email", "manager@example.com"),
            ("password", "manager-password-123"),
            ("restaurant_ids[]", first_id.as_str()),
            ("restaurant_ids[]", second_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let manager = User::query()
        .filter(User::email.eq("manager@example.com"))
        .first()
        .await?
        .unwrap();
    app.assert_database_has(
        "restaurant_user",
        json!({ "user_id": manager.id, "restaurant_id": first.id }),
    )
    .await;
    app.assert_database_has(
        "restaurant_user",
        json!({ "user_id": manager.id, "restaurant_id": second.id }),
    )
    .await;

    app.post("/login")
        .form([("email", "manager@example.com"), ("password", "manager-password-123")])
        .await
        .assert_redirect_to("/admin/restaurants");

    app.get("/admin/restaurants/first/menus")
        .acting_as(&manager)
        .await
        .assert_ok();
    app.get("/admin/restaurants/second/menus")
        .acting_as(&manager)
        .await
        .assert_ok();
    app.get(format!("/admin/restaurants/first/menus/{}/edit", first_menu.id))
        .acting_as(&manager)
        .await
        .assert_ok();
    app.post("/admin/restaurants")
        .acting_as(&manager)
        .form([
            ("name", "Unauthorized Restaurant"),
            ("slug", "unauthorized"),
            ("tax_rate", "0.0800"),
        ])
        .await
        .assert_forbidden();
    app.get("/admin/users").acting_as(&manager).await.assert_forbidden();
    app.post(format!("/admin/users/{}/restaurants", global_admin.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.post(format!("/admin/users/{}/restaurants", manager.id))
        .acting_as(&global_admin)
        .form([("restaurant_ids[]", second_id.as_str())])
        .await
        .assert_redirect_to("/admin/users");

    app.get("/admin/restaurants/first/menus")
        .acting_as(&manager)
        .await
        .assert_not_found();
    app.get(format!("/admin/restaurants/first/menus/{}/edit", first_menu.id))
        .acting_as(&manager)
        .await
        .assert_not_found();
    app.get("/admin/restaurants/second/menus")
        .acting_as(&manager)
        .await
        .assert_ok();

    Ok(())
}
