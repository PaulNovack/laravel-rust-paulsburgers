# BurgerJoint

BurgerJoint is a kiosk-style ordering demo built with Laravel for Rust, Inertia, React, TypeScript, and Tailwind. It supports multiple restaurants and menus, touch ordering, optional speech services, and shopping lists.

## Run locally

FYI: I commited some files that would normally not be commited just to make set up a little easier.  Since nothing here is really sensitive information.

1. Copy the checked-in `.env.example` to `.env` and configure it for a supported database. The selected database driver must be enabled in `Cargo.toml`. Keep `.env` private; do not commit it.
2. Install frontend dependencies and build the Rust application:

   ```sh
   npm install
   cargo build
   ```

3. Apply migrations and seed the catalog:

   ```sh
   cargo run -- migrate
   cargo run -- db:seed
   ```

4. Start the app and Vite:

   ```sh
   cargo run
   npm run dev:vite
   ```

## Run with Docker

No `.env` setup is required for Docker. From the repository root, run this one command:

```sh
./docker/up.sh -d
```

The script creates a private `.env.docker` file with generated credentials if it does not already exist, then Docker Compose builds the Rust application and frontend, starts MySQL, applies migrations, seeds every restaurant and menu JSON file in `database/data/menus/` on the first setup, and creates an administrator. Voice services are disabled by default, so the first run does not download Whisper or Piper models. To enable them, set `VOICE_SERVICES_ENABLED=true` in `.env.docker` before starting the app; the first enabled startup downloads about 200 MiB of models and needs internet access. Neither `.env` nor `.env.docker` should be committed to the repository; `.env.example` is the local-development template. Open `http://localhost:8000`. The generated administrator email and password are printed on first run and saved in `.env.docker`. MySQL is available to host tools at `127.0.0.1:3308`; the app connects to it internally on port `3306`.

The app's host port defaults to `8000`; change `APP_PORT` in `.env.docker` if another local app is already using that port. The same file contains `VOICE_SERVICES_ENABLED`, so you can toggle Whisper and Piper without changing source code.

The named MySQL, app-storage, and menu-source volumes persist database records, downloaded speech models (when enabled), uploaded images, and menu edits across restarts. Stop the services without deleting data with `docker compose --env-file .env.docker down`.

To completely reset this BurgerJoint Docker installation and install it again, run:

```sh
docker compose --env-file .env.docker down --volumes --rmi local --remove-orphans
rm -f .env.docker
./docker/up.sh -d
```

This removes this Compose project's containers, app image, network, data volumes, and generated credentials; it does not remove Docker resources belonging to other projects. The setup script generates fresh credentials on the next run. Keep `.env.docker` private because it contains them.

The Docker build uses the current host checkout, but source files are not live-mounted. After changing Rust, frontend, or Docker source files on the host, rerun `./docker/up.sh -d` to rebuild and recreate the app while preserving its data volumes. To apply host changes to menu JSON files to the persistent database, rebuild first and then run `docker compose --env-file .env.docker exec -T app /app/target/release/burgerjoint db:seed`; this upserts all bundled menus and can replace database-side edits to those menus.

