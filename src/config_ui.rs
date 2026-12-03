//! Jade's config screens: HomeConfigScreen, WailaConfigScreen, PluginsConfigScreen and ProfileConfigScreen, as the
//! mod's own screen over the world (`mod_screen_open`). The controls are Sunrise's screen widgets mounted in
//! `screen_init_post` (`Button`, `CycleButton`, `Checkbox`, `Slider`, `TextField`, `StringWidget`), so the game owns
//! drawing, hover, focus, Tab traversal and input for them. Only three widgets are Jade's own: the key binding button
//! (it takes the next key pressed), and the overlay preview with its position adjuster (it draws Jade's box).
//!
//! The settings store (`opts.rs`) keeps every change at once (so `Done`, not Java's Save & Quit and Cancel); a slider
//! is written a moment after it stops moving. A page holds as many rows as fit the window and the pager buttons move
//! between pages; the search box narrows the rows. The list's scrolling, the navigation column and the cards of
//! Java's screens wait on a scroll panel with interactive rows (sunrise-org/sunrise#7273).
//!
//! Widgets are only mounted from hooks that hold the screen's widget table, so a widget's callback records what to
//! redraw (`Dirty`) and `tick` rebuilds the page.
//!
//! Sunrise has no way into another screen's page: the screens open from Jade's Open Config key, `/jadec config` and
//! Options › Mods' Config button. Jade's key binds can be rebound and reset right here through
//! `ModKeyMappingRef::set_binding` and `reset_binding`, staying in sync with Controls.
//!
//! Its words are the jar's language files (shipped in assets), keys named beside each use.
use crate::client;
use crate::gfx::{self, Gfx, colored};
use crate::opts::{self, ID, tr};
use crate::overlay;
use crate::theme;
use mod_api::client::widgets::{
    Button, Checkbox, CycleButton, MultiLineTextWidget, ScreenWidget, ScreenWidgetId,
    ScreenWidgets, Slider, StringWidget, TextField, WidgetNarration, WidgetTooltip,
};
use mod_api::*;
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// A row's height in the list, and the room above the first row and below the last.
const ROW: f32 = 22.0;
const TOP: f32 = 34.0;
const FOOTER: f32 = 32.0;
/// The widest a row is.
const ROW_WIDTH: f32 = 360.0;
/// A row's value widget, and the reset button after it.
const VALUE_W: f32 = 100.0;
const RESET_W: f32 = 20.0;
/// OptionsList.OPTION_ON and OPTION_OFF.
const ON_COLOR: u32 = 0xB9_F6CA;
const OFF_COLOR: u32 = 0xFF_8A80;
const DANGER: u32 = 0xFFFF_5555;
const WHITE: u32 = 0xFFFF_FFFF;
/// How long a slider rests before its value is written to the file.
const COMMIT_AFTER: Duration = Duration::from_millis(300);

