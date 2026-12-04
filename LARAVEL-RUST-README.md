# BurgerJoint

BurgerJoint is a Laravel for Rust application port of the Paul’s Burgers ordering demo. It includes a database-backed menu and command parser, order and shopping-list sessions, and local Rust-native speech services.

## Setup

1. Configure `.env` for a supported database. The selected Laravel for Rust database driver must be enabled in `Cargo.toml`.
2. Install the Rust and Node.js dependencies:

   ```sh
   cargo build
   npm install
   ```

3. Apply migrations and seed the menu, toppings, command vocabulary, quantity terms, and tax rate:

   ```sh
   cargo run -- migrate
   cargo run -- db:seed
   ```

   The project CLI can also be used as `laravel migrate` and `laravel db:seed`.
4. Start the application and frontend development server:

   ```sh
   cargo run
   npm run dev:vite
   ```

## Restaurants, menus, and database-driven ordering

Visit `/` to choose an active restaurant and menu. Their slugs determine the active ordering context at `/restaurants/{restaurantSlug}/menus/{menuSlug}`. The default seed creates Paul's Burgers and its Main Menu from [`database/data/menu.json`](database/data/menu.json).

Add restaurants to `restaurants`, menus to `menus` using their owning `restaurant_id`, and assign menu catalog entries through `menu_items.menu_id`. Menu item IDs are unique across the database; aliases such as `#3` are stored per item, so different menus may use the same spoken item number. Each restaurant has its own `tax_rate`.

Each menu stores its own `primary_color`, `accent_color`, `background_color`, `surface_color`, and `layout`. Colors accept six-digit hex values; layouts are `classic` (the reference layout), `compact`, or `cards`. These settings are currently edited in the database, not through an admin screen. At kiosk-sized viewports, the ordering page fills the screen with the order and voice controls on the left and the complete, compact multi-column menu on the right, without internal menu scrolling. The restaurant/navigation header can be toggled to free vertical space. Size variants share one tile while keeping separate menu numbers, prices, and add actions. Full topping lists wrap rather than being clipped. The `/restaurants/{restaurant}/menus/{menu}/speakorder` page automatically listens for voice commands without showing ordering controls; the browser must allow microphone access, and a retry control appears if permission is blocked. Narrower screens stack the layout.

Runtime parsing reads these database tables:

- `command_keywords` and `quantity_terms`: shared command phrases and number words mapped to quantities.
- `speech_replacements`: general ASR phrase corrections shared by every menu.
- `menu_items.aliases`: item names, spoken menu numbers, and menu-specific transcript variants.
- `menu_modifiers`: canonical modifiers and spoken aliases scoped to a menu.
- `menu_speech_replacements`: menu-specific ASR phrase corrections, matched on whole words and applied before parsing.
- `menu_toppings`: shared fallback modifier names and aliases.

Add common grammar and number words to the shared tables, and put menu-specific item aliases, modifier synonyms, and ASR phrase corrections in that menu's records. General phrase corrections apply to every menu; a menu-specific correction with the same heard phrase overrides the general one. Speech replacements are plain phrase-to-phrase data rather than executable regexes; longest whole-word matches are applied once before item matching. For the seed menu, configure menu-specific replacements in `database/data/menu.json`. Matching applies shared number/plural normalization and conservative fuzzy matching only to the active menu's vocabulary. Re-running `db:seed` updates the catalog and built-in vocabulary from the seeder, so back up any database customizations that overlap those built-in records first.

For ordering, common lead-ins such as “I like” and “I'd like to” are stored as add-command phrases. Spoken menu numbers like “number ones” normalize to the matching numeric alias, and recognized modifiers can be included, such as “I'd like to number one with ranch dressing.” “Adding number six” and “Add a number of five” are accepted as add commands for menu items `#6` and `#5`. Added and removed modifiers remain visible on their order line (for example, `Add: Ranch Dressing`). Saying “cancel number two” removes menu item `#2`, including when speech recognition prefixes the command with “(silence)”; “cancel order” clears the whole order. Remove and clear actions use the same item and modifier matching.

## Speech models

Speech recognition and synthesis run in-process through Rust crates: Whisper uses its native whisper.cpp backend, and Piper uses `piper-rs`. No Python speech-service processes are required.

Download a whisper.cpp-compatible Whisper model and a Piper voice model plus its matching JSON config. The defaults are:

```dotenv
WHISPER_MODEL_PATH=storage/app/models/ggml-base.en.bin
PIPER_MODEL_PATH=storage/app/models/en_US-amy-low.onnx
PIPER_CONFIG_PATH=storage/app/models/en_US-amy-low.onnx.json
```

Create `storage/app/models/` and place the model files there, or set these variables to their actual locations. Keep the model files out of source control. The speech endpoints return an explanatory service-unavailable response when their configured model cannot be loaded.

`POST /api/transcribe` accepts a 16-bit PCM WAV upload; browser recordings are converted to mono 16 kHz WAV by the frontend. `POST /api/speak` accepts JSON containing a `text` field and returns WAV audio.

The voice-command control listens continuously after the user starts it. Each utterance is submitted after about one second of silence, then listening resumes until the user clicks Stop listening. A 30-second segment limit prevents a single utterance from growing indefinitely. Microphone access requires browser permission.

## Checks

```sh
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
npm run build
```