The downloaded Whisper checkpoint is from [ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp) (MIT). The Piper Amy voice checkpoint is from [rhasspy/piper-voices](https://huggingface.co/rhasspy/piper-voices); its model card references [MycroftAI Mimic 3 voices](https://github.com/MycroftAI/mimic3-voices), whose repository is licensed CC BY-SA 4.0. Review those upstream terms before redistributing model files.

## Customer ordering and monitor screens

Select a restaurant and menu from the home page, then open the experience that fits the customer or monitor:

| Experience | URL | Use |
| --- | --- | --- |
| Clickable menu | `/restaurants/{restaurant}/menus/{menu}` | Customers tap menu items, choose customizations, and build an order. If screen assignments are configured, this URL uses screen 1. |
| Category browser | `/restaurants/{restaurant}/menus/{menu}/categories` | Customers browse categories and select items from a category-first touchscreen layout. |
| Speech ordering | `/restaurants/{restaurant}/menus/{menu}/speakorder` | A voice-focused ordering screen for spoken item and order commands. Requires `VOICE_SERVICES_ENABLED=true` and browser microphone permission; otherwise this URL opens the regular touch-ordering screen. |
| Assigned display | `/restaurants/{restaurant}/menus/{menu}/display/{display}` | Opens a configured screen by its screen number, for example `/display/2`. |
| Rotating display | `/restaurants/{restaurant}/menus/{menu}/rotate` | Cycles through configured screens in number order on one monitor and refreshes menu data after each complete cycle. |

To configure monitor screens, sign in as an administrator, open a menu, and choose **Screens**. Add up to ten screens, assign the menu items for each screen, and choose **Menu grid** or **Categorical** layout. Choose **Clickable** when customers should be able to add items, or **Display-only** for a menu board that cannot be used to add items. Select which clickable screen shows the order panel; other clickable screens can still add items without showing that panel. Categorical screens have category navigation and are always clickable order screens. The **Show order panel on rotation page** setting is on by default; turn it off to make the rotating page display-only and hide its order and voice controls. Save the menu, then open the screen URL shown in the Screens tab on its monitor.

For several monitors above checkout, assign different items or categories to each screen and open each screen's URL on its monitor. Use **Display-only** for static menu boards; use **Clickable** on the ordering screen. If you have one monitor, open the rotation URL instead and set the rotation interval in the Screens tab (10 seconds by default; 1–300 seconds). Order state belongs to a browser session: screens that need to show the same active order must use the same browser session; separate sessions have separate orders. Static display-only boards do not need a shared order session.

Public kiosk pages fill the viewport and do not scroll. Menu text and item tiles resize with the available screen space; rotating displays distribute tile rows across the screen using the menu's configured column count. If content still overflows, the kiosk displays a warning recommending that items be split across screens. The Screens tab shows each screen's assigned item-panel count and warns above the recommended 15 panels per screen.

Pay Now saves the current cart as a submitted order with a durable order ID, then clears the active cart; it does not process a payment. Cancel order and the spoken “clear order” command save non-empty carts as cancelled orders before clearing them. Restaurant admins can filter the 100 most recent orders by Submitted, Completed, or Cancelled at `/admin/restaurants/{restaurant}/orders` and mark submitted orders as completed. History begins when the orders migration is applied; items cleared before then cannot be recovered.

In the category browser, customers can choose a category, add its items, and select customization options. Admins can open it from the menu editor’s Menu links. Each customization group has a “Read options aloud” setting; it defaults off so speech prompts do not enumerate long option lists.

## Menus

Menu data is stored in `database/data/menus/`, one JSON file per restaurant/menu. The build embeds all JSON files in that directory. Seed all menu files with `cargo run -- db:seed`, or load one menu by its restaurant and menu slugs:

```sh
cargo run -- menu:load nonas-italian-grill dinner-menu
```

Menu item IDs must be unique across all JSON files. These IDs are internal identifiers; the app assigns display and ordering numbers sequentially from 1 across each restaurant's menus, ordered by source ID. Items can define optional customization groups and options; groups may differ by category or item and may include price adjustments. Items without groups remain uncustomizable when `item_customizations_enabled` is true. The Nona's Italian Grill menu includes priced pizza toppings and sandwich pasta substitutions; the source page does not list sandwich topping options. Its configured tax rate is 8.25% and should be confirmed with the restaurant.

In the admin menu editor, each item can optionally have an **Order in category** value. Use a unique positive whole number within each category; ranked items appear first in ascending order, and unranked items follow alphabetically. Different categories may reuse the same rank.

In the category browser and menu-grid displays, including rotating displays, item photos fill their tile backgrounds behind the text when **Image as Background** is enabled. In the admin menu editor, enable it per item or use **Set all as Image As Background** to set it for every item with an uploaded photo in the current menu only, regardless of search or category filters. Customers can tap anywhere on a tile to add it; items with customization options open their choices.

The menu editor's **Menu text and tile size** and **Customization group font size** settings each offer X-Small, Small, Medium, Large, and X-Large. Menu text and tile sizing applies across compact and regular display layouts; customization-dialog sizing applies in both the category browser and rotating menu displays.

Admins can also set the **Item number and price background color** per menu and turn on its **Overlay** toggle. When Overlay is on, item numbers and prices on tiles with **Image as Background** use a transparent background and the white text treatment of the item name. When off, the selected color is used at 60% opacity; other tiles retain the menu accent color.

The same menu appearance settings include **Display Menu Item #**, which controls whether item numbers appear next to prices on the menu display. It defaults to on; turning it off hides the number while keeping prices and item sizes visible.

The menu editor also provides separate **Order panel font** and **All other panels font** selectors. The default preserves the current Instrument Sans/system fallback stack. The selectors include the listed system and web fonts; selected web fonts load on demand from Google Fonts.

## Restaurant administration

Set `ADMIN_EMAIL` and a unique `ADMIN_PASSWORD` of 12–72 bytes in the environment, then run `cargo run -- migrate` and `cargo run -- admin:bootstrap` to create the first all-restaurant administrator. Sign in at `/login` and use `/admin/restaurants` to create restaurants and their menus. Open a menu from its restaurant's menu list to edit its items, condiments, toppings, category choices (such as salad dressings or pizza toppings), and complete menu JSON; saving updates both the database and its source JSON file. Use **Manage users** to create restaurant-admin accounts and assign one or more restaurants; assignments can be changed or revoked later. Restaurant admins can access only their assigned restaurants and menus, while only all-restaurant admins can create restaurants or manage user access. Menu slugs are unique within each restaurant; new menus use the standard theme and are active by default.

Each menu can choose 2–6 item columns; the default is 3. The Details tab controls menu text and tile sizing with Small, Normal, and Large presets; the selected sizes apply consistently to speech-only, clickable, and categorical menu pages. Small is useful for fitting more menu items on screen. The Screens tab also lets admins reorder categories separately for each screen; this order is shared by speech and clickable pages. Nona's dinner menu uses display 1 for the order panel and its first four categories, with the remaining categories on menu-only display 2.

Assigned and rotating monitor displays flow item tiles from all assigned categories into one shared grid, with category labels shown on each tile and no more than five columns. At five columns, up to 15 tiles fit in three rows. This layout changes only visual placement; it does not change which screen items are assigned to.

Use `speech_replacements` for phrase fragments that should be corrected anywhere in a transcript. Use `speech_phrase_replacements` for exact complete-transcript corrections; phrases are normalized before matching, and menu-specific corrections override global corrections with the same heard phrase. Menu-specific corrections are upserted by `menu:load`.

In the admin menu editor, open **Customization groups**, edit or add a choice, and enable **Use quantity selector and voice quantity commands**. Set the minimum, maximum, and per-unit price there. Then open **Menu items** and assign that group to each item that offers the choice. Set the item's included amount in **Default toppings** (for example, `2 Beef Patties`). Save the menu to apply the configuration.

Use `category_customizations` for category-wide options and an item's `customization_groups` field to override them (including `[]` to opt out). Each group's `options` may include `aliases` and a `price_delta_cents` integer. To make an option countable, set `allow_multiple` and configure its inclusive `min_quantity` and `max_quantity`; `price_delta_cents` is then charged per unit changed from the quantity included in the item's `toppings`. For example:

```json
{
  "item_customizations_enabled": true,
  "category_customizations": {
    "Pizza": [
      {
        "name": "Extra toppings",
        "max_selections": null,
        "options": [
          {
            "name": "Meatballs",
            "aliases": ["meatball"],
            "price_delta_cents": 75,
            "allow_multiple": true,
            "min_quantity": 0,
            "max_quantity": 6
          }
        ]
      }
    ]
  }
}
```

For countable options, a phrase such as "4 Meatballs" sets the total quantity, including the default quantity. The price changes by `(requested quantity - included quantity) × price_delta_cents`. In the voice customization dialog, "increase" and "decrease" change the quantity by one; "remove" sets it to the configured minimum. Existing menu files that omit quantity settings remain single-choice options. A choice named "None" is displayed last. Menu item image uploads accept AVIF alongside the existing image formats and are stored as center-cropped 640x640 WebP files. `menu:load` upserts the selected menu and does not delete stale items if they are removed from its JSON; run `db:seed` to upsert every embedded menu.

Committed menu fixtures should include a non-empty `test_phrases` array with example speech and its expected action, item, quantity, and modifiers. `cargo test` runs those fixtures against their restaurant's menu; runtime-created `admin-*.json` menus may omit parser examples.

## Speech services

Use this same codebase for both voice-enabled and touch-only deployments; no speech-specific source branch is needed. Whisper transcription and Piper speech synthesis are controlled together by `VOICE_SERVICES_ENABLED`, which defaults to `false`. When disabled, the voice UI and speech API endpoints are unavailable, and Docker skips downloading the Whisper and Piper models. Set `VOICE_SERVICES_ENABLED=true` in `.env` or `.env.docker` to enable both services; configure `WHISPER_MODEL_PATH`, `WHISPER_THREADS`, `PIPER_MODEL_PATH`, and `PIPER_CONFIG_PATH`, and keep model files out of source control. Voice capture timing is configurable with `VOICE_SILENCE_TIMEOUT_MS` (default `1000`), `VOICE_SILENCE_POLL_INTERVAL_MS` (default `100`), and `VOICE_MAX_SEGMENT_DURATION_MS` (default `30000`). These values must be greater than zero when voice services are enabled. The API endpoints are `POST /api/transcribe` (16-bit PCM WAV upload) and `POST /api/speak` (JSON `{ "text": "..." }`). Disabling the flag stops voice inference and model downloads, but the optional Rust dependencies remain compiled into the application.

## Checks

```sh
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
npm run build
```
