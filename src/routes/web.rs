use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, auth, menu_editor, order_completions, order_history, orders, shopping_list, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/admin/restaurants", admin::restaurants);
        route.post("/admin/restaurants", admin::create_restaurant);
        route.get("/admin/restaurants/{restaurant:slug}/menus", admin::menus);
        route.get("/admin/restaurants/{restaurant:slug}/orders", order_history::index);
        route.post(
            "/admin/restaurants/{restaurant:slug}/orders/{order}/complete",
            order_completions::store,
        );
        route.post("/admin/restaurants/{restaurant:slug}/menus", admin::create_menu);
        route.get(
            "/admin/restaurants/{restaurant:slug}/menus/{menu}/edit",
            menu_editor::edit,
        );
        route.put(
            "/admin/restaurants/{restaurant:slug}/menus/{menu}/edit",
            menu_editor::update,
        );
        route.post(
            "/admin/restaurants/{restaurant:slug}/menus/{menu}/edit/items/{menu_item}/image",
            menu_editor::upload_item_image,
        );
        route.get("/admin/users", admin::users);
        route.post("/admin/users", admin::store_user);
        route.post("/admin/users/{user}/restaurants", admin::update_user_restaurants);
    });

    route.permanent_redirect(
        "/restaurants/ivetts-italian-grill/menus/{*path}",
        "/restaurants/nonas-italian-grill/menus/{*path}",
    );
    route.get("/restaurants/{restaurant}/menus/{menu}", orders::show);
    route.get(
        "/restaurants/{restaurant}/menus/{menu}/categories",
        orders::show_categories,
    );
    route.get("/restaurants/{restaurant}/menus/{menu}/order", orders::show);
    route.get(
        "/restaurants/{restaurant}/menus/{menu}/display/{display}",
        orders::show_display,
    );
    route.get(
        "/restaurants/{restaurant}/menus/{menu}/speakorder",
        orders::show_speak_order,
    );
    route.get(
        "/restaurants/{restaurant}/menus/{menu}/rotate",
        orders::show_rotating_display,
    );
    route.get("/restaurants/{restaurant}/menus/{menu}/list", shopping_list::show);
    route.get("/restaurants/{restaurant}/menus/{menu}/order/state", orders::state);
    route.post("/restaurants/{restaurant}/menus/{menu}/order/command", orders::command);
    route.post("/restaurants/{restaurant}/menus/{menu}/order/clear", orders::clear);
    route.post("/restaurants/{restaurant}/menus/{menu}/order/submit", orders::submit);
    route.get(
        "/restaurants/{restaurant}/menus/{menu}/list/state",
        shopping_list::state,
    );
    route.post(
        "/restaurants/{restaurant}/menus/{menu}/list/command",
        shopping_list::command,
    );
    route.post(
        "/restaurants/{restaurant}/menus/{menu}/list/clear",
        shopping_list::clear,
    );

    route.fallback(async || laravel::abort(404));
}