/// What a page is made of, in WailaConfigScreen's and PluginsConfigScreen's order.
#[derive(Clone, Copy)]
pub(crate) enum PageItem {
    /// A section, by its title's language key.
    Head(&'static str),
    Danger(&'static str),
    /// An option, how deep under the one above it (OptionValue.parent).
    Opt(&'static str, u8),
    /// A numeric option: its depth, least, most, step, and whether it reads in percent.
    Slide(&'static str, u8, f32, f32, f32, bool),
    /// One of JadeKeys, by name.
    Key(&'static str),
    Adjust,
    Reload,
    Reset,
}
use PageItem::{Adjust, Danger, Head, Key, Opt, Reload, Reset, Slide};

/// WailaConfigScreen.createOptions. The options this port keeps that Java's screen doesn't show are in their sections:
/// no setting is left without a row.
const MOD_PAGE: &[PageItem] = &[
    Head("config.jade.general"),
    Opt("debug_mode", 0),
    Opt("display_tooltip", 0),
    Opt("display_entities", 0),
    Opt("display_bosses", 1),
    Opt("display_blocks", 0),
    Opt("display_fluids", 1),
    Opt("builtin_camouflage", 1),
    Opt("display_mode", 0),
    Opt("item_mod_name", 0),
    Opt("hide_from_guis", 0),
    Opt("hide_from_tab_list", 0),
    Opt("boss_bar_overlap", 0),
    Slide("reach_distance", 0, 0.0, 20.0, 0.5, false),
    Opt("perspective_mode", 0),
    Head("config.jade.overlay"),
    Adjust,
    Opt("overlay_x", 1),
    Opt("position", 1),
    Opt("overlay_theme", 0),
    Opt("theme_style", 1),
    Slide("overlay_alpha", 0, 0.0, 100.0, 1.0, true),
    Slide("scale", 0, 0.2, 2.0, 0.01, false),
    Opt("display_item", 0),
    Opt("animation", 0),
    Head("config.jade.key_binds"),
    Key("config"),
    Key("show_overlay"),
    Key("toggle_liquid"),
    Key("show_recipes"),
    Key("show_uses"),
    Key("narrate"),
    Key("show_details"),
    Head("config.jade.accessibility"),
    Opt("accessibility_plugin", 0),
    Opt("tts_mode", 0),
    Opt("narrate_keys", 0),
    Opt("always_list_mode", 0),
    Slide("text_background_opacity", 0, 0.0, 100.0, 1.0, true),
    Opt("flip_main_hand", 0),
    Danger("config.jade.danger_zone"),
    Reload,
    Reset,
];

/// The plugin options of Jade's own plugins, by WailaClientRegistration's categories. The ranges are VanillaPlugin's
/// `addConfig`s.
const PLUGIN_PAGE: &[PageItem] = &[
    Head("config.jade.plugin_jade"),
    Opt("object_name", 0),
    Opt("mod_name", 0),
    Opt("mod_name_smaller", 1),
    Opt("mod_name_translated", 1),
    Opt("distance", 0),
    Opt("coordinates", 0),
    Opt("coordinates_rel", 1),
    Opt("block_face", 0),
    Opt("registry_name", 0),
    Opt("registry_special", 1),
    Opt("block_states", 0),
    Opt("block_properties", 0),
    Opt("loot_table", 0),
    Head("config.jade.plugin_minecraft.entity"),
    Opt("entity_health", 0),
    Slide("health_max", 1, 0.0, 200.0, 1.0, false),
    Slide("health_per_line", 1, 5.0, 40.0, 1.0, false),
    Opt("health_fractions", 1),
    Opt("entity_armor", 0),
    Slide("armor_max", 1, 0.0, 200.0, 1.0, false),
    Opt("entity_stats", 0),
    Opt("potion_effects", 0),
    Slide("effects_limit", 1, 1.0, 99.0, 1.0, false),
    Opt("item_frame", 0),
    Opt("container_entity", 0),
    Opt("mob_growth", 0),
    Opt("mob_breeding", 0),
    Opt("armor_stand", 0),
    Opt("painting", 0),
    Opt("next_entity_drop", 0),
    Opt("animal_owner", 0),
    Opt("sulfur_cube", 0),
    Opt("villager_profession", 0),
    Opt("villager_restock", 0),
    Opt("zombie_villager", 0),
    Opt("pet_armor", 0),
    Opt("pet_armor_mode", 1),
    Opt("item_tooltip", 0),
    Head("config.jade.plugin_minecraft.block"),
    Opt("breaking_progress", 0),
    Opt("harvest_tool", 0),
    Opt("harvest_new_line", 1),
    Opt("harvest_effective", 1),
    Opt("harvest_unbreakable", 1),
    Opt("harvest_creative", 1),
    Opt("brewing_stand", 0),
    Opt("tnt_stability", 0),
    Opt("beehive", 0),
    Opt("note_block", 0),
    Opt("command_block", 0),
    Opt("enchantment_power", 0),
    Opt("total_enchantment_power", 0),
    Opt("player_head", 0),
    Opt("item_storage", 0),
    Slide("storage_detailed", 1, 0.0, 54.0, 1.0, false),
    Slide("storage_normal", 1, 0.0, 54.0, 1.0, false),
    Slide("storage_names", 1, 0.0, 9.0, 1.0, false),
    Slide("storage_per_line", 1, 3.0, 27.0, 1.0, false),
    Opt("storage_sort", 1),
    Opt("energy_storage", 0),
    Opt("energy_detailed", 1),
    Opt("energy_style", 1),
    Opt("fluid_storage", 0),
    Opt("fluid_detailed", 1),
    Opt("fluid_style", 1),
    Opt("lectern", 0),
    Opt("furnace", 0),
    Opt("mob_spawner", 0),
    Opt("crop_progress", 0),
    Opt("redstone", 0),
    Opt("jukebox", 0),
    Opt("shelf", 0),
    Opt("waxed", 0),
];

/// `getConfigListView`: the access providers only with the Accessibility Plugin on.
const ACCESS_PAGE: &[PageItem] = &[
    Head("config.jade.plugin_jade_access"),
    Opt("access_sign", 0),
    Opt("access_block", 0),
    Opt("access_entity", 0),
    Opt("access_variant", 0),
    Opt("access_held", 0),
    Opt("access_npc", 0),
];

/// The option's `_desc` and `_extra_msg` (`gamerule.*.description` for the one that is a game rule in Java).
fn help(game: &dyn ClientHost, key: &str) -> (String, String) {
    let Some(lang) = opts::option_lang_key(key) else {
        return Default::default();
    };
    let desc = if lang.starts_with("gamerule.") {
        format!("{lang}.description")
    } else {
        format!("{lang}_desc")
    };
    (
        tr(game, &desc, ""),
        tr(game, &format!("{lang}_extra_msg"), ""),
    )
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Page {
    Home,
    Mod,
    Plugins,
    Profiles,
}

/// What ConfirmScreen asks.
#[derive(Clone, Copy, PartialEq)]
enum Confirm {
    Reset,
    SaveProfile(usize),
}

/// What a widget's callback leaves for `tick` to rebuild, the later the more.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Dirty {
    None,
    /// The rows and the pager.
    Body,
    /// The whole page (another page, a dialog, the position adjuster).
    All,
    /// The screen goes.
    Close,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Title,
    Toggle,
    Cycle,
    Theme,
    Style,
    Slider {
        min: f32,
        max: f32,
        step: f32,
        percent: bool,
    },
    /// JadeKeys, by index in `client::KEYS`.
    Keybind(usize),
    /// `overlay_pos`: Adjust...
    Adjust,
    Reload,
    Reset,
    /// ProfileEntry.
    Profile(usize),
}

struct Row {
    kind: Kind,
    label: String,
    key: &'static str,
    desc: String,
    /// OptionsList.Entry.getMessages, lower case: what the search looks in.
    words: String,
    /// How deep under the option above it (OptionValue.parent).
    depth: u8,
    /// `editIgnoreList`'s button on the row.
    ignore: bool,
    danger: bool,
}

struct Ui {
    page: Page,
    /// The window in GUI pixels, as last initialised.
    size: [f32; 2],
    rows: Vec<Row>,
    search: String,
    /// The page of rows shown.
    index: usize,
    /// History.previewOverlay.
    preview: bool,
    /// PreviewOptionsScreen.adjustingPosition.
    adjusting: bool,
    /// The Grass Block shown while adjusting with nothing looked at.
    sample: Option<overlay::BuiltBox>,
    confirm: Option<Confirm>,
    /// The widgets of the rows and the pager, which `Dirty::Body` replaces.
    body: Vec<ScreenWidgetId>,
    dirty: Dirty,
    /// A slider moved at this time and its value isn't in the file yet.
    commit_at: Option<Instant>,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
}

fn with_ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    UI.with_borrow_mut(|u| u.as_mut().map(f))
}

fn mark(dirty: Dirty) {
    with_ui(|ui| {
        if dirty > ui.dirty {
            ui.dirty = dirty;
        }
    });
}

fn hit([x, y, w, h]: [f32; 4], [mx, my]: [f32; 2]) -> bool {
    mx >= x && mx < x + w && my >= y && my < y + h
}

/// A page with the preview is up, where `hud` can build the box for it (PreviewOptionsScreen).
pub fn wants_box() -> bool {
    UI.with_borrow(|u| {
        u.as_ref()
            .is_some_and(|ui| matches!(ui.page, Page::Mod | Page::Plugins))
    })
}

fn new_ui(game: &dyn ClientHost) -> Ui {
    Ui {
        page: Page::Home,
        size: [0.0; 2],
        rows: Vec::new(),
        search: String::new(),
        index: 0,
        preview: opts::opt(game, "preview_overlay") != "false",
        adjusting: false,
        sample: None,
        confirm: None,
        body: Vec::new(),
        dirty: Dirty::None,
        commit_at: None,
    }
}

/// `/jadec config` and Jade's Open Config key: HomeConfigScreen over the world. Nothing where the game won't open it.
pub fn open(game: &mut dyn ClientHost) {
    open_from_mods_screen(game);
    if !game.mod_screen_open(ID) {
        UI.with_borrow_mut(|u| *u = None);
    }
}

/// Options › Mods' Config button: the game opens Jade's mod screen itself, so this only readies the screens' state
/// (HomeConfigScreen) for it.
pub fn open_from_mods_screen(game: &dyn ClientHost) {
    let ui = new_ui(game);
    UI.with_borrow_mut(|u| *u = Some(ui));
}

/// `client_tick_post`: what the widgets' callbacks left to do, a slider's value written, and the screen's end when
/// something else took its place.
pub fn tick(game: &mut dyn ClientHost) {
    if UI.with_borrow(|u| u.is_none()) {
        return;
    }
    if game.mod_screen() != Some(ID) {
        finish(game);
        return;
    }
    let (dirty, commit) = with_ui(|ui| {
        (
            std::mem::replace(&mut ui.dirty, Dirty::None),
            ui.commit_at.is_some_and(|at| at.elapsed() >= COMMIT_AFTER),
        )
    })
    .unwrap_or((Dirty::None, false));
    if commit {
        opts::commit(&*game);
        with_ui(|ui| ui.commit_at = None);
    }
    match dirty {
        Dirty::None => {}
        Dirty::Close => {
            finish(game);
            game.mod_screen_close(ID);
        }
        Dirty::Body | Dirty::All => rebuild(game, dirty),
    }
}

/// The screen goes: what was still moving is kept.
fn finish(game: &dyn ClientHost) {
    let ui = UI.with_borrow_mut(|u| u.take());
    if let Some(ui) = ui
        && (ui.commit_at.is_some() || ui.adjusting)
    {
        opts::commit(game);
    }
}

/// `screen_init_post`: the widgets of the page the screen is on, again after a resize.
pub fn init(game: &dyn ClientHost, size: [f32; 2], widgets: &mut dyn ScreenWidgets) {
    let layout = UI.with_borrow_mut(|u| {
        let ui = u.get_or_insert_with(|| new_ui(game));
        ui.size = size;
        ui.dirty = Dirty::None;
        layout(game, ui)
    });
    mount(widgets, layout.chrome);
    let body = mount(widgets, layout.body);
    with_ui(|ui| ui.body = body);
}

/// A page rebuilt from `tick`: its rows alone, or everything.
fn rebuild(game: &mut dyn ClientHost, dirty: Dirty) {
    let Some((layout, old)) = with_ui(|ui| (layout(&*game, ui), std::mem::take(&mut ui.body)))
    else {
        return;
    };
    let Some(widgets) = game.screen_widgets() else {
        return;
    };
    let body = if dirty == Dirty::Body {
        for id in old {
            widgets.remove(id);
        }
        mount(widgets, layout.body)
    } else {
        widgets.clear();
        mount(widgets, layout.chrome);
        mount(widgets, layout.body)
    };
    with_ui(|ui| ui.body = body);
}

/// A widget to mount. The large ones are boxed.
enum Item {
    Button(Box<Button>),
    Field(Box<TextField>),
    Widget(Box<dyn ScreenWidget>),
}

fn widget(w: impl ScreenWidget) -> Item {
    Item::Widget(Box::new(w))
}

fn mount(widgets: &mut dyn ScreenWidgets, items: Vec<Item>) -> Vec<ScreenWidgetId> {
    items
        .into_iter()
        .map(|item| match item {
            Item::Button(b) => widgets.add_button(*b),
            Item::Field(f) => widgets.add_text_field(*f),
            Item::Widget(w) => widgets.add_widget(w),
        })
        .collect()
}

/// What a page puts on the screen: the controls that stay, and the rows with their pager.
struct Layout {
    chrome: Vec<Item>,
    body: Vec<Item>,
}

/// A bare line of text, centred in `rect`.
fn centered(rect: [f32; 4], text: Text, color: u32) -> Item {
    widget(StringWidget::new(rect, text).centered(true).color(color))
}

fn layout(game: &dyn ClientHost, ui: &Ui) -> Layout {
    let mut out = Layout {
        chrome: Vec::new(),
        body: Vec::new(),
    };
    if let Some(confirm) = ui.confirm {
        confirm_items(game, ui, confirm, &mut out.chrome);
    } else if ui.adjusting {
        out.chrome.push(widget(Preview::new(true, ui.size)));
    } else if ui.page == Page::Home {
        home_items(game, ui.size, &mut out.chrome);
    } else {
        list_items(game, ui, &mut out);
    }
    out
}

/// HomeConfigScreen.
fn home_items(game: &dyn ClientHost, [w, h]: [f32; 2], out: &mut Vec<Item>) {
    let (cx, mid) = ((w / 2.0).floor(), (h / 2.0).floor());
    let line = |text: String, y: f32| {
        widget(
            StringWidget::new([0.0, y, w, 12.0], gfx::rich(&text))
                .centered(true)
                .color(0xFFE0_E0E0),
        )
    };
    out.push(line(
        format!(
            "§f{}",
            tr(game, "gui.jade.configuration", "Jade Configuration")
        ),
        mid - 62.0,
    ));
    out.push(line(
        tr(
            game,
            "gui.jade.configuration.desc1",
            "a §fUI enhancement§r mod that",
        ),
        mid - 44.0,
    ));
    out.push(line(
        tr(
            game,
            "gui.jade.configuration.desc2",
            "§fdisplays information§r about what §fyou are looking at§r.",
        ),
        mid - 32.0,
    ));
    let wide = 110.0f32.min((w / 2.0 - 40.0).max(60.0));
    for (rect, lang, fallback, page) in [
        (
            [cx - 5.0 - wide, mid - 10.0, wide, 20.0],
            "gui.jade.jade_settings",
            "Mod Settings",
            Page::Mod,
        ),
        (
            [cx + 5.0, mid - 10.0, wide, 20.0],
            "gui.jade.plugin_settings",
            "Plugin Settings",
            Page::Plugins,
        ),
        (
            [cx - 5.0 - wide, mid + 14.0, 2.0 * wide + 10.0, 20.0],
            "gui.jade.profile_settings",
            "Configuration Profile Settings",
            Page::Profiles,
        ),
    ] {
        out.push(Item::Button(Box::new(Button::new(
            rect,
            Text::literal(tr(game, lang, fallback)),
            move |_, host| enter(&*host, page),
        ))));
    }
    out.push(Item::Button(Box::new(Button::new(
        [cx - 50.0, mid + 38.0, 100.0, 20.0],
        Text::literal(tr(game, "gui.done", "Done")),
        |_, _| mark(Dirty::Close),
    ))));
    out.push(line(
        tr(game, "gui.jade.by", "Made with %s by Snownee").replace("%s", "§c\u{2764}§r"),
        h - 18.0,
    ));
}

/// Another screen of the set (`setScreen`): its rows, its own search.
fn enter(game: &dyn ClientHost, page: Page) {
    let rows = build(game, page);
    with_ui(|ui| {
        ui.page = page;
        ui.rows = rows;
        ui.search.clear();
        ui.index = 0;
        ui.confirm = None;
        ui.adjusting = false;
        ui.dirty = Dirty::All;
    });
}

/// ConfirmScreen.
fn confirm_items(game: &dyn ClientHost, ui: &Ui, confirm: Confirm, out: &mut Vec<Item>) {
    let [w, h] = ui.size;
    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    let (title, message, yes) = match confirm {
        Confirm::Reset => (
            tr(game, "config.jade.reset_settings", "Reset Settings"),
            tr(
                game,
                "config.jade.reset_settings.confirm",
                "Are you sure you wish to reset settings?",
            ),
            tr(game, "controls.reset", "Reset"),
        ),
        Confirm::SaveProfile(i) => (
            tr(game, "gui.jade.save_profile.title", "Save as Profile"),
            tr(
                game,
                "gui.jade.save_profile.message",
                "By continuing, you will save the current settings as profile %s. This will overwrite the existing profile. (Key binds will not be saved)",
            )
            .replace("%s", &profile_title(game, i)),
            tr(game, "gui.continue", "Continue"),
        ),
    };
    out.push(centered(
        [0.0, cy - 44.0, w, 12.0],
        Text::literal(title),
        WHITE,
    ));
    let text_w = w.min(320.0) - 20.0;
    out.push(widget(
        MultiLineTextWidget::new(
            [((w - text_w) / 2.0).floor(), cy - 24.0, text_w, 40.0],
            Text::literal(message),
        )
        .centered(true),
    ));
    out.push(Item::Button(Box::new(Button::new(
        [cx - 105.0, cy + 24.0, 100.0, 20.0],
        Text::literal(yes),
        move |_, host| {
            match confirm {
                // WailaConfigScreen's reset: Jade.resetConfig, and its key mappings' defaults.
                Confirm::Reset => opts::reset(&*host),
                Confirm::SaveProfile(i) => opts::save_profile(&*host, &i.to_string()),
            }
            let rows = with_ui(|ui| ui.page).map(|page| build(&*host, page));
            with_ui(|ui| {
                if let Some(rows) = rows {
                    ui.rows = rows;
                }
                ui.confirm = None;
                ui.dirty = Dirty::All;
            });
        },
    ))));
    out.push(Item::Button(Box::new(Button::new(
        [cx + 5.0, cy + 24.0, 100.0, 20.0],
        Text::literal(tr(game, "gui.cancel", "Cancel")),
        |_, _| {
            with_ui(|ui| {
                ui.confirm = None;
                ui.dirty = Dirty::All;
            });
        },
    ))));
}

/// `OPTION_ON` and `OPTION_OFF`.
fn on_off(game: &dyn ClientHost, on: bool) -> Text {
    if on {
        colored(tr(game, "options.on", "On"), ON_COLOR)
    } else {
        colored(tr(game, "options.off", "Off"), OFF_COLOR)
    }
}

/// BaseOptionsScreen: the search box over the rows, the buttons under them.
fn list_items(game: &dyn ClientHost, ui: &Ui, out: &mut Layout) {
    let [w, h] = ui.size;
    let search_w = (w - 20.0).clamp(0.0, 220.0);
    out.chrome.push(Item::Field(Box::new(
        TextField::new([((w - search_w) / 2.0).floor(), 8.0, search_w, 18.0], 64)
            .value(ui.search.as_str())
            .hint(Text::literal(tr(game, "gui.jade.search.hint", "Search...")))
            .on_change(|text, _| {
                with_ui(|ui| {
                    ui.search = text.to_owned();
                    ui.index = 0;
                    ui.dirty = ui.dirty.max_with(Dirty::Body);
                });
            }),
    )));
    out.chrome.push(Item::Button(Box::new(Button::new(
        [w - 100.0, h - 25.0, 90.0, 20.0],
        Text::literal(tr(game, "gui.done", "Done")),
        |_, _| {
            with_ui(|ui| {
                ui.page = Page::Home;
                ui.rows.clear();
                ui.search.clear();
                ui.index = 0;
                ui.dirty = Dirty::All;
            });
        },
    ))));
    let previewing = matches!(ui.page, Page::Mod | Page::Plugins);
    if previewing && game.local_player().is_some() {
        let label = |game: &dyn ClientHost, on: bool| {
            Text::literal(format!("{}: ", tr(game, "gui.jade.preview", "Preview")))
                .append(on_off(game, on))
        };
        out.chrome.push(Item::Button(Box::new(Button::new(
            [10.0, h - 25.0, 85.0, 20.0],
            label(game, ui.preview),
            move |state, host| {
                let on = with_ui(|ui| {
                    ui.preview = !ui.preview;
                    ui.preview
                })
                .unwrap_or(false);
                opts::set(&*host, "preview_overlay", if on { "true" } else { "false" });
                state.message = label(&*host, on);
            },
        ))));
    }
    // The rows.
    let visible = filter_rows(&ui.rows, &ui.search);
    let per = rows_per_page(h);
    let pages = visible.len().div_ceil(per).max(1);
    let index = ui.index.min(pages - 1);
    let row_w = (w - 20.0).clamp(0.0, ROW_WIDTH);
    let left = ((w - row_w) / 2.0).floor();
    for (at, row) in visible.iter().skip(index * per).take(per).enumerate() {
        let y = TOP + at as f32 * ROW;
        row_items(game, ui, &ui.rows[*row], [left, y, row_w], &mut out.body);
    }
    if visible.is_empty() {
        out.body.push(centered(
            [0.0, TOP + 10.0, w, 12.0],
            Text::literal(tr(game, "gui.jade.no_results", "No results :(")),
            0xFFAA_AAAA,
        ));
    }
    if pages > 1 {
        let (cx, y) = ((w / 2.0).floor(), h - 25.0);
        out.body.push(Item::Button(Box::new(
            Button::new([cx - 90.0, y, 50.0, 20.0], Text::literal("<"), |_, _| {
                with_ui(|ui| {
                    ui.index = ui.index.saturating_sub(1);
                    ui.dirty = ui.dirty.max_with(Dirty::Body);
                });
            })
            .active(index > 0),
        )));
        out.body.push(centered(
            [cx - 38.0, y + 5.0, 76.0, 12.0],
            Text::literal(format!("{}/{pages}", index + 1)),
            WHITE,
        ));
        out.body.push(Item::Button(Box::new(
            Button::new([cx + 40.0, y, 50.0, 20.0], Text::literal(">"), |_, _| {
                with_ui(|ui| {
                    ui.index += 1;
                    ui.dirty = ui.dirty.max_with(Dirty::Body);
                });
            })
            .active(index + 1 < pages),
        )));
    }
    if previewing && !ui.adjusting {
        out.body.push(widget(Preview::new(false, ui.size)));
    }
}

impl Dirty {
    fn max_with(self, other: Dirty) -> Dirty {
        if other > self { other } else { self }
    }
}

/// How many rows a page holds: what is between the search box and the buttons.
fn rows_per_page(height: f32) -> usize {
    (((height - TOP - FOOTER) / ROW).floor().max(0.0) as usize).max(3)
}

/// OptionsList.updateSearch: what matches every word, with its section's title and the option a matching sub-option
/// belongs to.
fn filter_rows(rows: &[Row], search: &str) -> Vec<usize> {
    let text = search.trim().to_lowercase();
    if text.is_empty() {
        return (0..rows.len()).collect();
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut keep = vec![false; rows.len()];
    let (mut title, mut primary) = (None, None);
    for (i, row) in rows.iter().enumerate() {
        if row.kind == Kind::Title {
            title = Some(i);
            primary = None;
            continue;
        }
        if row.depth == 0 {
            primary = Some(i);
        }
        if words.iter().all(|w| row.words.contains(*w)) {
            keep[i] = true;
            if row.depth > 0
                && let Some(p) = primary
            {
                keep[p] = true;
            }
            if let Some(t) = title {
                keep[t] = true;
            }
        }
    }
    (0..rows.len()).filter(|i| keep[*i]).collect()
}

fn row_enabled(page: Page, row: &Row, game: &dyn ClientHost) -> bool {
    match row.kind {
        Kind::Style => theme::style_count(game) > 1,
        Kind::Profile(_) => opts::on(game, "enable_profiles"),
        Kind::Keybind(_) if page == Page::Profiles => opts::on(game, "enable_profiles"),
        _ => true,
    }
}

fn profile_name(game: &dyn ClientHost, i: usize) -> String {
    // ProfileEntry: the name kept, or Jade.getProfilePreset's.
    let preset = opts::option("profile")
        .and_then(|o| o.values.get(i))
        .map_or("", |(_, l)| *l);
    opts::stored(game, &format!("profile_name_{i}")).unwrap_or_else(|| preset.to_owned())
}

fn profile_title(game: &dyn ClientHost, i: usize) -> String {
    let name = profile_name(game, i);
    let name = name.trim();
    if name.is_empty() {
        tr(game, &format!("config.jade.profile.{i}"), &format!("#{i}"))
    } else {
        name.to_owned()
    }
}

/// One row of the list at `[left, y, width]`: its title, its widget and the buttons beside it.
fn row_items(
    game: &dyn ClientHost,
    ui: &Ui,
    row: &Row,
    [left, y, width]: [f32; 3],
    out: &mut Vec<Item>,
) {
    let enabled = row_enabled(ui.page, row, game);
    let key = row.key;
    let indent = 12.0 * f32::from(row.depth);
    let value_x = left + width - RESET_W - 4.0 - VALUE_W;
    let value = [value_x, y, VALUE_W, 20.0];
    let tip = (!row.desc.is_empty())
        .then(|| WidgetTooltip::new(Text::literal(fill_variables(game, &row.desc))));
    if row.kind == Kind::Title {
        let color = if row.danger { DANGER } else { WHITE };
        out.push(centered(
            [left, y + 5.0, width, 12.0],
            Text::literal(row.label.as_str()),
            color,
        ));
        return;
    }
    if let Kind::Profile(i) = row.kind {
        profile_items(game, i, enabled, [left, y, width], out);
        return;
    }
    if row.kind == Kind::Toggle {
        let mut check = Checkbox::new(
            [left + indent, y, width - RESET_W - 4.0 - indent, 20.0],
            Text::literal(row.label.as_str()),
            opts::on(game, key),
        )
        .active(enabled)
        .on_change(move |on, host| {
            opts::set_cycled(&*host, key, if on { "true" } else { "false" });
            // The profile switch and the access plugin change which rows work or are there.
            if matches!(key, "enable_profiles" | "accessibility_plugin") {
                if let Some(page) = with_ui(|ui| ui.page) {
                    let rows = build(&*host, page);
                    with_ui(|ui| ui.rows = rows);
                }
                mark(Dirty::Body);
            }
        });
        if let Some(tip) = tip {
            check = check.tooltip(tip);
        }
        out.push(widget(check));
    } else {
        let label_color = if row.danger {
            DANGER
        } else if enabled {
            WHITE
        } else {
            0xFFAA_AAAA
        };
        out.push(widget(
            StringWidget::new(
                [
                    left + indent,
                    y,
                    (value_x - 4.0 - left - indent).max(0.0),
                    20.0,
                ],
                Text::literal(row.label.as_str()),
            )
            .color(label_color)
            .scrolling(true),
        ));
        value_items(game, row, enabled, value, tip, out);
    }
    if row.ignore {
        // `editIgnoreList`: the config folder with the ignore lists.
        out.push(Item::Button(Box::new(
            Button::new(
                [value_x + 80.0, y, 20.0, 20.0],
                Text::literal("\u{2630}"),
                |_, host| open_config_folder(host),
            )
            .tooltip(WidgetTooltip::new(Text::literal(tr(
                game,
                "config.jade.edit_ignore_list",
                "Edit ignore list in Files...",
            )))),
        )));
    }
    if !matches!(row.kind, Kind::Reload | Kind::Reset) {
        let (kind, key) = (row.kind, row.key);
        out.push(Item::Button(Box::new(Button::new(
            [left + width - RESET_W, y, RESET_W, 20.0],
            Text::literal("R"),
            move |_, host| {
                reset_row(&*host, kind, key);
                mark(Dirty::Body);
            },
        ))));
    }
}

/// The control of an option's row, in `rect`.
fn value_items(
    game: &dyn ClientHost,
    row: &Row,
    enabled: bool,
    rect: [f32; 4],
    tip: Option<WidgetTooltip>,
    out: &mut Vec<Item>,
) {
    let key = row.key;
    match row.kind {
        Kind::Slider {
            min,
            max,
            step,
            percent,
        } => {
            let mut slider = Slider::new(
                rect,
                f64::from(min),
                f64::from(max),
                f64::from(step),
                opts::num(game, key),
                Text::literal(row.label.as_str()),
            )
            .label_format(move |v| {
                Text::literal(if percent {
                    format!("{}%", v.round() as i64)
                } else {
                    opts::trim2(v)
                })
            })
            .active(enabled)
            .on_change(move |v, host| {
                let text = if step >= 1.0 {
                    format!("{}", v.round() as i64)
                } else {
                    opts::trim2(v)
                };
                opts::set_live(&*host, key, text);
                with_ui(|ui| ui.commit_at = Some(Instant::now()));
            });
            if let Some(tip) = tip {
                slider = slider.tooltip(tip);
            }
            out.push(widget(slider));
        }
        Kind::Keybind(i) => out.push(widget(KeybindButton::new(rect, i, enabled, tip))),
        Kind::Adjust => out.push(Item::Button(Box::new(with_tip(
            Button::new(
                rect,
                Text::literal(tr(game, "config.jade.overlay_pos.adjust", "Adjust...")),
                |_, _| {
                    with_ui(|ui| {
                        ui.adjusting = true;
                        ui.dirty = Dirty::All;
                    });
                },
            ),
            tip,
        )))),
        Kind::Reload => out.push(Item::Button(Box::new(with_tip(
            Button::new(
                rect,
                Text::literal(tr(game, "config.jade.reload_plugins.button", "Reload")),
                |_, host| {
                    opts::reload();
                    overlay::with(|c| {
                        c.block_data = None;
                        c.entity_data = None;
                    });
                    if let Some(page) = with_ui(|ui| ui.page) {
                        let rows = build(&*host, page);
                        with_ui(|ui| ui.rows = rows);
                    }
                    mark(Dirty::Body);
                },
            ),
            tip,
        )))),
        Kind::Reset => out.push(Item::Button(Box::new(with_tip(
            Button::new(
                rect,
                colored(tr(game, "controls.reset", "Reset"), DANGER & 0xFF_FFFF),
                |_, _| {
                    with_ui(|ui| {
                        ui.confirm = Some(Confirm::Reset);
                        ui.dirty = Dirty::All;
                    });
                },
            ),
            tip,
        )))),
        Kind::Cycle => {
            let Some(o) = opts::option(key) else { return };
            let current = opts::opt(game, key);
            if let Some(at) = o.values.iter().position(|(v, _)| *v == current) {
                let labels = o
                    .values
                    .iter()
                    .map(|(v, _)| Text::literal(opts::value_text(game, o, v)))
                    .collect();
                let mut cycle = CycleButton::new(rect, labels);
                cycle.set_index(at);
                let mut cycle = cycle.active(enabled).on_change(move |i, host| {
                    if let Some((v, _)) = o.values.get(i) {
                        opts::set_cycled(&*host, key, v);
                    }
                });
                if let Some(tip) = tip {
                    cycle = cycle.tooltip(tip);
                }
                out.push(widget(cycle));
            } else {
                out.push(cycle_button(game, o, rect, enabled, tip));
            }
        }
        Kind::Theme | Kind::Style => {
            if let Some(o) = opts::option(key) {
                out.push(cycle_button(game, o, rect, enabled, tip));
            }
        }
        Kind::Toggle | Kind::Title | Kind::Profile(_) => {}
    }
}

fn with_tip(b: Button, tip: Option<WidgetTooltip>) -> Button {
    match tip {
        Some(tip) => b.tooltip(tip),
        None => b,
    }
}

/// An option whose values aren't a fixed list (the themes, a dragged position): a button that steps to the next one,
/// the previous one with Shift.
fn cycle_button(
    game: &dyn ClientHost,
    o: &'static opts::Opt,
    rect: [f32; 4],
    enabled: bool,
    tip: Option<WidgetTooltip>,
) -> Item {
    Item::Button(Box::new(with_tip(
        Button::new(
            rect,
            Text::literal(opts::value_label(game, o)),
            move |state, host| {
                let back = host.modifiers().bits & 1 != 0;
                step_option(&*host, o, back);
                state.message = Text::literal(opts::value_label(&*host, o));
            },
        )
        .active(enabled),
        tip,
    )))
}

/// ProfileEntry: its name in an edit box, Use and Save.
fn profile_items(
    game: &dyn ClientHost,
    i: usize,
    enabled: bool,
    [left, y, width]: [f32; 3],
    out: &mut Vec<Item>,
) {
    let active = enabled && opts::opt(game, "profile") == i.to_string();
    let label = tr(game, &format!("config.jade.profile.{i}"), &format!("#{i}"));
    out.push(Item::Field(Box::new(
        TextField::new([left, y, width - 112.0, 20.0], 100)
            .value(profile_name(game, i))
            .hint(Text::literal(label))
            .active(enabled)
            .on_change(move |text, host| {
                opts::set(&*host, &format!("profile_name_{i}"), text);
            }),
    )));
    let usable = enabled && !active;
    out.push(Item::Button(Box::new(
        Button::new(
            [left + width - 106.0, y, 50.0, 20.0],
            Text::literal(tr(game, "gui.jade.profile.use", "Use")),
            move |_, host| {
                opts::use_profile(&*host, &i.to_string());
                mark(Dirty::Body);
            },
        )
        .active(usable),
    )));
    out.push(Item::Button(Box::new(
        Button::new(
            [left + width - 54.0, y, 50.0, 20.0],
            Text::literal(tr(game, "selectWorld.edit.save", "Save")),
            move |_, host| {
                // ProfileEntry: Ctrl saves without asking.
                if host.modifiers().bits & 2 != 0 {
                    opts::save_profile(&*host, &i.to_string());
                } else {
                    with_ui(|ui| {
                        ui.confirm = Some(Confirm::SaveProfile(i));
                        ui.dirty = Dirty::All;
                    });
                }
            },
        )
        .active(usable),
    )));
}

/// `editIgnoreList`: the folder with the ignore lists (`config/jade`, else `config`) in the desktop's file manager.
fn open_config_folder(host: &mut dyn ClientHost) {
    let result = {
        let host: &dyn ClientHost = &*host;
        let config = host.config_dir();
        match host.open_path(&config.join("jade")) {
            Err(OpenPathError::NotFound) => host.open_path(config),
            other => other,
        }
    };
    if let Err(error) = result {
        let _ = host.chat_line(Text::literal(format!(
            "Jade: could not open the config folder: {error}"
        )));
    }
}

/// An option's row back to what it started as.
fn reset_row(game: &dyn ClientHost, kind: Kind, key: &'static str) {
    match kind {
        Kind::Keybind(i) => crate::keys::reset_key(&client::KEYS[i][0].replace('.', "_")),
        Kind::Adjust => {
            for key in ["overlay_x", "position"] {
                opts::set(game, key, &default_of(key));
            }
            opts::settings_changed();
        }
        Kind::Theme => {
            opts::set(game, "overlay_theme", &default_of("overlay_theme"));
            opts::set(game, "theme_style", &default_of("theme_style"));
            opts::settings_changed();
        }
        Kind::Toggle | Kind::Cycle | Kind::Slider { .. } | Kind::Style => {
            opts::set(game, key, &default_of(key));
            opts::settings_changed();
        }
        Kind::Title | Kind::Reload | Kind::Reset | Kind::Profile(_) => {}
    }
}

/// Builds a page's rows: OptionsList.add.
struct Builder<'a> {
    game: &'a dyn ClientHost,
    rows: Vec<Row>,
}

impl Builder<'_> {
    fn push(&mut self, kind: Kind, label: String, key: &'static str, depth: u8) -> &mut Row {
        let (desc, extra) = help(self.game, key);
        let words = format!("{label} {key} {extra} {desc}").to_lowercase();
        self.rows.push(Row {
            kind,
            label,
            key,
            desc,
            words,
            depth,
            ignore: false,
            danger: false,
        });
        let last = self.rows.len() - 1;
        &mut self.rows[last]
    }

    fn items(&mut self, items: &[PageItem]) {
        let game = self.game;
        for item in items {
            match *item {
                PageItem::Head(lang) => {
                    self.push(Kind::Title, tr(game, lang, lang), "", 0);
                }
                PageItem::Danger(lang) => {
                    self.push(Kind::Title, tr(game, lang, lang), "", 0).danger = true;
                }
                PageItem::Opt(key, depth) => {
                    let Some(o) = opts::option(key) else { continue };
                    let kind = match key {
                        "overlay_theme" => Kind::Theme,
                        "theme_style" => Kind::Style,
                        _ if o.values.len() == 2
                            && o.values[0].0 == "true"
                            && o.values[1].0 == "false" =>
                        {
                            Kind::Toggle
                        }
                        _ => Kind::Cycle,
                    };
                    self.push(kind, opts::option_label(game, o), o.key, depth)
                        .ignore = matches!(key, "display_entities" | "display_blocks");
                }
                PageItem::Slide(key, depth, min, max, step, percent) => {
                    let Some(o) = opts::option(key) else { continue };
                    self.push(
                        Kind::Slider {
                            min,
                            max,
                            step,
                            percent,
                        },
                        opts::option_label(game, o),
                        o.key,
                        depth,
                    );
                }
                PageItem::Key(name) => {
                    let Some(i) = client::KEYS.iter().position(|k| k[0] == name) else {
                        continue;
                    };
                    let label = tr(game, &format!("key.jade.{name}"), client::KEYS[i][1]);
                    // WailaConfigScreen: the two recipe keys say what they do.
                    let row = self.push(Kind::Keybind(i), label, "", 0);
                    row.desc = tr(game, &format!("gui.jade.{name}.desc"), "");
                }
                PageItem::Adjust => {
                    self.push(
                        Kind::Adjust,
                        tr(game, "config.jade.overlay_pos", "Overlay Position"),
                        "",
                        0,
                    );
                }
                PageItem::Reload => {
                    self.push(
                        Kind::Reload,
                        tr(game, "config.jade.reload_plugins", "Reload Plugins"),
                        "",
                        0,
                    );
                }
                PageItem::Reset => {
                    self.push(
                        Kind::Reset,
                        tr(game, "config.jade.reset_settings", "Reset Settings"),
                        "",
                        0,
                    )
                    .danger = true;
                }
            }
        }
    }
}

fn build(game: &dyn ClientHost, page: Page) -> Vec<Row> {
    let mut b = Builder {
        game,
        rows: Vec::new(),
    };
    match page {
        Page::Home => {}
        Page::Mod => b.items(MOD_PAGE),
        Page::Plugins => {
            b.items(PLUGIN_PAGE);
            if opts::on(game, "accessibility_plugin") {
                b.items(ACCESS_PAGE);
            }
            // PluginsConfigScreen: each other mod's options under its name (IWailaClientRegistration.addConfig).
            let mut plugins = opts::plugin_options();
            plugins.sort_by_key(|(key, _, _)| option_namespace(key).to_owned());
            let mut last = None;
            for (key, label, _) in plugins {
                let ns = option_namespace(key);
                if last != Some(ns) {
                    b.push(Kind::Title, overlay::mod_name(game, ns), "", 0);
                    last = Some(ns);
                }
                b.push(Kind::Toggle, label.to_owned(), key, 0);
            }
        }
        // ProfileConfigScreen.createOptions.
        Page::Profiles => {
            b.push(
                Kind::Title,
                tr(game, "config.jade.profiles", "Profiles"),
                "",
                0,
            );
            b.push(
                Kind::Toggle,
                tr(game, "config.jade.enable_profiles", "Enabled"),
                "enable_profiles",
                0,
            );
            for i in 0..4 {
                b.push(
                    Kind::Profile(i),
                    tr(game, &format!("config.jade.profile.{i}"), &format!("#{i}")),
                    "",
                    0,
                );
            }
            b.push(
                Kind::Title,
                tr(game, "config.jade.key_binds", "Key Binds"),
                "",
                0,
            );
            for name in ["profile.0", "profile.1", "profile.2", "profile.3"] {
                b.items(&[PageItem::Key(name)]);
            }
        }
    }
    b.rows
}

/// A key binding's button (OptionsList's KeyBindsList entry): a click lets the next key pressed be the binding, held
/// modifiers with it; clicking elsewhere lets it go.
struct KeybindButton {
    rect: [f32; 4],
    key: usize,
    binding: bool,
    active: bool,
    tooltip: Option<WidgetTooltip>,
}

impl KeybindButton {
    fn new(rect: [f32; 4], key: usize, active: bool, tooltip: Option<WidgetTooltip>) -> Self {
        Self {
            rect,
            key,
            binding: false,
            active,
            tooltip,
        }
    }

    fn label(&self, host: &dyn ClientHost) -> Text {
        let name = client::key_label(host, client::KEYS[self.key][0]);
        if self.binding {
            colored(format!("> {name} <"), 0xFF_FF55)
        } else {
            Text::literal(name)
        }
    }
}

impl ScreenWidget for KeybindButton {
    fn bounds(&self) -> [f32; 4] {
        self.rect
    }

    fn active(&self) -> bool {
        self.active
    }

    fn render(
        &mut self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        _mouse: [f32; 2],
        hovered: bool,
        focused: bool,
        _partial_tick: f32,
    ) {
        let sprite = match (self.active, hovered || focused) {
            (false, _) => "widget/button_disabled",
            (true, true) => "widget/button_highlighted",
            (true, false) => "widget/button",
        };
        draw.gui_nine_slice(sprite, self.rect, WHITE);
        let [x, y, w, h] = self.rect;
        let color = if self.active { WHITE } else { 0xFFA0_A0A0 };
        let _ = draw.scrolling_text(
            &self.label(host),
            [x + 2.0, y, (w - 4.0).max(0.0), h],
            color,
        );
    }

    fn mouse_clicked(
        &mut self,
        _host: &mut dyn ClientHost,
        mouse: [f32; 2],
        button: i32,
        _modifiers: u32,
        _double_click: bool,
    ) -> bool {
        // OptionsList.mouseClicked: while waiting, the button becomes the key (InputConstants.Type.MOUSE), which this
        // port leaves to the game's own handling.
        if button != 0 || !self.active || !hit(self.rect, mouse) {
            return false;
        }
        self.binding = true;
        true
    }

    fn key_pressed(
        &mut self,
        _host: &mut dyn ClientHost,
        key: &str,
        _repeat: bool,
        modifiers: u32,
    ) -> bool {
        if !self.binding {
            return false;
        }
        self.binding = false;
        // A modifier pressed alone is the key, not held with itself.
        let own = match key {
            "key.keyboard.left.shift" | "key.keyboard.right.shift" => 1,
            "key.keyboard.left.control" | "key.keyboard.right.control" => 2,
            "key.keyboard.left.alt" | "key.keyboard.right.alt" => 4,
            _ => 0,
        };
        let held = modifiers & 7 & !own;
        crate::keys::set_key(&client::KEYS[self.key][0].replace('.', "_"), key, held);
        true
    }

    fn set_focused(&mut self, focused: bool) {
        if !focused {
            self.binding = false;
        }
    }

    fn tooltip(&self) -> Option<WidgetTooltip> {
        self.tooltip.clone()
    }

    fn narration(&self, _mouse: [f32; 2]) -> Option<WidgetNarration> {
        Some(WidgetNarration::Button {
            message: Text::literal(client::KEYS[self.key][1]),
            active: self.active,
        })
    }
}

/// OverlayRenderer under PreviewOptionsScreen: the box over the screen, gone under the pointer, and while adjusting
/// the box to drag over the dimmed screen (PreviewOptionsScreen.mouseClicked: the overlay to drag, the screen's edges
/// to send it to, the centre to leave).
struct Preview {
    adjusting: bool,
    size: [f32; 2],
    /// `OverlayRenderer.animation.expectedRect`, as last drawn.
    rect: [f32; 4],
    /// The pointer's offset from the overlay's centre while it is dragged (PreviewOptionsScreen.dragOffset).
    drag: Option<[f32; 2]>,
}

impl Preview {
    fn new(adjusting: bool, size: [f32; 2]) -> Self {
        Self {
            adjusting,
            size,
            rect: [0.0; 4],
            drag: None,
        }
    }

    /// PreviewOptionsScreen.moveOverlay: as the same settings as the presets, kept when it is let go.
    fn move_overlay(&self, game: &dyn ClientHost, center_x: f32, center_y: f32, snap: bool) {
        let [w, h] = self.size;
        let [_, _, rw, rh] = self.rect;
        let (ax, ay) = (
            calculate_anchor(center_x, w, rw),
            calculate_anchor(center_y, h, rh),
        );
        let px = (center_x + rw * (ax - 0.5)) / w;
        let py = 1.0 - (center_y + rh * (ay - 0.5)) / h;
        let px = try_flip(game, maybe_snap(px, snap)).clamp(0.0, 1.0);
        let py = maybe_snap(py, snap).clamp(0.0, 1.0);
        opts::set_live(
            game,
            "overlay_x",
            format!("custom:{px}:{}", try_flip(game, ax)),
        );
        opts::set_live(game, "position", format!("custom:{py}:{ay}"));
    }

    fn exit_adjusting(&self, game: &dyn ClientHost) {
        opts::commit(game);
        with_ui(|ui| {
            ui.adjusting = false;
            ui.sample = None;
            ui.dirty = Dirty::All;
        });
    }
}

impl ScreenWidget for Preview {
    fn bounds(&self) -> [f32; 4] {
        if self.adjusting {
            [0.0, 0.0, self.size[0], self.size[1]]
        } else {
            // Nothing to click: the box is drawn, not pressed.
            [0.0, 0.0, 1.0, 1.0]
        }
    }

    fn active(&self) -> bool {
        self.adjusting
    }

    fn render(
        &mut self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        mouse: [f32; 2],
        _hovered: bool,
        _focused: bool,
        _partial_tick: f32,
    ) {
        // The box for what is looked at now, as the HUD would draw it; what it sees is asked of the server as there.
        let seen = overlay::look(host);
        overlay::with(|c| {
            c.seen = seen.clone();
            c.active = true;
        });
        let built = seen.and_then(|s| overlay::build(host, &s));
        let (preview, sample) =
            with_ui(|ui| (ui.preview, ui.sample.take())).unwrap_or((false, None));
        let sample = match sample {
            None if self.adjusting && built.is_none() => Some(overlay::sample_box(host)),
            other => other,
        };
        let [w, h] = draw.size();
        if self.adjusting {
            // PreviewOptionsScreen.extractRenderState.
            let mut batch = Gfx::new(&mut *draw, host);
            batch.fill([0.0, 0.0, w, h], 0x8080_8080);
            let text = tr(
                host,
                "config.jade.overlay_pos.exit",
                "Press ESC or click the center to exit",
            );
            let tw = gfx::width(host, &text);
            let (tx, ty) = (((w - tw) / 2.0).floor(), (h / 2.0).floor() - 7.0);
            batch.fill([tx - 4.0, ty - 4.0, tw + 8.0, 17.0], 0x8800_0000);
            batch.text(&text, [tx, ty], WHITE, false);
        }
        let shown = match (&built, &sample) {
            (Some(b), _) => Some(b),
            (None, Some(s)) if self.adjusting => Some(s),
            _ => None,
        };
        if let Some(shown) = shown {
            let rect = overlay::box_rect(host, [w, h], shown, self.adjusting);
            self.rect = rect;
            // Gone under the pointer unless it is what's being changed (`forcePreviewOverlay`).
            if self.adjusting || (preview && !hit(rect, mouse)) {
                overlay::draw_box(&mut *draw, host, shown, self.adjusting, false);
            }
            if self.adjusting {
                let [rx, ry, rw, rh] = rect;
                let mut batch = Gfx::new(&mut *draw, host);
                // The guides at the middle a position snaps to.
                if overlay::custom_axis(&opts::opt(host, "overlay_x"))
                    .is_some_and(|(p, _)| p == 0.5)
                {
                    batch.fill(
                        [(w / 2.0).floor(), (ry - 5.0).floor(), 1.0, rh + 9.0],
                        0xFF00_00FF,
                    );
                }
                if overlay::custom_axis(&opts::opt(host, "position")).is_some_and(|(p, _)| p == 0.5)
                {
                    batch.fill(
                        [(rx - 5.0).floor(), (h / 2.0).floor(), rw + 9.0, 1.0],
                        0xFF00_00FF,
                    );
                }
            }
        }
        with_ui(|ui| ui.sample = sample);
    }

    fn mouse_clicked(
        &mut self,
        host: &mut dyn ClientHost,
        mouse: [f32; 2],
        button: i32,
        _modifiers: u32,
        _double_click: bool,
    ) -> bool {
        if !self.adjusting || button != 0 {
            return false;
        }
        let r = self.rect;
        if hit(r, mouse) {
            self.drag = Some([
                mouse[0] - (r[0] + r[2] / 2.0),
                mouse[1] - (r[1] + r[3] / 2.0),
            ]);
            return true;
        }
        let [w, h] = self.size;
        let x_index = ((mouse[0] / (w / 3.0)) as i32).clamp(0, 2);
        let y_index = ((mouse[1] / (h / 3.0)) as i32).clamp(0, 2);
        if x_index == 1 && y_index == 1 {
            self.exit_adjusting(&*host);
        } else {
            let (fx, fy) = (x_index as f32 / 2.0, y_index as f32 / 2.0);
            let fx = try_flip(&*host, fx);
            opts::set_live(&*host, "overlay_x", format!("custom:{fx}:{fx}"));
            opts::set_live(&*host, "position", format!("custom:{}:{fy}", 1.0 - fy));
            opts::commit(&*host);
        }
        true
    }

    fn mouse_dragged(
        &mut self,
        host: &mut dyn ClientHost,
        mouse: [f32; 2],
        _button: i32,
        _delta: [f32; 2],
        _modifiers: u32,
    ) -> bool {
        let Some(off) = self.drag else { return false };
        let ctrl = host.modifiers().bits & 2 != 0;
        self.move_overlay(&*host, mouse[0] - off[0], mouse[1] - off[1], !ctrl);
        true
    }

    fn mouse_released(
        &mut self,
        host: &mut dyn ClientHost,
        _mouse: [f32; 2],
        _button: i32,
        _modifiers: u32,
    ) -> bool {
        if self.drag.take().is_none() {
            return false;
        }
        opts::commit(&*host);
        true
    }

    fn key_pressed(
        &mut self,
        host: &mut dyn ClientHost,
        key: &str,
        _repeat: bool,
        modifiers: u32,
    ) -> bool {
        if !self.adjusting {
            return false;
        }
        // PreviewOptionsScreen.moveOverlayRelatively.
        let step = if modifiers & 1 != 0 { 20.0 } else { 2.0 };
        let [rx, ry, rw, rh] = self.rect;
        let (cx, cy) = (rx + rw / 2.0, ry + rh / 2.0);
        match key {
            "key.keyboard.up" => self.move_overlay(&*host, cx, cy - step, false),
            "key.keyboard.down" => self.move_overlay(&*host, cx, cy + step, false),
            "key.keyboard.left" => self.move_overlay(&*host, cx - step, cy, false),
            "key.keyboard.right" => self.move_overlay(&*host, cx + step, cy, false),
            "key.keyboard.escape" => self.exit_adjusting(&*host),
            _ => return false,
        }
        true
    }
}

/// `plugin_ae2.power_storage` or `ae2_power_storage`: the mod a plugin's option belongs to.
fn option_namespace(key: &str) -> &str {
    let key = key.strip_prefix("plugin_").unwrap_or(key);
    // `plugin_<modid>.<name>`: the mod id may hold `_`.
    if let Some((ns, _)) = key.split_once('.') {
        return ns;
    }
    key.split('_').next().unwrap_or(key)
}

/// JadeClient.registerBuiltInVariables: a description's `${...}` as the keys they name.
fn fill_variables(game: &dyn ClientHost, text: &str) -> String {
    let mut out = text.to_owned();
    for (variable, name) in [
        ("${SHOW_DETAILS}", "show_details"),
        ("${SHOW_OVERLAY}", "show_overlay"),
    ] {
        if out.contains(variable) {
            out = out.replace(variable, &client::key_label(game, name));
        }
    }
    out
}

/// `calculateAnchor`.
fn calculate_anchor(center: f32, size: f32, rect_size: f32) -> f32 {
    let anchor = center / size;
    if anchor < 0.25 {
        return 0.0;
    }
    if anchor > 0.75 {
        return 1.0;
    }
    let half = rect_size / 2.0;
    let tolerance = (half / 2.0 - 3.0).min(15.0);
    if (center + half - size / 2.0).abs() < tolerance {
        1.0
    } else if (center - half - size / 2.0).abs() < tolerance {
        0.0
    } else {
        0.5
    }
}

/// `maybeSnap`.
fn maybe_snap(value: f32, snap: bool) -> f32 {
    if snap && value > 0.475 && value < 0.525 {
        0.5
    } else {
        value
    }
}

/// `accessibility.tryFlip`.
fn try_flip(game: &dyn ClientHost, value: f32) -> f32 {
    if opts::on(game, "flip_main_hand") && game.gui_options().main_hand_left {
        1.0 - value
    } else {
        value
    }
}

/// An option's first value, Jade's or a plugin's.
fn default_of(key: &str) -> String {
    if let Some(o) = opts::option(key) {
        return o.default.to_owned();
    }
    opts::plugin_options()
        .into_iter()
        .find(|(k, _, _)| *k == key)
        .map_or_else(|| "true".to_owned(), |(_, _, on)| on.to_string())
}

/// One step of an option's cycle (CycleButton, Shift going back): the theme's and style's over the themes there are, a
/// value between the presets (a slider's, a dragged position) on to the next one up.
fn step_option(game: &dyn ClientHost, o: &opts::Opt, back: bool) {
    match o.key {
        "overlay_theme" => return theme::cycle_main(game, back),
        "theme_style" => return theme::cycle_style(game, back),
        _ => {}
    }
    let value = opts::opt(game, o.key);
    let n = o.values.len();
    let to = match o.values.iter().position(|(v, _)| *v == value) {
        Some(at) if back => (at + n - 1) % n,
        Some(at) => (at + 1) % n,
        None => {
            let now = value.parse::<f64>().unwrap_or(f64::MIN);
            o.values
                .iter()
                .position(|(v, _)| v.parse::<f64>().is_ok_and(|x| x > now))
                .unwrap_or(0)
        }
    };
    opts::set_cycled(game, o.key, o.values[to].0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: Kind, label: &str, depth: u8) -> Row {
        Row {
            kind,
            label: label.to_owned(),
            key: "",
            desc: String::new(),
            words: label.to_lowercase(),
            depth,
            ignore: false,
            danger: false,
        }
    }

    fn rows() -> Vec<Row> {
        vec![
            row(Kind::Title, "General", 0),
            row(Kind::Toggle, "Show Blocks", 0),
            row(Kind::Toggle, "Show Fluids", 1),
            row(Kind::Toggle, "Show Entities", 0),
            row(Kind::Title, "Overlay", 0),
            row(Kind::Toggle, "Overlay Theme", 0),
        ]
    }

    #[test]
    fn no_search_keeps_every_row() {
        assert_eq!(filter_rows(&rows(), "  "), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_match_keeps_its_title_and_its_option() {
        // The sub-option brings the option it belongs to, and both their section.
        assert_eq!(filter_rows(&rows(), "fluids"), vec![0, 1, 2]);
        assert_eq!(filter_rows(&rows(), "theme"), vec![4, 5]);
        assert!(filter_rows(&rows(), "nothing here").is_empty());
    }

    #[test]
    fn every_word_must_match() {
        assert_eq!(filter_rows(&rows(), "show entities"), vec![0, 3]);
        assert_eq!(filter_rows(&rows(), "overlay show"), Vec::<usize>::new());
    }

    #[test]
    fn a_page_holds_what_fits_between_the_search_box_and_the_buttons() {
        assert_eq!(rows_per_page(240.0), 7);
        assert_eq!(rows_per_page(100.0), 3);
        assert_eq!(rows_per_page(0.0), 3);
    }

    #[test]
    fn dirty_only_goes_up() {
        assert_eq!(Dirty::Body.max_with(Dirty::All), Dirty::All);
        assert_eq!(Dirty::All.max_with(Dirty::Body), Dirty::All);
        assert_eq!(Dirty::None.max_with(Dirty::None), Dirty::None);
    }

    #[test]
    fn plugin_options_group_under_their_mod() {
        assert_eq!(option_namespace("plugin_ae2.power_storage"), "ae2");
        assert_eq!(option_namespace("ae2_power_storage"), "ae2");
    }

    #[test]
    fn anchors_snap_to_the_edges_and_the_middle() {
        assert_eq!(calculate_anchor(10.0, 400.0, 100.0), 0.0);
        assert_eq!(calculate_anchor(390.0, 400.0, 100.0), 1.0);
        assert_eq!(calculate_anchor(200.0, 400.0, 100.0), 0.5);
        assert_eq!(maybe_snap(0.49, true), 0.5);
        assert_eq!(maybe_snap(0.49, false), 0.49);
    }
}
