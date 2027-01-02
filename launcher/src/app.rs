//! The window, a sheet of dark glass: a bar with the name and the window's caption
//! buttons, the pages as tabs under it (the one shown on a gold label), the page (its banner, then its options, each on a
//! card of its own), and at the foot what build this is, what stands in the way of playing, and Play. Each row
//! holds its control: a switch, a segmented choice, a stepped slider, a select that opens a menu
//! (`DropdownMenu`), or buttons (`Button`). The row's long help shows in a tooltip (`Tooltip`) when the pointer
//! rests on its name; what happened last shows in a toast.
//!
//! For the mouse: a click on a switch's row turns it, on a select opens its menu; a right click sets a row back to
//! its default (as does the undo button that shows on a changed row); the wheel or the scroll bar scrolls the page.
//! Motion: the nav light slides, hovers fade (about 150 ms), switches and segments slide, pages fade and rise in,
//! menus and toasts drop in; frames are asked for only while something moves.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Id, Order, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    ViewportCommand, pos2, vec2,
};

use crate::lang;
use crate::presets::{PRESETS, TILES};
use crate::launcher::{CREDITS, LINKS, Control, FOLDER_KEYS, Item, Launcher, MADE, PAGES, Style, Tone, brief, page, page as page_named};

#[path = "check.rs"]
mod check;
pub use check::package as test_package;
use crate::theme::{
    self, ACCENT, ACCENT_EDGE, ACCENT_INK, ACCENT_SOFT, Anim, BORDER, BORDER_HEAVY, BORDER_HOT, CARD, CUT_BANNER, CUT_CARD,
    CUT_TOAST, FG, FG_SECONDARY, FG_TERTIARY, FIELD, Glyph, HOVER, MENU, SIDEBAR, STATUS_SOFT, SUCCESS,
    SURFACE, T_BASE, T_HEADING, T_LG, T_SM, T_XS, Tint, WARNING, col, ease_out, ink, white,
};

// ---- the layout: a compact window, the settings column with 20 points either side ---------------------------------

/// The settings column, and the space either side of it.
const CONTENT_W: f32 = 880.0;
const PAD_X: f32 = 32.0;
/// The window's size in points (the window is this at zoom 1; smaller screens zoom it down).
pub const W: f32 = 1200.0;
pub const H: f32 = 820.0;
/// The smallest the window may be made: the tabs still fit beside each other.
pub const MIN_W: f32 = 860.0;
pub const MIN_H: f32 = 560.0;
/// The window's resize borders (it has no frame of its own): an edge's grip and a corner's.
const GRIP: f32 = 6.0;
const GRIP_CORNER: f32 = 14.0;
/// The strip at the top (drag it to move the window) and the window's buttons in it.
const TOOLBAR: f32 = 58.0;
const CAPTION_W: f32 = 46.0;
const CAPTION_H: f32 = 34.0;
/// The pages' tabs under it, and the strip at the window's foot (the state and Play).
const TABS: f32 = 38.0;
/// (The window is a glass of rum: the words and buttons at its foot are in its lowest part, which always has rum.)
const FOOT: f32 = 78.0;
const FOOT_WORDS: f32 = 66.0;
/// The settings' own tabs, under the pages'.
const SUBTABS: f32 = 38.0;
/// The column beside the settings (the card's memory, what a setting does), and the page's width from which it is there.
const SIDE_W: f32 = 300.0;
const SIDE_GAP: f32 = 22.0;
const SIDE_FROM: f32 = 960.0;
/// The search's box.
const SEARCH_W: f32 = 320.0;
/// PLAY's preset tiles.
const TILE_H: f32 = 94.0;
/// PLAY's strip that sets up for the card, and it with the tiles under it.
const CARD_H: f32 = 58.0;
const PICKS_H: f32 = CARD_H + 10.0 + TILE_H + GROUP_GAP;
/// A search's head.
const FOUND_H: f32 = 64.0;
/// A settings row and its inner padding.
const ROW_H: f32 = 64.0;
/// The gap between two rows' cards.
const ROW_GAP: f32 = 6.0;
const ROW_PAD: f32 = 16.0;
/// A menu's row and its tallest list.
const MENU_ITEM: f32 = 28.0;
const MENU_MAX_H: f32 = 350.0;
/// A page's banner, and it with the room under it.
const BANNER_H: f32 = 104.0;
const HEADER_H: f32 = BANNER_H + 40.0;
const HERO_H: f32 = 116.0;
const GROUP_TITLE: f32 = 30.0;
const GROUP_GAP: f32 = 28.0;
/// The widest a segmented choice may be before it becomes a select.
const SEG_MAX: f32 = 340.0;
const TOAST_TIME: f64 = 6.0;
const TIP_DELAY: f64 = 0.6;
/// Where somebody says how it ran, and where they ask for help (`LINKS`).
const TELL_AT: usize = 5;
const HELP_AT: usize = 4;
const SETUP_VIDEO: &str = "https://youtu.be/ZrpTBwtLeG4";
/// PLAY's last row: three cards, and the gap between two of them.
const CARDS_H: f32 = 146.0;
const CARDS_GAP: f32 = 10.0;

/// A row of a page: an option or button of the launcher's, or one of the LAUNCHER page's tools.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Line {
    Item(Item),
    ResetAll,
}

/// Where a click can land; what was drawn where is kept each frame (for the pictures' run, which points at these).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// "Set up for your card": for playing, or for streaming, too.
    ForCard(bool),
    /// A page's tab.
    Rail(usize),
    /// A row's control (its switch, select, the selected segment, the slider's knob, its button).
    Row(Line),
    /// The control's next value (a segment, a slider's stop, a folder row's other mode).
    Next(Line),
    /// A row's name: resting there shows its help.
    Info(Line),
    /// A folder row's open button.
    Open(Line),
    /// An entry of the open menu.
    Entry(usize),
    /// The frame rate's number box.
    Type,
    Play(bool),
    ResetPage,
    Minimise,
    Maximise,
    Close,
    /// The toolbar's empty middle (a double click there maximises).
    Toolbar,
    /// The page's scrolling area.
    List,
    Search,
    /// A preset's tile.
    Tile(usize),
    /// Make it fit, or its Undo.
    Fit,
}

/// What a click asks for, done after the frame is drawn.
#[derive(Clone)]
enum Act {
    /// A page of ours that is not one of `LINKS`.
    Web(&'static str),
    Page(usize),
    Choose(Item, usize),
    Step(Item, i32),
    Reset(Item),
    Activate(Item),
    FolderMode(usize, bool),
    OpenFolder(usize),
    ResetPage(usize),
    ResetAll,
    /// The frame rate's box opened for typing, and what was typed into it.
    TypeRate(Item),
    Rate(Item, String),
    OpenList(Item, Rect),
    ClosePopup,
    Minimise,
    /// Maximised and back.
    Maximise,
    Close,
    /// The page for gifts, in the browser.
    /// The page of the newest RUM, in the browser.
    NewerRum,
    /// One of `LINKS`.
    Link(usize),
    /// The console and preset for this card: for playing, or for streaming, too.
    ForCard(bool),
    /// Settings lowered until the card has room, and as they were before.
    MakeItFit,
    UndoFit,
}

/// A place the keyboard can be on a page, top to bottom.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stop {
    ResetPage,
    /// SETUP's start card: the other console (part 0) and Play (part 1).
    Hero,
    /// PLAY's two buttons that set up for the card.
    ForCard,
    /// PLAY's preset tiles, left to right.
    Tiles,
    /// PLAY's three cards: the last session, the saves, what is new.
    Cards,
    Row(Line),
}

/// Where the keyboard is: the tabs (on the page shown), or a page's stop and which of its controls.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Focus {
    Side,
    Page(Stop, usize),
}

/// A card of PLAY's last row: what it is about, its one line, more of it, and its button.
struct Card {
    title: &'static str,
    line: String,
    sub: String,
    verb: &'static str,
    tint: Tint,
    act: Act,
}

/// A row's control.
enum Kind {
    Switch { on: bool },
    Segments { labels: Vec<String>, at: usize },
    Slider { labels: Vec<String>, at: usize },
    Dropdown,
    Action { verb: &'static str },
    Folder { i: usize, word: bool },
    /// Default, Uncapped, and a box for any number.
    Rate { at: usize },
    /// The value alone.
    Info,
}

/// A row as drawn.
struct Shown {
    line: Line,
    label: String,
    value: String,
    warn: bool,
    kind: Kind,
    about: String,
    sub: String,
    sub_tone: Tone,
    can_default: bool,
    /// Changed since the game started from here.
    later: bool,
}

struct Group {
    title: &'static str,
    lines: Vec<Line>,
}

/// The tabs, in runs of one kind; a page's banner says the run's line above its name.
const NAV: [(&str, &[&str]); 4] = [
    ("GAME TIME", &["PLAY"]),
    ("MAKE IT YOURS", &["DISPLAY", "GRAPHICS", "FRAMES", "TEXTURES", "LIGHTING", "HUD", "CONTROLS", "CONTROLLER", "GAME", "PRESETS", "ADVANCED"]),
    ("YOUR GAME", &["SAVES", "ACHIEVEMENTS", "MODS", "MULTIPLAYER"]),
    ("HELP AND SYSTEM", &["SYSTEM", "SHADERS", "UPDATES", "LOGS", "ABOUT"]),
];

/// Whether a page is one of the settings': those share a tab, and have tabs of their own under it (VODKA's launcher's six).
fn of_settings(page: usize) -> bool {
    NAV[1].1.contains(&PAGES[page].name)
}

/// The run of pages that share a tab and have a line of their own under it: the settings', and the system's.
fn shared(page: usize) -> Option<usize> {
    [1, 3].into_iter().find(|&run| NAV[run].1.contains(&PAGES[page].name))
}

/// Whether something still stands between the player and the game: its first start, too.
fn needs_setup(l: &Launcher) -> bool {
    l.next_step().is_some() || l.trouble.is_some() || l.ready().is_err() || !l.paths.exe.is_file()
}

/// Whether every word of `search` is in one of the texts.
fn found(search: &str, texts: &[&str]) -> bool {
    // (In English, too: guides say it so.)
    let all = texts.iter().map(|t| format!("{t}\n{}\n", lang::of(t))).collect::<String>().to_lowercase();
    search.to_lowercase().split_whitespace().all(|word| all.contains(word))
}

/// The pages in the tabs' order (the keys go through them so).
pub(crate) fn nav_order() -> Vec<usize> {
    NAV.iter().flat_map(|(_, run)| run.iter().map(|name| page(name))).collect()
}

/// The page `d` places from `page` in `order`, round.
fn nav_step(order: &[usize], page: usize, d: i32) -> usize {
    let at = order.iter().position(|&p| p == page).unwrap_or(0) as i32;
    order[(at + d).rem_euclid(order.len() as i32) as usize]
}

struct Popup {
    item: Item,
    /// The entry the keyboard is on.
    hl: Option<usize>,
    anchor: Rect,
    opened: f64,
    scroll: f32,
    /// Where it was drawn last.
    rect: Rect,
}

struct Tip {
    id: Id,
    text: String,
    anchor: Rect,
    since: f64,
    delay: f64,
}

// ---- the pictures' run ----------------------------------------------------------------------------------------------

/// A pointer event of the pictures' run, at what a frame drew.
#[derive(Clone, Debug)]
pub enum Input {
    Gone,
    Move(Target),
    Press(Target, bool, bool),
    Wheel(Target, f32),
    /// A frame with nothing (to let a motion settle).
    Idle,
    /// A key pressed and let go (with Shift, with Ctrl).
    Key(egui::Key, bool, bool),
    /// Text typed.
    Text(String),
    /// The window made this size (points).
    Size(f32, f32),
    /// A file let go over the window.
    Drop(PathBuf),
}

/// A file let go in the pictures' run.
#[derive(Debug)]
struct Let(PathBuf);

impl egui::DroppedFile for Let {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

pub struct ShotStep {
    pub page: Option<usize>,
    /// Pointer events to feed in, a frame's worth at a time, before the step settles.
    pub frames: Vec<Vec<Input>>,
    pub name: String,
}

/// The picture with a file held over the window.
const HELD: &str = "play-file-held-over";

enum Phase {
    Start,
    Delay(f64),
    Input,
    Settle(f64),
    Wait(f64),
}

/// The `--shot` run: each step's page, its pointer events, a moment to settle, then its picture.
pub struct Shots {
    pub steps: Vec<ShotStep>,
    pub dir: PathBuf,
    pub stem: String,
    at: usize,
    phase: Phase,
    tx: Sender<Arc<egui::ColorImage>>,
    rx: Receiver<Arc<egui::ColorImage>>,
    pub saved: Vec<PathBuf>,
    pub failed: Option<String>,
    /// On the screen: each picture's window state is printed (maximised, size).
    screen: bool,
}

fn moved(t: Target) -> Vec<Vec<Input>> {
    vec![vec![Input::Move(t)]]
}

fn click(t: Target) -> Vec<Vec<Input>> {
    vec![vec![Input::Move(t)], vec![Input::Press(t, false, true)], vec![Input::Press(t, false, false)], vec![]]
}

fn right_click(t: Target) -> Vec<Vec<Input>> {
    vec![vec![Input::Move(t)], vec![Input::Press(t, true, true)], vec![Input::Press(t, true, false)], vec![]]
}

fn wheel(t: Target, lines: f32) -> Vec<Vec<Input>> {
    vec![vec![Input::Move(t)], vec![Input::Wheel(t, lines)], vec![]]
}

/// Frames with nothing in them, for a scroll to settle before the next event is aimed.
fn idle(n: usize) -> Vec<Vec<Input>> {
    vec![vec![Input::Idle]; n]
}

/// Keys, a frame each (with a few frames after for the motion they start).
fn keys(list: &[egui::Key]) -> Vec<Vec<Input>> {
    let mut v: Vec<Vec<Input>> = list.iter().map(|k| vec![Input::Key(*k, false, false)]).collect();
    v.extend(idle(3));
    v
}

/// `text` typed into a box, and Enter.
fn typed(text: &str) -> Vec<Vec<Input>> {
    then(vec![vec![Input::Text(text.to_owned())]], then(idle(2), keys(&[egui::Key::Enter])))
}

fn ctrl_key(k: egui::Key, shift: bool) -> Vec<Vec<Input>> {
    then(vec![vec![Input::Key(k, shift, true)]], idle(3))
}

/// The window resized, then frames for it to arrive.
fn size(w: f32, h: f32) -> Vec<Vec<Input>> {
    then(vec![vec![Input::Size(w, h)]], idle(20))
}

fn then(mut a: Vec<Vec<Input>>, b: Vec<Vec<Input>>) -> Vec<Vec<Input>> {
    a.extend(b);
    a
}

/// The row of `ini::EXTRAS` named `key`.
fn extra(key: &str) -> Item {
    Item::Extra(crate::ini::EXTRAS.iter().position(|e| e.key == key).expect("an EXTRAS key"))
}

/// The row of the game's setting `key` (`game::ROWS`).
fn setting(key: &str) -> Item {
    Item::GameSet(crate::game::ROWS.iter().position(|r| r.key == key).expect("a setting's row") as u16)
}

impl Shots {
    /// Each page, a menu open, the pointer on Play and on a row's name, the page scrolled, a folder row, a click
    /// refused (its toast), Reset all asking; with `clicks`, a run of clicks that change the files (for a copy of the
    /// folder only).
    pub fn new(path: &std::path::Path, clicks: bool, screen: bool) -> Self {
        let dir = path.parent().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let stem = path.file_stem().map_or_else(|| "launcher".to_owned(), |s| s.to_string_lossy().into_owned());
        let pg = page;
        let row = |it: Item| Target::Row(Line::Item(it));
        let mut steps: Vec<ShotStep> = Vec::new();
        let mut add = |page: Option<usize>, frames: Vec<Vec<Input>>, name: &str| {
            let n = steps.len() + 1;
            steps.push(ShotStep { page, frames, name: format!("{n:02}-{name}") });
        };
        if screen {
            // On the screen (`--onscreen`): a moment to look at the window (its square corners), then a double click
            // on the toolbar (maximised), then the maximise button (back).
            add(Some(pg("GRAPHICS")), idle(150), "screen-window");
            add(None, then(then(click(Target::Toolbar), click(Target::Toolbar)), idle(30)), "screen-maximised");
            add(None, then(click(Target::Maximise), idle(30)), "screen-restored");
        } else if !clicks {
            for i in nav_order() {
                add(Some(i), vec![], &PAGES[i].name.to_lowercase().replace(' ', "-"));
            }
            add(Some(pg("MODS")), keys(&[egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowDown]), "mods-keyboard-focus");
            add(Some(pg("LOGS")), vec![], HELD);
            add(Some(pg("PLAY")), moved(Target::Play(false)), "setup-hover");
            add(Some(pg("PLAY")), moved(Target::ForCard(true)), "for-card-hover");
            add(Some(pg("GRAPHICS")), moved(Target::Info(Line::Item(setting("ray_reconstruction")))), "graphics-about");
            add(Some(pg("GAME")), moved(row(Item::Runtime)), "game-runtime-hover");
            for name in ["DISPLAY", "GRAPHICS", "TEXTURES", "GAME", "PRESETS", "SYSTEM", "MODS"] {
                add(Some(pg(name)), wheel(Target::List, -40.0), &format!("{}-scrolled", name.to_lowercase().replace(' ', "-")));
            }
            add(Some(pg("FRAMES")), then(wheel(Target::List, 40.0), click(Target::Type)), "display-frame-rate-typing");
            // The keyboard: onto the page, down to its second row (its ring).
            use egui::Key as K;
            add(Some(pg("GRAPHICS")), keys(&[K::ArrowDown, K::ArrowDown, K::ArrowDown]), "graphics-keyboard-focus");
            add(Some(pg("PLAY")), keys(&[K::Escape, K::ArrowDown, K::ArrowDown, K::ArrowDown]), "setup-keyboard-hero");
            // The window at its smallest, asked smaller than that (it stays at its smallest), and wide.
            add(Some(pg("PLAY")), size(MIN_W, MIN_H), "min-play");
            add(Some(pg("GRAPHICS")), vec![], "min-graphics");
            add(Some(pg("SYSTEM")), vec![], "min-system");
            add(Some(pg("GRAPHICS")), size(600.0, 400.0), "below-min-graphics");
            add(Some(pg("PLAY")), size(1600.0, 900.0), "wide-play");
            add(Some(pg("GRAPHICS")), vec![], "wide-graphics");
            add(Some(pg("SYSTEM")), vec![], "wide-system");
            add(None, then(size(W, H), ctrl_key(K::F, false)), "search-empty");
            add(None, vec![vec![Input::Text("shadow".to_owned())]], "search-shadow");
            add(None, keys(&[K::Enter]), "search-first-found");
            add(Some(pg("PLAY")), moved(Target::Tile(TILES[4])), "tile-hover");
        } else {
            let line = |it: Item| Line::Item(it);
            let mod_file = dir.join("Dropped.asi");
            let _ = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&mod_file, "a mod"));
            add(Some(pg("SAVES")), then(vec![vec![Input::Drop(mod_file)]], idle(3)), "drop-a-mod");
            add(None, then(then(wheel(Target::List, -40.0), idle(30)), click(row(Item::Mod(0)))), "click-mod-off");
            add(Some(pg("PRESETS")), click(row(Item::ProfileNew)), "click-new-preset");
            add(None, vec![vec![Input::Text("Typed by key".to_owned())]], "type-its-name");
            add(None, then(keys(&[egui::Key::Enter]), idle(2)), "enter-its-name");
            add(Some(pg("GRAPHICS")), vec![], "click-before");
            add(None, click(row(setting("ray_reconstruction"))), "click-ray-reconstruction-switch");
            add(None, right_click(row(setting("ray_reconstruction"))), "right-click-ray-reconstruction-default");
            add(Some(pg("FRAMES")), click(row(extra("no_tearing"))), "click-no-tearing-switch");
            add(Some(pg("FRAMES")), then(click(Target::Type), typed("73")), "type-frame-rate-73");
            add(None, click(Target::Next(line(setting("frame_rate")))), "click-frame-rate-default");
            add(None, click(Target::Next(line(setting("frame_rate")))), "click-frame-rate-uncapped");
            add(Some(pg("PLAY")), then(wheel(Target::List, 40.0), click(Target::Tile(TILES[3]))), "click-tile-quality");
            add(None, click(Target::Play(true)), "click-ps5-pro");
            add(None, click(Target::Fit), "click-make-it-fit");
            add(None, click(Target::Fit), "click-undo-fit");
            add(None, click(Target::Tile(0)), "click-tile-balanced");
            add(None, click(Target::ForCard(true)), "click-playing-and-streaming");
            add(None, click(Target::ForCard(false)), "click-only-playing");
            add(None, click(Target::Rail(pg("SAVES"))), "click-rail-saves");
            add(Some(pg("GAME")), then(then(wheel(Target::List, -5.0), idle(30)), click(row(Item::SkipIntro))), "click-skip-intro-switch");
            // The keyboard: the pages by Ctrl+Tab and from the tabs, the zoom.
            use egui::Key as K;
            add(None, ctrl_key(K::Tab, false), "key-ctrl-tab");
            add(None, keys(&[K::Escape, K::ArrowRight]), "key-esc-tabs-right");
            add(None, ctrl_key(K::PageUp, false), "key-ctrl-pgup");
            add(None, ctrl_key(K::Plus, false), "key-zoom-in");
            add(None, ctrl_key(K::Num0, false), "key-zoom-reset");
            add(None, then(click(Target::Rail(pg("SAVES"))), keys(&[K::ArrowDown, K::ArrowDown])), "key-saves-second-row");
        }
        let (tx, rx) = channel();
        Self { steps, dir, stem, at: 0, phase: Phase::Start, tx, rx, saved: Vec::new(), failed: None, screen }
    }
}

// ---- the app --------------------------------------------------------------------------------------------------------

pub struct App {
    pub l: Launcher,
    /// The prompt shown (bandaid-enhance): what it asks, and the text typed so far.
    prompt: Option<(crate::launcher::Ask, String)>,
    page: usize,
    page_changed: f64,
    /// How much the rum moves: 0 at rest, to 1.
    slosh: f32,
    /// The glass: how full it was, how full it is to be, since when; how full it is, and how far its waves have run.
    glass: (f32, f32, f64),
    glass_now: f32,
    glass_run: f32,
    opened: Option<f64>,
    anim: Anim,
    popup: Option<Popup>,
    /// A button that asks for a second click, and until when.
    confirm: Option<(&'static str, f64)>,
    focused: bool,
    /// Each page's scroll (wanted), in points.
    scroll: [f32; PAGES.len()],
    /// The frame rate typed in: its row, the text so far, focus given; Enter (true) or Escape (false) seen.
    typing: Option<(Item, String, bool)>,
    typing_done: Option<bool>,
    /// What is searched for; whether its box takes the keys; whether it only just does.
    search: String,
    searching: bool,
    search_new: bool,
    /// The page Settings goes back to.
    settings_page: usize,
    /// Something is missing before the game can start: SETUP has a tab.
    setup: bool,
    /// The setting under the pointer (its name and its help), for the column beside them.
    told: Option<(String, String)>,
    /// What Make it fit has changed.
    fit_were: Vec<(String, String)>,
    /// A value changed: when, and the way it went (its slide in).
    value_anim: HashMap<Line, (f64, f32)>,
    /// options.ini as it stood when the game was started from here (while it runs).
    snapshot: Option<HashMap<&'static str, String>>,
    tip: Option<Tip>,
    tip_want: Option<(Id, String, Rect, f64)>,
    /// The page's scroll moved this frame (a menu or tooltip over it closes).
    scrolled: bool,
    main_rect: Rect,
    icons: bool,
    hits: Vec<(Target, Rect)>,
    pub shots: Option<Shots>,
    inject: VecDeque<Vec<Input>>,
    pub exit_code: Arc<AtomicI32>,
    /// The keyboard: where it is, whether its ring shows (and the ring's strength), the keys of this frame, a
    /// page to scroll to it; each stop's controls as last drawn (and whether Enter opens a list there).
    kb: Option<Focus>,
    kb_show: bool,
    kb_a: f32,
    keys: Vec<(egui::Key, bool, bool)>,
    kb_reveal: bool,
    parts: HashMap<Stop, (Vec<Rect>, bool)>,
    /// The zoom: the screen's (fitting the window), the player's (Ctrl+Plus, Ctrl+Minus, Ctrl+0), and a size to
    /// give the window once a new zoom is in.
    zoom_base: f32,
    zoom_user: f32,
    resize_to: Option<(Option<egui::Vec2>, f32)>,
    /// `--feature-test`: the checks' folder.
    pub check: Option<PathBuf>,
    /// The start is still running, since then (0: its first frame is to come). A click or a key ends it.
    intro: Option<f64>,
}

/// The bottle, `h` high with its left at `at`, and the name after it.
fn logo(p: &Painter, at: egui::Pos2, h: f32, rum: theme::Rum) {
    theme::app_mark(p, Rect::from_min_size(pos2(at.x, at.y - h * 0.5), vec2(h, h)));
    theme::wordmark(p, at.x + h * 1.125, at.y, h * 0.71, rum);
}

/// The start: rum runs into the letters and comes to rest, then the logo goes to its place and the page comes up. Seconds from the first frame.
const POURS: f64 = 0.20;
const GOES: f64 = 1.60;
const THERE: f64 = 2.15;

/// A page's name as it is written: `PAGES` has them in capitals.
fn said(name: &str) -> String {
    let small = name.to_lowercase();
    crate::launcher::capital(&small).replace(" pc", " PC").replace("Hud", "HUD")
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, mut l: Launcher, zoom: f32, shots: Option<Shots>, report: bool) -> Self {
        let faces = theme::load_fonts(&cc.egui_ctx);
        theme::style(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(zoom);
        // The keys are the launcher's own (see `keys`): egui's Ctrl+Plus zoom is not used.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        // Glass, but for the pictures of a window off the screen: nothing lies behind that.
        let clear = shots.as_ref().is_none_or(|s| s.screen) && cc.gl.is_some();
        let glass = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match cc.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(w)) => clear && crate::sys::glass_window(w.hwnd.get()),
                _ => false,
            }
        };
        theme::set_glass(glass);
        if report {
            println!("window: {} (Windows build {})", if glass { "glass" } else { "opaque" }, crate::sys::windows_build());
        }
        let ctx = cc.egui_ctx.clone();
        l.waker = Some(Arc::new(move || ctx.request_repaint()));
        // What the game needs before anybody can play is done now, as far as it can be.
        if !l.no_spawn {
            l.find_game();
            l.go_on();
        }
        let setup = needs_setup(&l);
        let page = page_named("PLAY");
        Self {
            l,
            page,
            page_changed: -10.0,
            slosh: 0.0,
            glass: (0.0, 0.0, -10.0),
            glass_now: 0.0,
            glass_run: 0.0,
            opened: None,
            anim: Anim::default(),
            popup: None,
            confirm: None,
            prompt: None,
            focused: true,
            scroll: [0.0; PAGES.len()],
            typing: None,
            typing_done: None,
            search: String::new(),
            searching: false,
            search_new: false,
            settings_page: page_named("GRAPHICS"),
            setup,
            told: None,
            fit_were: Vec::new(),
            value_anim: HashMap::new(),
            snapshot: None,
            tip: None,
            tip_want: None,
            scrolled: false,
            main_rect: Rect::NOTHING,
            icons: faces.icons,
            hits: Vec::new(),
            shots,
            inject: VecDeque::new(),
            exit_code: Arc::new(AtomicI32::new(0)),
            kb: None,
            kb_show: false,
            kb_a: 0.0,
            keys: Vec::new(),
            kb_reveal: false,
            parts: HashMap::new(),
            zoom_base: zoom,
            zoom_user: 1.0,
            resize_to: None,
            check: None,
            intro: (!report && crate::sys::animates()).then_some(0.0),
        }
    }

    /// The pages with a tab now, in their order.
    fn nav(&self) -> Vec<usize> {
        nav_order()
    }

    fn set_page(&mut self, page: usize, now: f64) {
        self.search.clear();
        self.searching = false;
        if of_settings(page) {
            self.settings_page = page;
        }
        if page != self.page {
            self.told = None;
            // (a number half typed on the page left would go on taking the keys)
            self.typing = None;
            self.page = page;
            self.page_changed = now;
            self.popup = None;
            self.confirm = None;
            self.tip = None;
        }
    }

    /// A rectangle that takes the pointer, if any of it shows inside `clip`; it is kept for the pictures' run.
    fn hit(&mut self, ui: &Ui, target: Option<Target>, r: Rect, clip: Rect, id: Id, sense: Sense) -> Option<Response> {
        let r = r.intersect(clip);
        if r.width() < 1.0 || r.height() < 1.0 {
            return None;
        }
        if let Some(t) = target {
            self.hits.push((t, r));
        }
        Some(ui.interact(r, id, sense))
    }

    /// Asks for `text` to show as a tooltip by `anchor` after the pointer has rested `delay` seconds.
    fn want_tip(&mut self, id: Id, text: String, anchor: Rect, delay: f64) {
        if !text.is_empty() {
            self.tip_want = Some((id, text, anchor, delay));
        }
    }

    // ---- the frame --------------------------------------------------------------------------------------------

    fn frame(&mut self, ui: &mut Ui) {
        lang::set(self.l.game_value("language"));
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.focused && !self.l.read_only {
            // options.ini may have been changed by hand meanwhile.
            self.l.reload();
        }
        self.focused = focused;
        self.setup = needs_setup(&self.l);
        // A prompt the launcher asked for.
        if let Some(a) = self.l.ask.take() {
            let start = match a {
                crate::launcher::Ask::ProfileRename => self.l.profile.clone().unwrap_or_default(),
                crate::launcher::Ask::Switch => "LARP_".to_owned(),
                crate::launcher::Ask::OwnedDlc => self.l.owned_dlc().to_owned(),
                crate::launcher::Ask::ProfileNew => String::new(),
            };
            self.prompt = Some((a, start));
        }
        // What is done for the game says how far it is.
        if self.l.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if let Some((_, until)) = self.confirm {
            if now > until {
                self.confirm = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(until - now + 0.02));
            }
        }
        // While the game runs, what it was started with (for the Next start tags).
        if self.l.game_running && self.snapshot.is_none() {
            self.snapshot = Some(crate::ini::EXTRAS.iter().map(|e| (e.key, self.l.ini.get(e.key))).collect());
        } else if !self.l.game_running {
            self.snapshot = None;
        }
        self.hits.clear();
        self.tip_want = None;
        self.scrolled = false;
        self.parts.clear();
        self.pending_resize(&ctx);

        let full = ui.max_rect();
        // The window fades in.
        let opened = *self.opened.get_or_insert(now);
        let e = ease_out(((now - opened) / 0.25) as f32);
        if e < 1.0 {
            ctx.request_repaint();
        }
        let mut p = ui.painter().clone();
        // The first frame may be long: the start counts from the second.
        let gone = self.intro.map(|since| {
            if since == 0.0 {
                self.intro = Some(now);
            }
            now - self.intro.unwrap_or(now)
        });
        let ends = ctx.input(|i| i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. })));
        let coming = gone.map_or(1.0, |t| ease_out(((t - GOES) / (THERE - GOES)) as f32));
        p.multiply_opacity(e * coming);

        let mut acts = Vec::new();
        self.keys(&ctx, now, &mut acts);
        self.kb_a = self.anim.unit(&ctx, Id::unique("kb-ring"), self.kb_show && self.kb.is_some(), 22.0);
        self.main_surface(ui, &p, full, now, &mut acts);
        self.top_bar(ui, &p, full, &mut acts);
        self.tabs(ui, &p, full, &mut acts);
        self.foot(ui, &p, full, now, &mut acts);
        self.grips(ui, full);
        self.popup_ui(&ctx, &mut acts, now);
        self.prompt_ui(&ctx);
        self.tooltip(&ctx, now);
        self.toast(&ctx, now);
        if let Some(t) = gone {
            self.intro_ui(ui, full, t, e);
            ctx.request_repaint();
            if ends || t >= THERE {
                self.intro = None;
            }
            // (Whoever ends it does nothing else by that.)
            acts.clear();
        }
        self.apply(acts, &ctx, now);
    }

    /// The start's logo, `t` seconds in: large in the middle, filling up, then on its way to the bar.
    fn intro_ui(&self, ui: &Ui, full: Rect, t: f64, opacity: f32) {
        let mut p = ui.painter().clone();
        p.multiply_opacity(opacity);
        // The glass the bars and the page lie on, until they are there.
        let coming = ease_out(((t - GOES) / (THERE - GOES)) as f32);
        let night = 1.0 - coming;
        p.rect_filled(full, CornerRadius::ZERO, col(SIDEBAR, theme::glass(0.95) * night));
        let poured = ease_out(((t - POURS) / 1.05) as f32);
        let calm = (-(t - POURS).max(0.0) * 2.6).exp() as f32;
        let rest = theme::Rum::STILL;
        let rum = theme::Rum { level: 1.12 + (rest.level - 1.12) * poured, waves: rest.waves + 0.075 * calm * poured, run: -9.0 * (1.0 - ease_out((t / THERE) as f32)) };
        let large = (full.width() * 0.17).min(190.0);
        let wide = large * 1.125 + theme::word_width(large * 0.71);
        let from = pos2(full.center().x - wide * 0.5, full.center().y);
        let to = pos2(full.left() + 16.0, full.top() + TOOLBAR * 0.5 + 1.0);
        // Light through the rum: it comes as the glass fills. Bubbles rise in it.
        let c = full.center();
        theme::glow_ellipse(&p, c + vec2(0.0, large * 0.45), vec2(full.width() * 0.52, full.height() * 0.62), col(theme::VIOLET, 0.75 * poured * night));
        for k in 0..18 {
            let k = k as f32;
            let (x, begins) = ((k * 0.618).fract(), (k * 0.377).fract());
            let up = (t as f32 * (0.28 + 0.22 * (k * 0.271).fract()) + begins).fract();
            let at = pos2(c.x + (x - 0.5) * full.width() * 0.8 + 6.0 * (up * 9.0 + k).sin(), full.bottom() - up * full.height() * 0.9);
            p.circle_stroke(at, 1.5 + 2.5 * (k * 0.713).fract(), Stroke::new(1.0, col(ACCENT, 0.5 * poured * night * (up * std::f32::consts::PI).sin())));
        }
        theme::text(&p, c.x, full.bottom() - 34.0, Align::Center, "Click to skip", T_SM, false, ink(FG_SECONDARY).gamma_multiply(night));
        logo(&p, from + (to - from) * coming, large + (48.0 - large) * coming, rum);
    }

    /// The prompt (bandaid-enhance): a name or a switch typed; Enter or OK takes it, Esc or Cancel leaves it.
    fn prompt_ui(&mut self, ctx: &egui::Context) {
        let Some((ask, mut text)) = self.prompt.take() else { return };
        let (title, line) = match ask {
            crate::launcher::Ask::ProfileNew => ("New preset", "The new preset's name:"),
            crate::launcher::Ask::ProfileRename => ("Rename the preset", "Its new name:"),
            crate::launcher::Ask::OwnedDlc => (
                "Add-ons you own",
                "Their Store IDs, with commas between them.\nNothing: no add-ons.",
            ),
            crate::launcher::Ask::Switch => ("Another switch", "LARP_NAME=value (an empty value takes it away):"),
        };
        let mut done: Option<bool> = None;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(line);
                let edit = ui.add(egui::TextEdit::singleline(&mut text).desired_width(360.0));
                edit.request_focus();
                let valid = ask != crate::launcher::Ask::OwnedDlc || Launcher::valid_dlc_list(&text);
                if !valid {
                    ui.colored_label(ui.visuals().error_fg_color, "An ID has letters and digits; commas stand between them.");
                }
                if valid && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    done = Some(true);
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = Some(false);
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(valid, egui::Button::new("OK")).clicked() {
                        done = Some(true);
                    }
                    if ui.button("Cancel").clicked() {
                        done = Some(false);
                    }
                });
            });
        match done {
            Some(true) => self.l.prompt_done(ask, &text),
            Some(false) => {}
            None => self.prompt = Some((ask, text)),
        }
    }

    fn apply(&mut self, acts: Vec<Act>, ctx: &egui::Context, now: f64) {
        for a in acts {
            // The mouse moves the keyboard's place to what it used (its ring stays hidden till a key).
            if !self.kb_show {
                self.mouse_focus(&a);
            }
            // A value changed slides in from the side it came from.
            let before = |l: &Launcher, item: Item| l.at(item);
            // (What is chosen since is not undone with it.)
            if matches!(a, Act::Choose(..) | Act::Step(..) | Act::Reset(_) | Act::ResetPage(_) | Act::ResetAll | Act::Activate(Item::Preset(_) | Item::Profile(_))) {
                self.fit_were.clear();
            }
            match a {
                Act::Page(p) => self.set_page(p, now),
                Act::NewerRum | Act::Link(_) | Act::Web(_) => {
                    let url = match a {
                        Act::Link(n) => LINKS[n].1,
                        Act::Web(url) => url,
                        _ => crate::extras::RUM,
                    };
                    if !self.l.open(std::path::Path::new(url)) {
                        self.l.set_note(format!("The browser did not open. The page is {url}"), Tone::Fixed);
                    } else if matches!(a, Act::Link(TELL_AT)) {
                        self.l.asked();
                    }
                }
                Act::ForCard(stream) => {
                    self.fit_were.clear();
                    if let Some(done) = crate::fit::for_card(&mut self.l, stream) {
                        self.l.set_note(done, Tone::Now);
                    }
                }
                Act::MakeItFit => {
                    let were = crate::fit::make_it_fit(&mut self.l);
                    let n = were.len();
                    if n > 0 {
                        self.fit_were = were;
                        self.l.set_note(format!("{n} settings lowered so that it fits. Undo puts them back."), Tone::Now);
                    }
                }
                Act::UndoFit => crate::fit::undo(&mut self.l, &std::mem::take(&mut self.fit_were)),
                Act::Choose(item, at) => {
                    let was = before(&self.l, item);
                    self.l.choose(item, at);
                    self.popup = None;
                    if let Some(w) = was.filter(|w| *w != at) {
                        self.value_anim.insert(Line::Item(item), (now, if at > w { 1.0 } else { -1.0 }));
                    }
                }
                Act::Step(item, d) => {
                    self.l.step(item, d);
                    self.value_anim.insert(Line::Item(item), (now, d.signum() as f32));
                }
                Act::Reset(item) => {
                    let was = before(&self.l, item);
                    self.l.reset(item);
                    let after = before(&self.l, item);
                    if let (Some(w), Some(a)) = (was, after) {
                        if w != a {
                            self.value_anim.insert(Line::Item(item), (now, if a > w { 1.0 } else { -1.0 }));
                        }
                    }
                }
                Act::Activate(item) => self.l.activate(item),
                Act::FolderMode(i, f) => self.l.folder_mode(i, f),
                Act::OpenFolder(i) => self.l.open_folder(i),
                Act::ResetPage(p) => {
                    if self.ask("page", now) {
                        let n = self.l.reset_page(p);
                        if !self.l.read_only {
                            self.l.set_note(format!("{}: {n} options back to their defaults.", title_case(PAGES[p].name)), Tone::Now);
                        }
                    }
                }
                Act::ResetAll => {
                    if self.ask("all", now) {
                        self.l.reset_all();
                    }
                }
                Act::TypeRate(item) => {
                    let now = Some(self.l.now(item)).filter(|now| now.parse::<u32>().is_ok_and(|n| n < crate::game::FPS_MAX));
                    self.typing = Some((item, now.unwrap_or_default(), false));
                    self.typing_done = None;
                }
                Act::Rate(item, text) => {
                    self.l.type_rate(&text);
                    self.value_anim.insert(Line::Item(item), (now, 1.0));
                }
                Act::OpenList(item, anchor) => {
                    if self.popup.as_ref().is_some_and(|p| p.item == item) {
                        self.popup = None;
                    } else {
                        let (n, at) = match self.l.row(item).control {
                            Control::Choice { values, at, .. } => (values.len(), at),
                            _ => (0, 0),
                        };
                        let list_h = n as f32 * MENU_ITEM;
                        let vis_h = list_h.min(MENU_MAX_H - 34.0);
                        let scroll = (at as f32 * MENU_ITEM - (vis_h - MENU_ITEM) * 0.5).clamp(0.0, (list_h - vis_h).max(0.0));
                        self.anim.set(Id::unique("popup-scroll"), scroll);
                        let hl = self.kb_show.then_some(at);
                        self.popup = Some(Popup { item, hl, anchor, opened: now, scroll, rect: Rect::NOTHING });
                        self.tip = None;
                    }
                }
                Act::ClosePopup => self.popup = None,
                Act::Minimise => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                Act::Maximise => {
                    let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maxed));
                }
                Act::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    // ---- the keyboard: the launcher's keys, on this layout ------------------------------------
    //
    // Up and Down move from row to row (Down from the tabs into the page, Up from its first row back to them), Left and
    // Right change a row's value, move between a row's buttons or, on the tabs, from page to page, Enter or Space turns a switch, steps a choice, opens a select's list or presses a
    // button; Tab and Shift+Tab go through every control; Esc closes a list, else goes back to the tabs;
    // Backspace or Delete sets a row back to its default (the mouse's right click); Ctrl+Tab and Ctrl+PageDown go to
    // the next page, Ctrl+Shift+Tab and Ctrl+PageUp to the one before; Ctrl+Plus, Ctrl+Minus and Ctrl+0 zoom.

    /// A page's keyboard stops, top to bottom.
    fn stops(&self, page: usize) -> Vec<Stop> {
        let mut v = Vec::new();
        if self.has_reset(page) {
            v.push(Stop::ResetPage);
        }
        if self.search.is_empty() && PAGES[page].name == "PLAY" {
            v.push(Stop::Hero);
            if self.can_pick() {
                v.extend([Stop::ForCard, Stop::Tiles]);
            }
        }
        for g in self.groups(page) {
            v.extend(g.lines.into_iter().map(Stop::Row));
        }
        if self.search.is_empty() && PAGES[page].name == "PLAY" {
            v.push(Stop::Cards);
        }
        v
    }

    /// Whether PLAY shows the presets: from the first start on (a start that failed leaves them: a lower one may help).
    fn can_pick(&self) -> bool {
        self.l.next_step().is_none() && self.l.paths.exe.is_file()
    }

    fn has_reset(&self, page: usize) -> bool {
        self.search.is_empty() && PAGES[page].name != "PLAY" && !MADE.contains(&PAGES[page].name) && PAGES[page].items().any(|it| matches!(self.l.row(it).control, Control::Choice { .. }))
    }

    /// How many controls a stop has, left to right.
    fn part_count(stop: Stop) -> usize {
        match stop {
            Stop::Hero | Stop::ForCard => 2,
            Stop::Cards => 3,
            Stop::Tiles => TILES.len(),
            Stop::Row(Line::Item(Item::Folder(_))) => 3,
            Stop::Row(Line::Item(Item::Mod(_))) => 2,
            _ => 1,
        }
    }

    /// The control the keyboard lands on in a stop: Play on the start card, a mod's switch (not its Remove), else the first.
    fn first_part(stop: Stop) -> usize {
        if matches!(stop, Stop::Hero | Stop::Row(Line::Item(Item::Mod(_)))) { 1 } else { 0 }
    }

    fn enter_page(&mut self, last: bool) {
        let stops = self.stops(self.page);
        let s = if last { stops.last() } else { stops.first() };
        self.kb = Some(match s {
            Some(&s) => Focus::Page(s, if last { Self::part_count(s) - 1 } else { Self::first_part(s) }),
            None => Focus::Side,
        });
        self.kb_reveal = true;
    }

    fn go(&mut self, stop: Stop, part: usize) {
        self.kb = Some(Focus::Page(stop, part));
        self.kb_reveal = true;
    }

    fn keys(&mut self, ctx: &egui::Context, now: f64, acts: &mut Vec<Act>) {
        use egui::Key as K;
        // (a prompt's text field takes the keyboard)
        if self.prompt.is_some() {
            self.keys.clear();
            return;
        }
        for (k, shift, ctrl) in std::mem::take(&mut self.keys) {
            if ctrl {
                match k {
                    K::Tab | K::PageDown | K::PageUp => {
                        let d = if k == K::PageUp || (k == K::Tab && shift) { -1 } else { 1 };
                        self.set_page(nav_step(&self.nav(), self.page, d), now);
                        self.enter_page(false);
                        self.kb_show = true;
                    }
                    K::Plus | K::Equals => self.zoom(ctx, self.zoom_user + 0.1),
                    K::Minus => self.zoom(ctx, self.zoom_user - 0.1),
                    K::Num0 => self.zoom(ctx, 1.0),
                    K::F => {
                        self.searching = true;
                        self.search_new = true;
                    }
                    _ => {}
                }
                continue;
            }
            self.kb_show = true;
            // An open list takes the keys.
            if let Some(pop) = &self.popup {
                let item = pop.item;
                let (n, at) = match self.l.row(item).control {
                    Control::Choice { values, at, .. } => (values.len(), at),
                    _ => (0, 0),
                };
                let mut hl = pop.hl.unwrap_or(at);
                match k {
                    K::ArrowUp => hl = hl.saturating_sub(1),
                    K::ArrowDown => hl = (hl + 1).min(n.saturating_sub(1)),
                    K::Home | K::PageUp => hl = 0,
                    K::End | K::PageDown => hl = n.saturating_sub(1),
                    K::Enter | K::Space => acts.push(Act::Choose(item, hl)),
                    K::Escape | K::Tab => acts.push(Act::ClosePopup),
                    _ => {}
                }
                if let Some(pop) = &mut self.popup {
                    pop.hl = Some(hl);
                    let vis_h = (n as f32 * MENU_ITEM).min(MENU_MAX_H - 26.0 - 8.0);
                    let top = hl as f32 * MENU_ITEM;
                    if top < pop.scroll {
                        pop.scroll = top;
                    } else if top + MENU_ITEM > pop.scroll + vis_h {
                        pop.scroll = top + MENU_ITEM - vis_h;
                    }
                }
                continue;
            }
            let stops = self.stops(self.page);
            let focus = match self.kb {
                Some(Focus::Page(s, p)) if stops.contains(&s) => Focus::Page(s, p),
                Some(Focus::Side) => Focus::Side,
                // The first key (or one after the page changed under it) puts the keyboard on the page's tab.
                _ => {
                    self.kb = Some(Focus::Side);
                    continue;
                }
            };
            match focus {
                Focus::Side => match k {
                    K::ArrowLeft if self.nav().first() != Some(&self.page) => self.set_page(nav_step(&self.nav(), self.page, -1), now),
                    K::ArrowRight if self.nav().last() != Some(&self.page) => self.set_page(nav_step(&self.nav(), self.page, 1), now),
                    K::ArrowDown | K::Enter | K::Space => self.enter_page(false),
                    K::Tab => self.enter_page(shift),
                    _ => {}
                },
                Focus::Page(stop, part) => {
                    let si = stops.iter().position(|s| *s == stop).unwrap_or(0);
                    let n = Self::part_count(stop);
                    match k {
                        K::ArrowUp => {
                            if si > 0 {
                                self.go(stops[si - 1], Self::first_part(stops[si - 1]));
                            } else {
                                self.kb = Some(Focus::Side);
                            }
                        }
                        K::ArrowDown => {
                            if si + 1 < stops.len() {
                                self.go(stops[si + 1], Self::first_part(stops[si + 1]));
                            }
                        }
                        K::Tab if !shift => {
                            if part + 1 < n {
                                self.go(stop, part + 1);
                            } else if si + 1 < stops.len() {
                                self.go(stops[si + 1], 0);
                            } else {
                                self.kb = Some(Focus::Side);
                            }
                        }
                        K::Tab => {
                            if part > 0 {
                                self.go(stop, part - 1);
                            } else if si > 0 {
                                self.go(stops[si - 1], Self::part_count(stops[si - 1]) - 1);
                            } else {
                                self.kb = Some(Focus::Side);
                            }
                        }
                        K::ArrowLeft | K::ArrowRight => {
                            let right = k == K::ArrowRight;
                            if n > 1 {
                                if right {
                                    if part + 1 < n {
                                        self.go(stop, part + 1);
                                    }
                                } else if part > 0 {
                                    self.go(stop, part - 1);
                                }
                            } else if let Some(a) = self.key_step(stop, right) {
                                acts.extend(a);
                            }
                        }
                        K::Enter | K::Space => acts.extend(self.key_press(stop, part)),
                        K::Backspace | K::Delete => {
                            if let Stop::Row(line @ Line::Item(it)) = stop {
                                if self.shown(line).can_default {
                                    acts.push(Act::Reset(it));
                                }
                            }
                        }
                        K::Escape => {
                            self.search.clear();
                            self.kb = Some(Focus::Side);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Left or Right on a row with a value: its next value that way (none at the end); None for a row without one.
    fn key_step(&self, stop: Stop, right: bool) -> Option<Option<Act>> {
        let Stop::Row(Line::Item(it)) = stop else { return None };
        // (Left and Right go between its two controls.)
        if matches!(it, Item::Mod(_)) {
            return None;
        }
        match self.l.row(it).control {
            Control::Toggle(on) => Some((on != right).then_some(Act::Step(it, 1))),
            Control::Choice { values, at, style, .. } => {
                let want = match style {
                    Style::Switch { on } => {
                        if right { on } else if on == 0 { 1 } else { 0 }
                    }
                    _ => {
                        if right { (at + 1).min(values.len().saturating_sub(1)) } else { at.saturating_sub(1) }
                    }
                };
                Some((want != at && want < values.len()).then_some(Act::Choose(it, want)))
            }
            _ => None,
        }
    }

    /// Enter or Space on a stop's control: what its click does.
    fn key_press(&self, stop: Stop, part: usize) -> Option<Act> {
        match stop {
            Stop::ResetPage => Some(Act::ResetPage(self.page)),
            Stop::Hero => {
                let (item, _, usable) = self.main_button();
                (usable && (part > 0 || self.l.ready().is_ok())).then_some(if part > 0 { Act::Activate(item) } else { Act::Choose(Item::Console, (self.l.at(Item::Console).unwrap_or(0) + 1) % 3) })
            }
            Stop::ForCard => crate::fit::card(&self.l).map(|_| Act::ForCard(part > 0)),
            Stop::Tiles => Some(Act::Activate(Item::Preset(TILES[part]))),
            Stop::Cards => self.cards().into_iter().nth(part).map(|card| card.act),
            Stop::Row(Line::ResetAll) => Some(Act::ResetAll),
            Stop::Row(Line::Item(it)) => match self.l.row(it).control {
                Control::Toggle(_) if matches!(it, Item::Mod(_)) && part == 0 => Some(Act::Activate(it)),
                Control::Toggle(_) => Some(Act::Step(it, 1)),
                Control::Choice { style: Style::Rate, .. } => Some(Act::TypeRate(it)),
                Control::Choice { style, .. } => {
                    let drawn = self.parts.get(&stop);
                    if drawn.map_or(matches!(style, Style::Dropdown), |d| d.1) {
                        let anchor = drawn.and_then(|d| d.0.first()).copied().unwrap_or(Rect::NOTHING);
                        Some(Act::OpenList(it, anchor))
                    } else {
                        Some(Act::Step(it, 1))
                    }
                }
                Control::Folder { i, word, .. } => Some(match part {
                    0 => Act::FolderMode(i, word),
                    1 => Act::Activate(Item::Folder(i)),
                    _ => Act::OpenFolder(i),
                }),
                Control::Action(_) => Some(Act::Activate(it)),
                Control::Info => None,
            },
        }
    }

    /// The keyboard's place follows the mouse's last use.
    fn mouse_focus(&mut self, a: &Act) {
        let row = |it: Item, part: usize| Some(Focus::Page(Stop::Row(Line::Item(it)), part));
        let f = match *a {
            Act::Page(_) => Some(Focus::Side),
            Act::Activate(Item::PlayX | Item::PlayS) => Some(Focus::Page(Stop::Hero, 1)),
            Act::Activate(Item::Preset(i)) if TILES.contains(&i) => TILES.iter().position(|&t| t == i).map(|k| Focus::Page(Stop::Tiles, k)),
            Act::FolderMode(i, _) => row(Item::Folder(i), 0),
            Act::Activate(Item::Folder(i)) => row(Item::Folder(i), 1),
            Act::OpenFolder(i) => row(Item::Folder(i), 2),
            Act::Step(it @ Item::Mod(_), _) => row(it, 1),
            Act::Choose(it, _) | Act::Step(it, _) | Act::Reset(it) | Act::Activate(it) | Act::OpenList(it, _) | Act::TypeRate(it) | Act::Rate(it, _) => row(it, 0),
            Act::ResetPage(_) => Some(Focus::Page(Stop::ResetPage, 0)),
            Act::ResetAll => Some(Focus::Page(Stop::Row(Line::ResetAll), 0)),
            _ => None,
        };
        if f.is_some() {
            self.kb = f;
        }
    }

    /// A stop's controls as drawn: kept for the keyboard, and its ring on the one the keyboard is on.
    fn mark(&mut self, p: &Painter, stop: Stop, parts: Vec<Rect>, list: bool) {
        if let Some(Focus::Page(s, k)) = self.kb {
            if s == stop {
                if let Some(r) = parts.get(k) {
                    theme::focus_ring(p, *r, self.kb_a);
                }
            }
        }
        self.parts.insert(stop, (parts, list));
    }

    /// The player's zoom (60% to 200%, and no more than lets the smallest window fit the screen); the window grows
    /// or shrinks with it.
    fn zoom(&mut self, ctx: &egui::Context, z: f32) {
        let mut top = 2.0f32;
        if let Some((w, h)) = crate::sys::work_area() {
            let s = crate::sys::system_scale();
            top = top.min((w as f32 / s * 0.96 / (MIN_W * self.zoom_base)).min(h as f32 / s * 0.96 / (MIN_H * self.zoom_base)));
        }
        let z = ((z * 10.0).round() / 10.0).clamp(0.6, top.max(0.6));
        if (z - self.zoom_user).abs() < 0.01 {
            return;
        }
        let size = ctx.input(|i| i.viewport().inner_rect.map(|r| r.size()));
        self.zoom_user = z;
        ctx.set_zoom_factor(self.zoom_base * z);
        self.resize_to = Some((size, self.zoom_base * z));
        self.l.set_note(format!("Zoom {:.0}% (Ctrl+Plus, Ctrl+Minus, Ctrl+0)", z * 100.0), Tone::Dim);
    }

    /// Once a new zoom is in: the window's least size again, and its size kept as a share of the screen.
    fn pending_resize(&mut self, ctx: &egui::Context) {
        let Some((size, want)) = self.resize_to else { return };
        if (ctx.zoom_factor() - want).abs() > 1e-4 {
            return;
        }
        self.resize_to = None;
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(MIN_W, MIN_H)));
        let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if let (Some(mut s), false) = (size, maxed) {
            // The old size in points is the same share of the screen at the new zoom.
            if let Some((w, h)) = crate::sys::work_area() {
                let sc = crate::sys::system_scale();
                s.x = s.x.min(w as f32 / sc * 0.96 / want);
                s.y = s.y.min(h as f32 / sc * 0.96 / want);
            }
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(s.max(vec2(MIN_W, MIN_H))));
        }
    }

    /// The window's edges and corners: drag them to resize it (the window has no frame of its own), with the
    /// resize pointers; not while it is maximised.
    fn grips(&mut self, ui: &Ui, full: Rect) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
            return;
        }
        use egui::ResizeDirection as D;
        let (l, t, r, b) = (full.left(), full.top(), full.right(), full.bottom());
        let (e, c) = (GRIP, GRIP_CORNER);
        let zones = [
            (D::NorthWest, Rect::from_min_max(pos2(l, t), pos2(l + c, t + e)), CursorIcon::ResizeNwSe),
            (D::NorthWest, Rect::from_min_max(pos2(l, t), pos2(l + e, t + c)), CursorIcon::ResizeNwSe),
            (D::NorthEast, Rect::from_min_max(pos2(r - c, t), pos2(r, t + e)), CursorIcon::ResizeNeSw),
            (D::NorthEast, Rect::from_min_max(pos2(r - e, t), pos2(r, t + c)), CursorIcon::ResizeNeSw),
            (D::SouthWest, Rect::from_min_max(pos2(l, b - e), pos2(l + c, b)), CursorIcon::ResizeNeSw),
            (D::SouthWest, Rect::from_min_max(pos2(l, b - c), pos2(l + e, b)), CursorIcon::ResizeNeSw),
            (D::SouthEast, Rect::from_min_max(pos2(r - c, b - e), pos2(r, b)), CursorIcon::ResizeNwSe),
            (D::SouthEast, Rect::from_min_max(pos2(r - e, b - c), pos2(r, b)), CursorIcon::ResizeNwSe),
            (D::North, Rect::from_min_max(pos2(l + c, t), pos2(r - c, t + e)), CursorIcon::ResizeVertical),
            (D::South, Rect::from_min_max(pos2(l + c, b - e), pos2(r - c, b)), CursorIcon::ResizeVertical),
            (D::West, Rect::from_min_max(pos2(l, t + c), pos2(l + e, b - c)), CursorIcon::ResizeHorizontal),
            (D::East, Rect::from_min_max(pos2(r - e, t + c), pos2(r, b - c)), CursorIcon::ResizeHorizontal),
        ];
        for (k, (dir, rect, cursor)) in zones.into_iter().enumerate() {
            let resp = ui.interact(rect, Id::unique(("grip", k)), Sense::drag());
            if resp.contains_pointer() || resp.dragged() {
                ctx.set_cursor_icon(cursor);
            }
            if resp.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }

    /// A button that asks twice: true on the second click within three seconds.
    fn ask(&mut self, what: &'static str, now: f64) -> bool {
        if self.confirm.is_some_and(|c| c.0 == what && now <= c.1) {
            self.confirm = None;
            true
        } else {
            self.confirm = Some((what, now + 3.0));
            false
        }
    }

    // ---- the window's bars: the name and its buttons, the tabs, the foot ------------------------------------------

    /// The name, and the window's buttons; drag it to move the window, a double click maximises (and back), as on Windows' title bars.
    fn top_bar(&mut self, ui: &mut Ui, p: &Painter, full: Rect, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let bar = Rect::from_min_max(full.min, pos2(full.right(), full.top() + TOOLBAR));
        let drag = ui.interact(bar, Id::unique("bar-drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            acts.push(Act::Maximise);
        }
        self.hits.push((Target::Toolbar, Rect::from_center_size(bar.center(), vec2(40.0, 24.0))));
        p.rect_filled(bar, CornerRadius::ZERO, col(SIDEBAR, theme::glass(0.66)));
        if self.intro.is_none() {
            logo(p, pos2(bar.left() + 16.0, bar.center().y + 1.0), 48.0, theme::Rum::STILL);
        }

        // The window's buttons.
        let mut right = bar.right();
        let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let size_glyph = if maxed { Glyph::Restore } else { Glyph::Maximise };
        for (target, glyph, act) in [(Target::Close, Glyph::Close, Act::Close), (Target::Maximise, size_glyph, Act::Maximise), (Target::Minimise, Glyph::Minimise, Act::Minimise)] {
            let r = Rect::from_min_max(pos2(right - CAPTION_W, bar.top()), pos2(right, bar.top() + CAPTION_H));
            let id = Id::unique(("caption", format!("{target:?}")));
            if let Some(resp) = self.hit(ui, Some(target), r, bar, id, Sense::click()) {
                let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered(), 26.0);
                let down = resp.is_pointer_button_down_on();
                if hot > 0.0 {
                    let fill = if target == Target::Close {
                        Color32::from_rgba_unmultiplied(196, 43, 28, (255.0 * hot * if down { 0.85 } else { 1.0 }) as u8)
                    } else {
                        white((0.06 + if down { 0.04 } else { 0.0 }) * hot)
                    };
                    p.rect_filled(r, CornerRadius::ZERO, fill);
                }
                theme::glyph(p, glyph, r.center(), 10.0, ink(FG_SECONDARY + (FG - FG_SECONDARY) * hot), self.icons);
                if resp.clicked() {
                    acts.push(act);
                }
                if resp.hovered() {
                    let tip = match target {
                        Target::Close => "Close",
                        Target::Maximise if maxed => "Restore down",
                        Target::Maximise => "Maximise",
                        _ => "Minimise",
                    };
                    self.want_tip(id.with("tip"), tip.into(), r, 0.6);
                }
            }
            right -= CAPTION_W;
        }
        self.search_box(ui, p, Rect::from_center_size(pos2(right - 20.0 - SEARCH_W * 0.5, bar.center().y + 3.0), vec2(SEARCH_W, 34.0)));
    }

    /// The search over every page's rows.
    fn search_box(&mut self, ui: &mut Ui, p: &Painter, r: Rect) {
        let ctx = ui.ctx().clone();
        let id = Id::unique("search");
        let resp = self.hit(ui, Some(Target::Search), r, r, id.with("box"), Sense::click());
        let hot = resp.as_ref().is_some_and(|x| x.hovered());
        if resp.is_some_and(|x| x.on_hover_cursor(CursorIcon::Text).clicked()) && !self.searching {
            self.searching = true;
            self.search_new = true;
        }
        let lit = self.anim.unit(&ctx, id.with("h"), self.searching || hot, 22.0);
        theme::chamfer(p, r, CUT_CARD, col(FIELD, 1.0), col(ACCENT, 0.30 + 0.60 * lit));
        // A glass: its ring and its handle.
        let at = pos2(r.left() + 18.0, r.center().y - 1.0);
        let line = Stroke::new(1.6, ink(FG_SECONDARY));
        p.circle_stroke(at, 5.0, line);
        p.line_segment([at + vec2(3.6, 3.6), at + vec2(7.6, 7.6)], line);
        let tx = r.left() + 34.0;
        if self.searching {
            let old = ui.visuals().clone();
            {
                let v = ui.visuals_mut();
                v.selection.bg_fill = col(ACCENT, 0.35);
                v.text_cursor.stroke = Stroke::new(1.5, white(FG));
                v.extreme_bg_color = Color32::TRANSPARENT;
            }
            let er = Rect::from_min_max(pos2(tx, r.top() + 7.0), pos2(r.right() - 34.0, r.bottom() - 5.0));
            let mut text = self.search.clone();
            let edit = egui::TextEdit::singleline(&mut text).id(id).frame(egui::Frame::NONE).font(theme::font(T_SM, false)).text_color(white(FG)).char_limit(40);
            let out = ui.scope_builder(egui::UiBuilder::new().max_rect(er), |ui| ui.add(edit.desired_width(er.width()))).inner;
            *ui.visuals_mut() = old;
            if std::mem::take(&mut self.search_new) {
                out.request_focus();
            } else if out.lost_focus() {
                self.searching = false;
            }
            if text != self.search {
                self.search = text.trim_start().to_owned();
                self.scroll[self.page] = 0.0;
                self.popup = None;
                self.kb = None;
            }
        } else if !self.search.is_empty() {
            theme::typed_text(p, tx, r.center().y, Align::Min, &self.search, T_SM, false, white(FG));
        }
        if self.search.is_empty() {
            theme::text(p, tx, r.center().y, Align::Min, "Search every setting", T_SM, false, ink(FG_TERTIARY));
            if !self.searching {
                theme::text(p, r.right() - 12.0, r.center().y, Align::Max, "Ctrl F", theme::T_XS, false, ink(FG_TERTIARY));
            }
        } else {
            let out = Rect::from_center_size(pos2(r.right() - 17.0, r.center().y), vec2(24.0, 24.0));
            if let Some(resp) = self.hit(ui, None, out, r, id.with("out"), Sense::click()) {
                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                theme::glyph(p, Glyph::Close, out.center(), 9.0, ink(if resp.hovered() { FG } else { FG_SECONDARY }), self.icons);
                if resp.clicked() {
                    self.search.clear();
                }
            }
        }
    }

    /// The pages, side by side; the settings' are one tab here, and have a line of their own under it.
    fn tabs(&mut self, ui: &mut Ui, p: &Painter, full: Rect, acts: &mut Vec<Act>) {
        let strip = Rect::from_min_size(pos2(full.left(), full.top() + TOOLBAR), vec2(full.width(), TABS));
        p.rect_filled(strip, CornerRadius::ZERO, col(SIDEBAR, theme::glass(0.66)));
        let run = shared(self.page);
        let tabs: Vec<(usize, String)> = self
            .nav()
            .into_iter()
            .filter(|&i| shared(i).is_none_or(|run| i == page(NAV[run].1[0])))
            .map(|i| match shared(i) {
                Some(1) => (self.settings_page, "Settings".to_owned()),
                // (The tab stands for the page shown, or the run's first.)
                Some(its) => (if run == Some(its) { self.page } else { i }, "System".to_owned()),
                None => (i, said(PAGES[i].name)),
            })
            .collect();
        self.tab_line(ui, p, strip, &tabs, "nav", acts);
        if let Some(run) = run {
            let strip = Rect::from_min_size(pos2(full.left(), strip.bottom()), vec2(full.width(), SUBTABS));
            p.rect_filled(strip, CornerRadius::ZERO, col(CARD, 0.35));
            p.hline(strip.x_range(), strip.bottom(), Stroke::new(1.0, white(BORDER)));
            let tabs: Vec<(usize, String)> = NAV[run].1.iter().map(|name| (page(name), if *name == "SYSTEM" { "This PC".to_owned() } else { said(name) })).collect();
            self.tab_line(ui, p, strip, &tabs, "sub", acts);
        }
    }

    /// One line of tabs; the one shown is on a gold label that slides to it, or, among the settings, over a gold line.
    fn tab_line(&mut self, ui: &mut Ui, p: &Painter, strip: Rect, tabs: &[(usize, String)], line: &'static str, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let (size, under) = (T_SM, line == "sub");
        let mut x = strip.left() + 12.0;
        // (Many tabs in a narrow window, or a language with long words: they stand closer.)
        let wide: Vec<f32> = tabs.iter().map(|(_, name)| theme::measure_tab(p, name, size)).collect();
        let apart = ((strip.width() - 24.0 - wide.iter().sum::<f32>()) / tabs.len().max(1) as f32).clamp(6.0, 34.0);
        let places: Vec<Rect> = wide
            .iter()
            .map(|wide| {
                let r = Rect::from_min_size(pos2(x, strip.top()), vec2(wide + apart, strip.height()));
                x = r.right();
                r
            })
            .collect();
        if let Some(at) = tabs.iter().position(|t| t.0 == self.page) {
            let left = self.anim.follow(&ctx, Id::unique((line, "tab-x")), places[at].left(), 22.0, 0.3);
            let wide = self.anim.follow(&ctx, Id::unique((line, "tab-w")), places[at].width(), 22.0, 0.3);
            let r = Rect::from_min_size(pos2(left, strip.top()), vec2(wide, strip.height()));
            if under {
                p.rect_filled(Rect::from_min_max(pos2(r.left() + apart * 0.5, r.bottom() - 3.0), pos2(r.right() - apart * 0.5, r.bottom())), CornerRadius::ZERO, col(ACCENT, 1.0));
            } else {
                p.rect_filled(r.shrink2(vec2(1.0, 5.0)), theme::LEAF, col(ACCENT, 1.0));
            }
        }
        for ((i, name), r) in tabs.iter().zip(&places) {
            // (The settings' pages are named by their own line's.)
            let target = (under || shared(*i).is_none()).then_some(Target::Rail(*i));
            let Some(resp) = self.hit(ui, target, *r, strip, Id::unique((line, name)), Sense::click()) else { continue };
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let active = *i == self.page;
            let hot = self.anim.unit(&ctx, Id::unique((line, "h", name)), resp.hovered() && !active, 22.0);
            let sel = self.anim.unit(&ctx, Id::unique((line, "sel", name)), active, 22.0);
            let c = lerp_color(lerp_color(ink(FG_SECONDARY), col(ACCENT, 1.0), hot), if under { white(FG) } else { col(theme::INK_ON_PRIMARY, 1.0) }, sel);
            theme::tab_text(p, r.center(), name, size, c);
            if active && (under || shared(*i).is_none()) && self.kb == Some(Focus::Side) && self.kb_a > 0.0 {
                let c = if under { ACCENT } else { theme::INK_ON_PRIMARY };
                p.rect_stroke(r.shrink2(vec2(4.0, 8.0)), theme::LEAF, Stroke::new(2.0, col(c, self.kb_a)), StrokeKind::Inside);
            }
            if resp.clicked() {
                acts.push(Act::Page(*i));
            }
        }
    }

    /// Which build this folder holds and whose work it stands on, what stands in the way of playing, and Play.
    fn foot(&mut self, ui: &mut Ui, p: &Painter, full: Rect, now: f64, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let bar = Rect::from_min_max(pos2(full.left(), full.bottom() - FOOT_WORDS), full.max);
        let slosh = self.slosh;
        let x = bar.left() + 20.0;
        let name = theme::text(p, x, bar.center().y - 9.0, Align::Min, self.l.release_name(), T_SM, true, col(theme::ON_RUM, 1.0));
        // (A version sent out to be tried says so, not in small print.)
        let name = if self.l.release_name().contains("(test)") {
            let r = Rect::from_min_size(pos2(name.right() + 10.0, name.center().y - 9.0), vec2(96.0, 18.0));
            p.rect_filled(r, CornerRadius::same(9), col(ACCENT, 1.0));
            theme::text(p, r.center().x, r.center().y, Align::Center, "Test version", theme::T_XS, true, col(SIDEBAR, 1.0));
            r
        } else {
            name
        };
        // (A newer one is told here, where the version is; it is got by a click only.)
        let name = match self.l.newer_rum().map(|v| format!("Get v{v}")) {
            Some(word) => {
                let r = Rect::from_min_size(pos2(name.right() + 10.0, name.center().y - 10.0), vec2(theme::measure(p, &word, theme::T_XS, true) + 24.0, 20.0));
                let id = Id::unique("newer-rum");
                if let Some(resp) = self.hit(ui, None, r, bar, id, Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered(), 22.0);
                    p.rect_filled(r, CornerRadius::same(10), col(SUCCESS, 0.85 + 0.15 * hot));
                    theme::text(p, r.center().x, r.center().y, Align::Center, &word, theme::T_XS, true, col(SIDEBAR, 1.0));
                    if resp.hovered() {
                        self.want_tip(id.with("tip"), "A newer RUM is out. Opens its download page on GitHub in your browser, with what is new.".to_owned(), r, TIP_DELAY);
                    }
                    if resp.clicked() {
                        acts.push(Act::NewerRum);
                    }
                }
                r
            }
            None => {
                let looks = self.l.job.is_some_and(|job| job.0 == crate::launcher::Job::Look);
                let word = if looks { "Checking\u{2026}" } else { "Check for updates" };
                let r = Rect::from_min_size(pos2(name.right() + 10.0, name.center().y - 10.0), vec2(theme::measure(p, word, theme::T_XS, false) + 24.0, 22.0));
                let id = Id::unique("look-for-newer");
                if let Some(resp) = self.hit(ui, None, r, bar, id, Sense::click()) {
                    let resp = if looks { resp } else { resp.on_hover_cursor(CursorIcon::PointingHand) };
                    let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && !looks, 22.0);
                    theme::ice(p, r, 0.0, hot);
                    theme::text(p, r.center().x, r.center().y, Align::Center, word, theme::T_XS, false, col(theme::ON_RUM, 1.0));
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !looks, word));
                    if resp.hovered() {
                        self.want_tip(id.with("tip"), "Asks GitHub for newer versions of RUM and of your mods. Nothing is changed without you.".to_owned(), r, TIP_DELAY);
                    }
                    if resp.clicked() && !looks {
                        acts.push(Act::Activate(Item::Look));
                    }
                }
                r
            }
        };
        let credits = theme::text(p, x, bar.center().y + 11.0, Align::Min, &CREDITS.join(" \u{00b7} "), theme::T_XS, false, col(theme::ON_RUM, 0.78));
        let said = name.right().max(credits.right());
        // Play, always at hand at the right; on PLAY its card has it.
        let play_left = if self.search.is_empty() && PAGES[self.page].name == "PLAY" {
            bar.right() - 14.0
        } else {
            let (item, word, usable) = self.main_button();
            let bh = 42.0;
            let w = (theme::measure(p, word, theme::T_LG + 3.0, true) + 74.0).max(150.0);
            let x1 = bar.right() - 20.0;
            let r = Rect::from_min_size(pos2(x1 - w, bar.center().y - bh * 0.5), vec2(w, bh));
            let id = Id::unique("bar-play");
            if let Some(resp) = self.hit(ui, None, r, bar, id, Sense::click()) {
                let resp = if usable { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp.on_hover_cursor(CursorIcon::NotAllowed) };
                let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && usable, 22.0);
                let down = resp.is_pointer_button_down_on() && usable;
                let ink = theme::play_face(p, r, hot, down, usable);
                let word = theme::text(p, r.center().x + 11.0, r.center().y, Align::Center, word, theme::T_LG + 3.0, true, ink);
                theme::play_mark(p, pos2(word.left() - 16.0, r.center().y), 14.0, ink);
                if resp.hovered() {
                    let row = self.l.row(item);
                    let text = if usable { row.about } else { format!("{}\n\n{}", row.about, row.effect) };
                    self.want_tip(id.with("tip"), text, r, TIP_DELAY);
                }
                if resp.clicked() && usable {
                    acts.push(Act::Activate(item));
                }
            }
            r.left()
        };
        // Our pages: quiet, and never in the way of playing.
        let mut links_left = play_left - 6.0;
        for (n, (name, url, about)) in LINKS.iter().enumerate().rev() {
            let r = Rect::from_min_size(pos2(links_left - 7.0 - 36.0, bar.center().y - 15.0), vec2(36.0, 36.0));
            // They never reach the text at the left, nor the room of the pill that says what is missing.
            if r.left() < said + 110.0 {
                break;
            }
            let id = Id::unique("bar-link").with(n);
            if let Some(resp) = self.hit(ui, None, r, bar, id, Sense::click()) {
                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered(), 22.0);
                let down = resp.is_pointer_button_down_on();
                // (An ice cube each, none quite straight; they bob with the rum, and rise a little under the pointer.)
                let bob = 3.0 * slosh * (slosh * 9.0 + n as f32 * 1.7).sin() - 2.0 * hot + if down { 1.5 } else { 0.0 };
                let cube = r.translate(vec2(0.0, bob));
                theme::ice(p, cube, [-0.10, 0.07, -0.05, 0.11, -0.08, 0.06, -0.11, 0.08][n % 8] + 0.10 * slosh * (slosh * 7.0 + n as f32).sin(), hot);
                theme::link_mark_plain(p, Rect::from_center_size(cube.center(), vec2(19.0, 19.0)), n, col([255, 250, 240], 1.0));
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *name));
                if resp.hovered() {
                    self.want_tip(id.with("tip"), format!("{about}\n\nOpens {} in your browser.", url.trim_start_matches("https://")), r, TIP_DELAY);
                }
                if resp.clicked() {
                    acts.push(Act::Link(n));
                }
            }
            links_left = r.left();
        }
        let right = links_left - 8.0;
        // What stands in the way of playing, as a small pill beside Play (its whole text on hover;
        // a click shows SETUP, or the logs).
        if let Some((text, tone)) = self.status() {
            let ink = match tone {
                Tone::Later => col(SUCCESS, 1.0),
                _ => col(WARNING, 1.0),
            };
            let room = (right - 24.0 - said).clamp(60.0, 420.0);
            let short = theme::fit(p, &text, theme::T_XS, false, room - 36.0);
            let w = theme::measure(p, &short, theme::T_XS, false) + 36.0;
            let r = Rect::from_min_max(pos2(right - 12.0 - w, bar.center().y - 12.0), pos2(right - 12.0, bar.center().y + 12.0));
            if let Some(resp) = self.hit(ui, None, r, bar, Id::unique("status-pill"), Sense::click()) {
                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                let hot = self.anim.unit(&ctx, Id::unique("status-h"), resp.hovered(), 22.0);
                let base = match tone {
                    Tone::Later => SUCCESS,
                    _ => WARNING,
                };
                p.rect_filled(r, theme::LEAF, col(SIDEBAR, 0.72));
                p.rect_filled(r, theme::LEAF, col(base, STATUS_SOFT + 0.06 * hot));
                if resp.clicked() {
                    acts.push(Act::Page(page(if self.setup || self.l.trouble.is_none() { "PLAY" } else { "LOGS" })));
                }
                if resp.hovered() {
                    self.want_tip(Id::unique("status-tip"), text.clone(), r, 0.3);
                }
            }
            if matches!(tone, Tone::Later) {
                ctx.request_repaint_after(std::time::Duration::from_millis(33));
                let pulse = 0.6 + 0.4 * ((now * 3.0).sin() as f32 * 0.5 + 0.5);
                // Kelvaroq's state mark: a square, never a disc.
                p.rect_filled(Rect::from_center_size(pos2(r.left() + 13.0, r.center().y), vec2(7.0, 7.0)), CornerRadius::ZERO, col(SUCCESS, pulse));
            } else {
                theme::glyph(p, Glyph::Warning, pos2(r.left() + 14.0, r.center().y), 12.0, ink, self.icons);
            }
            theme::text(p, r.left() + 26.0, r.center().y, Align::Min, &short, theme::T_XS, false, ink);
        }
    }

    /// Something worth knowing before playing: the game running, what is done for it, why Play cannot start. Nothing when
    /// all is ready.
    fn status(&self) -> Option<(String, Tone)> {
        if self.l.playing {
            return Some(("Game running: changes are for its next start".into(), Tone::Later));
        }
        if let Some(doing) = self.l.doing() {
            return Some((doing, Tone::Later));
        }
        if let Some(trouble) = &self.l.trouble {
            return Some((trouble.clone(), Tone::Fixed));
        }
        if let Some(step) = self.l.next_step() {
            return Some((step.head.to_owned(), Tone::Fixed));
        }
        if let Err(e) = self.l.ready() {
            return Some((crate::launcher::capital(&e), Tone::Fixed));
        }
        None
    }

    // ---- the main surface: the page --------------------------------------------------------------

    fn main_surface(&mut self, ui: &mut Ui, p: &Painter, full: Rect, now: f64, acts: &mut Vec<Act>) {
        let tabs = TABS + if shared(self.page).is_some() { SUBTABS } else { 0.0 };
        let m = Rect::from_min_max(pos2(full.left(), full.top() + TOOLBAR + tabs), pos2(full.right(), full.bottom() - FOOT));
        self.main_rect = m;
        p.rect_filled(m, CornerRadius::ZERO, col(SURFACE, theme::glass(0.52)));
        theme::sky(&p.with_clip_rect(m.intersect(p.clip_rect())), m);
        // The window is a glass: a little rum on PLAY, more with every page, full on the last one.
        let order = nav_order();
        let to = order.iter().position(|&i| i == self.page).unwrap_or(0) as f32 / (order.len() - 1) as f32;
        // Another page: what is missing is poured in (or runs out), a little too much at first, and it settles.
        let moves = crate::sys::animates();
        if to != self.glass.1 {
            self.glass = (self.glass_now, to, now);
        }
        let (from, to, since) = self.glass;
        let t = if moves { (now - since) as f32 } else { f32::INFINITY };
        let fuller = to > from;
        let s = ((t - if fuller { theme::FALLS } else { 0.0 }) / 0.75).clamp(0.0, 1.0);
        let over = if t < theme::POUR { (s * std::f32::consts::PI).sin() * s * 0.03 } else { 0.0 };
        self.glass_now = from + (to - from) * s * s * (3.0 - 2.0 * s) + if fuller { over } else { -over };
        self.slosh = (t / 0.15).clamp(0.0, 1.0) * (1.0 - t / theme::POUR).clamp(0.0, 1.0).powi(2);
        if t < theme::POUR {
            self.glass_run = (self.glass_run + ui.input(|i| i.stable_dt).min(0.05) * 9.0 * self.slosh).rem_euclid(std::f32::consts::TAU * 10.0);
            ui.ctx().request_repaint();
        }
        let level = self.glass_now.clamp(0.0, 1.02);
        let top = (m.bottom() + 8.0) + (m.top() + 26.0 - m.bottom() - 8.0) * level;
        let whole = Rect::from_min_max(m.min, full.max);
        theme::glass_of_rum(&p.with_clip_rect(whole.intersect(p.clip_rect())), whole, top, self.slosh, self.glass_run, (fuller && t < theme::POUR).then_some(t));
        self.page_view(ui, p, m, now, acts);
    }

    // ---- the page -----------------------------------------------------------------------------------------------

    /// Has every text of every row looked up, shown or not (`RUM_TEXTS`).
    pub fn every_text(&self) {
        lang::set(self.l.game_value("language"));
        for page in PAGES {
            [page.name, page.blurb].into_iter().for_each(|t| drop(lang::of(t)));
            for item in page.items() {
                let s = self.shown(Line::Item(item));
                [&s.label, &s.value, &s.sub, &s.about].into_iter().for_each(|t| drop(lang::of(t)));
                self.l.choices(item).into_iter().flat_map(|c| c.1).for_each(|v| drop(lang::of(&v.1)));
            }
        }
    }

    fn groups(&self, page: usize) -> Vec<Group> {
        if self.search.is_empty() {
            return self.page_lines(page);
        }
        // What is searched for, of every page, under the page's name.
        let mut out = Vec::new();
        for i in nav_order() {
            // (PLAY's rows stand on their own pages too; the console is its card's switch.)
            let play = PAGES[i].name == "PLAY";
            let is = |line: &Line| {
                let s = self.shown(*line);
                let key = self.key_of(*line).unwrap_or("");
                let choices = match line {
                    Line::Item(it) => self.l.choices(*it).map(|c| c.1.into_iter().map(|v| v.1).collect::<Vec<_>>().join("\n")).unwrap_or_default(),
                    Line::ResetAll => String::new(),
                };
                found(&self.search, &[&s.label, &s.sub, &s.about, key, &key.replace('_', " "), &choices, PAGES[i].name])
            };
            let all = if play { vec![Line::Item(Item::Console)] } else { self.page_lines(i).into_iter().flat_map(|g| g.lines).collect() };
            let mut lines: Vec<Line> = all.into_iter().filter(|l| !matches!(l, Line::Item(Item::Run(_)))).filter(is).collect();
            // (Named so comes before spoken of.)
            lines.sort_by_key(|l| !found(&self.search, &[&self.shown(*l).label]));
            if !lines.is_empty() {
                out.push(Group { title: PAGES[i].name, lines });
            }
        }
        out.sort_by_key(|g| !g.lines.iter().any(|l| found(&self.search, &[&self.shown(*l).label])));
        out
    }

    fn page_lines(&self, page: usize) -> Vec<Group> {
        let name = PAGES[page].name;
        let mut out: Vec<Group> = self
            .l
            .page_groups(name)
            .into_iter()
            // (PLAY's starts and console are its card's buttons)
            .map(|(title, items)| Group { title, lines: items.into_iter().filter(|i| !matches!(i, Item::PlayX | Item::PlayS | Item::Console)).map(Line::Item).collect() })
            .filter(|g| !g.lines.is_empty())
            .collect();
        if name == "ADVANCED" {
            out.push(Group { title: "Start over", lines: vec![Line::ResetAll] });
        }
        out
    }

    fn key_of(&self, line: Line) -> Option<&'static str> {
        match line {
            Line::Item(Item::Folder(i)) => Some(FOLDER_KEYS[i]),
            Line::Item(it) => self.l.choices(it).map(|c| c.0),
            _ => None,
        }
    }

    fn shown(&self, line: Line) -> Shown {
        let plain = |label: &str, verb: &'static str, about: &str, sub: &str| Shown {
            line,
            label: label.to_owned(),
            value: String::new(),
            warn: false,
            kind: Kind::Action { verb },
            about: about.to_owned(),
            sub: sub.to_owned(),
            sub_tone: Tone::Dim,
            can_default: false,
            later: false,
        };
        let item = match line {
            Line::ResetAll => {
                return plain(
                    "Every setting to its default",
                    "Reset all",
                    "Sets every option of these pages, and all of the game's own settings (F10), back to what they are by themselves. The folders, the keys, your presets and env.ini stay. Asks for a second click.",
                    "The folders, keys and your presets stay. Asks for a second click.",
                );
            }
            Line::Item(it) => it,
        };
        let r = self.l.row(item);
        let later = self.snapshot.as_ref().is_some_and(|s| {
            self.key_of(line).is_some_and(|k| s.get(k).is_some_and(|v| !v.eq_ignore_ascii_case(&self.l.ini.get(k))))
        });
        let mut value = r.value.clone();
        // The line under the name: what it does now when that matters (a problem, a state), else what it is for. (The rows of
        // `launcher_more.rs` say that themselves.)
        let what = || match (item, &r.control) {
            (Item::Folder(i), _) => brief(FOLDER_KEYS[i]).map(str::to_owned),
            (Item::Extra(_), Control::Choice { key, .. }) => brief(key).map(str::to_owned),
            _ => Some(r.effect.clone()).filter(|effect| !effect.is_empty()),
        }
        .unwrap_or_else(|| first_sentence(&r.about));
        let (mut sub, mut sub_tone) = if matches!(r.tone, Tone::Fixed | Tone::Now) || r.fixed {
            (r.effect.clone(), if r.fixed { Tone::Fixed } else { r.tone })
        } else {
            (what(), Tone::Dim)
        };
        let (kind, can_default) = match &r.control {
            Control::Choice { values, at, default_at, style, .. } => {
                let can = default_at.is_some() && !r.is_default;
                let labels = || values.iter().map(|v| v.1.clone()).collect::<Vec<_>>();
                let kind = match style {
                    Style::Switch { on } => Kind::Switch { on: *at == *on },
                    Style::Segments => Kind::Segments { labels: labels(), at: *at },
                    Style::Slider => Kind::Slider { labels: labels(), at: *at },
                    Style::Dropdown => Kind::Dropdown,
                    Style::Rate => Kind::Rate { at: *at },
                };
                (kind, can)
            }
            Control::Toggle(on) => (Kind::Switch { on: *on }, !r.is_default),
            Control::Folder { i, word, .. } => {
                if !r.fixed {
                    sub = if *word { what() } else { r.value.clone() };
                    sub_tone = Tone::Dim;
                }
                (Kind::Folder { i: *i, word: *word }, !*word)
            }
            Control::Action(verb) => {
                sub = r.effect.clone();
                sub_tone = if r.fixed { Tone::Fixed } else { r.tone };
                // A button's own word is enough.
                if value == *verb {
                    value = String::new();
                }
                (Kind::Action { verb }, false)
            }
            Control::Info => {
                sub = r.effect.clone();
                sub_tone = r.tone;
                (Kind::Info, false)
            }
        };
        if matches!(item, Item::EnvIni | Item::Log) {
            // Their value is the file's name: the line under says it.
            // (Lower case is for English alone: German has capitals inside.)
            let said = lang::of(&sub);
            sub = if *said == *sub { format!("{}: {}", value, sub.trim_end_matches('.').to_lowercase()) } else { format!("{value}: {said}") };
            value = String::new();
        }
        Shown { line, label: r.label.clone(), value, warn: r.fixed, kind, about: r.about.clone(), sub, sub_tone, can_default, later }
    }

    /// The page: its head, PLAY's start card, its sections of rows; the scroll bar.
    fn page_view(&mut self, ui: &mut Ui, base: &Painter, view: Rect, now: f64, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let page = self.page;
        let groups = self.groups(page);
        let shown: Vec<Vec<Shown>> = groups.iter().map(|g| g.lines.iter().map(|l| self.shown(*l)).collect()).collect();
        let searched = !self.search.is_empty();
        let is_play = !searched && PAGES[page].name == "PLAY";
        // (Once set up, PLAY has the presets and the card's memory; before that, its steps alone.)
        let picks = is_play && self.can_pick();
        let head = if searched { FOUND_H } else if picks { 16.0 } else { HEADER_H };
        let start = if !is_play { 0.0 } else if picks { HERO_H + 12.0 + PICKS_H } else { HERO_H + GROUP_GAP };
        let side = (of_settings(page) || picks) && view.width() >= SIDE_FROM;

        // The page's height, and the scroll.
        let mut content_h = head + start;
        for g in &groups {
            content_h += GROUP_TITLE + g.lines.len() as f32 * ROW_H + GROUP_GAP;
        }
        let cards_at = content_h;
        if is_play {
            content_h += CARDS_H;
        }
        content_h += 24.0;
        let max_scroll = (content_h - view.height()).max(0.0);
        self.hits.push((Target::List, view.shrink(8.0)));
        let ptr = ctx.input(|i| i.pointer.hover_pos());
        let over_popup = ptr.is_some_and(|q| self.popup.as_ref().is_some_and(|pp| pp.rect.contains(q)));
        if ptr.is_some_and(|q| view.contains(q)) && !over_popup {
            let d = wheel_points(&ctx);
            if d != 0.0 {
                self.scroll[page] = (self.scroll[page] - d).clamp(0.0, max_scroll);
                self.scrolled = true;
            }
        }
        self.scroll[page] = self.scroll[page].clamp(0.0, max_scroll);
        // The keyboard moved: its stop scrolled into view.
        if std::mem::take(&mut self.kb_reveal) {
            if let Some(Focus::Page(stop, _)) = self.kb {
                let mut span = match stop {
                    Stop::ResetPage => Some((0.0, head)),
                    Stop::ForCard | Stop::Tiles => Some((head + HERO_H, head + start)),
                    Stop::Hero => Some((head - 12.0, head + HERO_H)),
                    Stop::Cards => Some((cards_at, cards_at + CARDS_H)),
                    Stop::Row(_) => None,
                };
                let mut cy = head + start;
                for g in &groups {
                    cy += GROUP_TITLE;
                    for l in &g.lines {
                        if stop == Stop::Row(*l) {
                            span = Some((cy - GROUP_TITLE * 0.5, cy + ROW_H));
                        }
                        cy += ROW_H;
                    }
                    cy += GROUP_GAP;
                }
                if let Some((a, b)) = span {
                    let s = &mut self.scroll[page];
                    if a - 8.0 < *s {
                        *s = (a - 8.0).max(0.0);
                    } else if b + 16.0 > *s + view.height() {
                        *s = b + 16.0 - view.height();
                    }
                    *s = s.clamp(0.0, max_scroll);
                }
            }
        }

        // The scroll bar (`.scrollbar-on-hover`): shows while the pointer is over the page; drag or click it.
        let track = Rect::from_min_max(pos2(view.right() - 12.0, view.top() + 4.0), pos2(view.right() - 2.0, view.bottom() - 4.0));
        let th = if max_scroll > 0.0 { (track.height() * view.height() / content_h).max(36.0) } else { track.height() };
        let mut bar_hot = false;
        if max_scroll > 0.0 {
            let resp = ui.interact(track, Id::unique(("bar", page)), Sense::click_and_drag());
            bar_hot = resp.hovered() || resp.dragged();
            if resp.dragged() || resp.clicked() || resp.drag_started() {
                if let Some(q) = resp.interact_pointer_pos() {
                    let f = ((q.y - track.top() - th * 0.5) / (track.height() - th)).clamp(0.0, 1.0);
                    self.scroll[page] = f * max_scroll;
                    self.scrolled = true;
                }
            }
        }
        if self.scrolled {
            self.popup = None;
            self.tip = None;
        }
        let scroll = self.anim.follow(&ctx, Id::unique(("scroll", page)), self.scroll[page], 18.0, 0.3);

        // A page arrives fading in and rising 10 points.
        let pt = ease_out(((now - self.page_changed) / 0.26) as f32);
        if pt < 1.0 {
            ctx.request_repaint();
        }
        let rise = (1.0 - pt) * 10.0;
        let mut p = base.with_clip_rect(view.intersect(base.clip_rect()));
        p.multiply_opacity(0.0 + pt);
        let beside = if side { SIDE_W + SIDE_GAP } else { 0.0 };
        let col_w = (view.width() - 2.0 * PAD_X - 24.0 - beside).min(CONTENT_W);
        let cx0 = (view.center().x - (col_w + beside) * 0.5 - 6.0).round();
        let cx1 = cx0 + col_w;
        let mut y = view.top() - scroll + rise;

        // The head: the page's banner with its name and lines, and Reset page.
        if searched {
            let n: usize = groups.iter().map(|g| g.lines.len()).sum();
            let line = match n {
                0 => format!("Nothing is called \u{201c}{}\u{201d}", self.search.trim()),
                1 => "1 setting found".to_owned(),
                _ => format!("{n} settings found"),
            };
            theme::text(&p, cx0, y + 34.0, Align::Min, &line, theme::T_LG + 5.0, true, white(FG));
            y += head;
        } else if picks {
            y += head;
        } else {
            let r = Rect::from_min_size(pos2(cx0, y + 16.0), vec2(col_w, BANNER_H));
            theme::banner(&p, r);
            let [slab, end] = theme::banner_ends(BANNER_H);
            theme::glyph(&p, Glyph::Page(PAGES[page].icon), pos2(r.left() + slab * 0.36, r.center().y), 46.0, col(theme::INK_ON_PRIMARY, 1.0), self.icons);
            let tx = r.left() + slab + 8.0;
            let ty = r.center().y;
            let line = NAV.iter().find(|(_, run)| run.contains(&PAGES[page].name)).map_or("", |(line, _)| line);
            theme::text(&p, tx, ty - 32.0, Align::Min, line, T_SM, true, col(ACCENT, 1.0));
            theme::text(&p, tx, ty - 4.0, Align::Min, &if PAGES[page].name == "SYSTEM" { "This PC".to_owned() } else { said(PAGES[page].name) }, T_HEADING, true, white(FG));
            theme::fade_text(&p, tx, ty + 32.0, PAGES[page].blurb, T_SM, false, ink(FG_SECONDARY), r.right() - end * 0.55 - tx);
            if self.has_reset(page) {
                let asking = self.confirm.is_some_and(|c| c.0 == "page");
                let label = if asking { "Click again to reset" } else { "Reset page" };
                let w = theme::measure(&p, label, T_SM, false) + 16.0 + 24.0;
                let r = Rect::from_min_max(pos2(cx1 - end - w, ty - 30.0), pos2(cx1 - end, ty - 2.0));
                if let Some(resp) = self.hit(ui, Some(Target::ResetPage), r, view, Id::unique(("reset-page", page)), Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    let hot = self.anim.unit(&ctx, Id::unique("reset-page-h"), resp.hovered(), 22.0);
                    let tint = if asking { Tint::Danger } else { Tint::Ghost };
                    let ink = theme::button_face(&p, r, tint, hot, resp.is_pointer_button_down_on(), true);
                    theme::glyph(&p, Glyph::Undo, pos2(r.left() + 17.0, r.center().y), 13.0, ink, self.icons);
                    theme::text(&p, r.left() + 30.0, r.center().y, Align::Min, label, T_SM, false, ink);
                    if resp.clicked() {
                        acts.push(Act::ResetPage(page));
                    }
                    if resp.hovered() && !asking {
                        self.want_tip(Id::unique("reset-page-tip"), "Puts this page's options back to their defaults (folders stay). Asks for a second click.".into(), r, 0.5);
                    }
                }
                self.mark(&p, Stop::ResetPage, vec![r], false);
            }
            y += HEADER_H;
        }

        if is_play {
            self.hero(ui, &p, Rect::from_min_size(pos2(cx0, y), vec2(col_w, HERO_H)), view, acts);
            if picks {
                self.picks(ui, &p, Rect::from_min_size(pos2(cx0, y + HERO_H + 12.0), vec2(col_w, PICKS_H)), view, acts);
            }
            y += start;
        }

        for (g, rows) in groups.iter().zip(shown.iter()) {
            theme::caps(&p, cx0, y + 10.0, &if searched { said(g.title) } else { g.title.to_owned() }, ink(FG_SECONDARY));
            y += GROUP_TITLE;
            for s in rows {
                // Each a card of its own.
                let r = Rect::from_min_size(pos2(cx0, y), vec2(col_w, ROW_H - ROW_GAP));
                if r.bottom() > view.top() && r.top() < view.bottom() {
                    self.row(ui, &p, r, view, s, now, side, acts);
                }
                y += ROW_H;
            }
            y += GROUP_GAP;
        }
        if is_play {
            self.cards_row(ui, &p, Rect::from_min_size(pos2(cx0, y), vec2(col_w, CARDS_H)), view, acts);
        }
        if side {
            let mut p = base.with_clip_rect(view.intersect(base.clip_rect()));
            p.multiply_opacity(pt);
            self.side(ui, &p, Rect::from_min_max(pos2(cx1 + SIDE_GAP, view.top() + 16.0), pos2(cx1 + SIDE_GAP + SIDE_W, view.bottom() - 12.0)), acts);
        }

        if max_scroll > 0.0 {
            let over = ptr.is_some_and(|q| view.contains(q));
            let a = self.anim.follow(&ctx, Id::unique("bar-a"), if bar_hot { 0.32 } else if over { 0.16 } else { 0.0 }, 14.0, 0.004);
            if a > 0.0 {
                let ty = track.top() + (track.height() - th) * (scroll / max_scroll);
                let w = if bar_hot { 8.0 } else { 6.0 };
                let tr = Rect::from_min_max(pos2(track.right() - 2.0 - w, ty), pos2(track.right() - 2.0, ty + th));
                base.rect_filled(tr, CornerRadius::ZERO, white(a));
            }
        }
    }

    /// What the large button does now, its word, and whether it can be pressed: the next step before the first start, else Play.
    fn main_button(&self) -> (Item, &'static str, bool) {
        match self.l.next_step() {
            Some(step) => (step.item, "Play", self.l.job.is_none() && !self.l.playing),
            None => (self.l.play_item(), "Play", self.l.ready().is_ok() && !self.l.playing),
        }
    }

    /// PLAY's start card: the state, whose picture it is (Series S, Series X, PS5 Pro), and Play.
    fn hero(&mut self, ui: &mut Ui, p: &Painter, r: Rect, view: Rect, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let ready = self.l.ready();
        let step = self.l.next_step();
        let running = self.l.playing;
        let doing = self.l.doing().filter(|_| !running);
        let (main, word, main_usable) = self.main_button();
        // Glass, with an edge of the accent while Play would start it.
        theme::chamfer(p, r, CUT_BANNER, col(CARD, 0.55), if main_usable { col(ACCENT, ACCENT_EDGE) } else { white(BORDER) });
        // The tile: the accent's play mark on a field.
        let tile = Rect::from_min_size(pos2(r.left() + 24.0, r.center().y - 26.0), vec2(52.0, 52.0));
        p.rect_filled(tile, theme::LEAF, col(FIELD, 1.0));
        p.rect_stroke(tile, theme::LEAF, Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
        let busy = running || doing.is_some();
        let tone = if busy { SUCCESS } else if main_usable && self.l.trouble.is_none() { ACCENT } else { WARNING };
        if busy {
            p.rect_stroke(Rect::from_center_size(tile.center(), vec2(18.0, 18.0)), CornerRadius::ZERO, Stroke::new(2.0, col(tone, 1.0)), StrokeKind::Inside);
        } else {
            theme::play_mark(p, tile.center() + vec2(2.0, 0.0), 20.0, col(tone, 1.0));
        }
        let (head, sub, sub_ink) = if running {
            let sub = if self.l.game_running { "The launcher comes back when the game ends." } else { "It was not started from here." };
            ("Game running".to_owned(), sub.to_owned(), ink(FG_SECONDARY))
        } else if let Some(doing) = doing {
            ("One moment".to_owned(), format!("{doing}."), ink(FG_SECONDARY))
        } else if let Some(trouble) = &self.l.trouble {
            ("Not ready yet".to_owned(), trouble.clone(), col(WARNING, 1.0))
        } else if let Some(step) = &step {
            (step.head.to_owned(), step.says.clone(), ink(FG_SECONDARY))
        } else {
            match &ready {
                Ok(_) if !self.l.paths.exe.is_file() => {
                    ("Step 3 of 3: press Play".to_owned(), if self.l.unsettled() { "RUM picks the best settings for your card. The first start takes 10 minutes or more." } else { "The first start takes 10 minutes or more. That is normal." }.to_owned(), ink(FG_SECONDARY))
                }
                Ok(_) => {
                    let fit = crate::fit::fit(&self.l);
                    let over = fit.as_ref().is_some_and(|f| f.verdict == crate::fit::Verdict::Over);
                    let preset = (0..crate::presets::PRESETS.len()).find(|&i| self.l.preset_in_use(i)).map_or("your own settings".to_owned(), |i| format!("preset {}", crate::presets::PRESETS[i].name));
                    let pro = crate::fit::too_much_pro(&self.l);
                    let over = over || pro.is_some();
                    let sub = if let Some(pro) = pro {
                        pro
                    } else if over || self.l.now(Item::Console) == "pro" {
                        format!("{}.", crate::fit::headline(&self.l, fit.as_ref()))
                    } else {
                        format!("Series {}, {preset}.", if self.l.series_s { 'S' } else { 'X' })
                    };
                    ("Ready to play".to_owned(), sub, if over { col(WARNING, 1.0) } else { ink(FG_SECONDARY) })
                }
                Err(e) => ("Not ready yet".to_owned(), crate::launcher::capital(e), col(WARNING, 1.0)),
            }
        };
        let tx = tile.right() + 18.0;

        // From the right: Play, then whose picture it plays with.
        let bh = 40.0;
        let by = r.center().y - bh * 0.5;
        let play_w = 16.0 + 14.0 + 8.0 + theme::measure(p, word, T_BASE, true) + 22.0;
        let play_r = Rect::from_min_size(pos2(r.right() - 24.0 - play_w, by), vec2(play_w, bh));
        let labels: Vec<String> = self.l.choices(Item::Console).map(|(_, all)| all.into_iter().map(|c| c.1).collect()).unwrap_or_default();
        let at = self.l.at(Item::Console).unwrap_or(0);
        let seg_r = Rect::from_min_max(pos2(play_r.left() - 14.0 - segments_width(p, &labels), r.center().y - 17.0), pos2(play_r.left() - 14.0, r.center().y + 17.0));
        // (Before the first start there is one thing to do.)
        if step.is_none() {
            p.rect_filled(seg_r, theme::LEAF, col(FIELD, 1.0));
            p.rect_stroke(seg_r, theme::LEAF, Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
            let mut x = seg_r.left() + 2.0;
            for (j, label) in labels.iter().enumerate() {
                let w = theme::measure(p, label, T_SM, false) + 22.0;
                let sr = Rect::from_min_size(pos2(x, seg_r.top() + 2.0), vec2(w, seg_r.height() - 4.0));
                x += w;
                let id = Id::unique(("play-as", j));
                let mut hot = 0.0;
                if let Some(resp) = self.hit(ui, (j != at).then_some(Target::Play(true)), sr, view, id, Sense::click()) {
                    let resp = if running { resp.on_hover_cursor(CursorIcon::NotAllowed) } else { resp.on_hover_cursor(CursorIcon::PointingHand) };
                    hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && j != at, 22.0);
                    if resp.clicked() && j != at && !running {
                        acts.push(Act::Choose(Item::Console, j));
                    }
                }
                if j == at {
                    p.rect_filled(sr, theme::LEAF, col(ACCENT, ACCENT_SOFT));
                    p.rect_stroke(sr, theme::LEAF, Stroke::new(1.0, col(ACCENT, 1.0)), StrokeKind::Inside);
                }
                let a = if j == at { FG } else { FG_SECONDARY + (FG - FG_SECONDARY) * hot };
                theme::text(p, sr.center().x, sr.center().y, Align::Center, label, T_SM, j == at, ink(a));
            }
        }
        let id = Id::unique("play");
        if let Some(resp) = self.hit(ui, Some(Target::Play(false)), play_r, view, id, Sense::click()) {
            let resp = resp.on_hover_cursor(if main_usable { CursorIcon::PointingHand } else { CursorIcon::NotAllowed });
            let hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && main_usable, 22.0);
            let ink = theme::play_face(p, play_r, hot, resp.is_pointer_button_down_on() && main_usable, main_usable);
            theme::play_mark(p, pos2(play_r.left() + 16.0 + 6.0, play_r.center().y), 12.0, ink);
            theme::text(p, play_r.left() + 16.0 + 14.0 + 8.0, play_r.center().y, Align::Min, word, T_BASE, true, ink);
            if resp.hovered() {
                let row = self.l.row(main);
                let text = if main_usable { row.about } else { format!("{}\n\n{}", row.about, row.effect) };
                self.want_tip(id.with("tip"), text, play_r, TIP_DELAY);
            }
            if resp.clicked() && main_usable {
                acts.push(Act::Activate(main));
            }
        }
        self.mark(p, Stop::Hero, vec![if step.is_some() { play_r } else { seg_r }, play_r], false);
        // (Why it cannot start may take more than a line.)
        let room = if step.is_some() { play_r.left() } else { seg_r.left() } - 20.0 - tx;
        let text = theme::wrapped_to(p, &sub, T_SM, sub_ink, room, 17.0, 4);
        let top = r.center().y - (text.size().y + 24.0) * 0.5;
        theme::text(p, tx, top + 10.0, Align::Min, &theme::fit(p, &head, T_LG, true, room), T_LG, true, white(FG));
        p.galley(pos2(tx, top + 24.0), text, sub_ink);
    }

    /// PLAY's presets: the strip that sets up for the card, and the tiles.
    fn cards(&self) -> [Card; 3] {
        let card = |title, line: &str, sub: &str, verb, act| Card { title, line: line.to_owned(), sub: sub.to_owned(), verb, tint: Tint::Secondary, act };
        let last = match self.l.runs.iter().find(|run| run.secs >= 60) {
            Some(run) => {
                let fps = || self.l.ran.get(&run.log)?.as_deref()?.split_once(" fps").map(|(fps, _)| format!("{fps} fps on average"));
                let sub = crate::more::end_said(run.code, "").or_else(fps).unwrap_or_else(|| crate::more::when_text(run.start));
                let mut of = card("Last session", &crate::more::duration_text(run.secs), &sub, "Tell us how it ran", Act::Link(TELL_AT));
                // (Lit once with each version, after a while of play: the only way in which anybody is asked.)
                if self.l.may_ask() {
                    of.tint = Tint::Primary;
                }
                of
            }
            None => card("First time here?", "See how it is set up", "A short video shows every step.", "Watch the video", Act::Web(SETUP_VIDEO)),
        };
        let saves = match self.l.copies.first() {
            Some(copy) => card("Your saves", &crate::more::when_text(copy.made), "The newest backup. The last 10 are kept.", "Back up now", Act::Activate(Item::BackupNow)),
            None if !self.l.runs.is_empty() => card("Your saves", "No backup yet", "A copy helps if something goes wrong.", "Back up now", Act::Activate(Item::BackupNow)),
            None => card("Need help?", "Ask on our Discord", "Other players and we answer there.", "Join our Discord", Act::Link(HELP_AT)),
        };
        let new = match self.l.newer_rum() {
            Some(newer) => card("What's new", &format!("RUM v{newer} is out"), &format!("You have {}.", self.l.release_name()), "Get it", Act::NewerRum),
            None => card("What's new", self.l.release_name(), self.l.whats_new(), "Read more", Act::Web(crate::extras::RUM)),
        };
        [last, saves, new]
    }

    fn cards_row(&mut self, ui: &mut Ui, p: &Painter, r: Rect, view: Rect, acts: &mut Vec<Act>) {
        let w = (r.width() - 2.0 * CARDS_GAP) / 3.0;
        let mut parts = Vec::new();
        for (k, card) in self.cards().into_iter().enumerate() {
            let cr = Rect::from_min_size(pos2(r.left() + k as f32 * (w + CARDS_GAP), r.top()), vec2(w, r.height()));
            theme::panel(p, cr, CUT_CARD, col(CARD, 0.42), BORDER * 0.7);
            let (x, room) = (cr.left() + 16.0, w - 32.0);
            theme::text(p, x, cr.top() + 20.0, Align::Min, &theme::fit(p, card.title, theme::T_XS, false, room), theme::T_XS, false, ink(FG_SECONDARY));
            theme::text(p, x, cr.top() + 41.0, Align::Min, &theme::fit(p, &card.line, T_BASE, true, room), T_BASE, true, white(FG));
            let sub = theme::wrapped_to(p, &card.sub, theme::T_XS, ink(FG_SECONDARY), room, 15.0, 2);
            p.galley(pos2(x, cr.top() + 56.0), sub, ink(FG_SECONDARY));
            let right = x + theme::measure(p, card.verb, T_SM, true) + 28.0;
            parts.push(self.button(ui, p, view, right, cr.bottom() - 30.0, card.verb, card.tint, true, None, Id::unique(("card", k)), |a| a.push(card.act), acts));
        }
        self.mark(p, Stop::Cards, parts, false);
    }

    fn picks(&mut self, ui: &mut Ui, p: &Painter, r: Rect, view: Rect, acts: &mut Vec<Act>) {
        // For who does not want to think about settings: the right ones for this card, for playing or for streaming, too.
        let strip = Rect::from_min_size(r.min, vec2(r.width(), CARD_H));
        theme::panel(p, strip, CUT_CARD, col(CARD, 0.56), BORDER * 0.7);
        let card = crate::fit::card(&self.l);
        let mut right = strip.right() - 14.0;
        let mut ways = Vec::new();
        for (stream, label) in [(true, "Playing and streaming"), (false, "Only playing")] {
            let tint = if crate::fit::is_for_card(&self.l, stream) { Tint::Primary } else { Tint::Secondary };
            let b = self.button(ui, p, view, right, strip.center().y, label, tint, card.is_some(), Some(Target::ForCard(stream)), Id::unique(("for-card", stream)), |a| a.push(Act::ForCard(stream)), acts);
            right = b.left() - 10.0;
            ways.insert(0, b);
        }
        self.mark(p, Stop::ForCard, ways, false);
        let (x, room) = (strip.left() + 16.0, right - 10.0 - strip.left() - 16.0);
        let line = card.as_ref().map_or("Your card is not known".to_owned(), |c| format!("Set up for your {}", c.0));
        theme::text(p, x, strip.center().y - 10.0, Align::Min, &theme::fit(p, &line, T_BASE, true, room), T_BASE, true, white(FG));
        theme::text(p, x, strip.center().y + 11.0, Align::Min, &theme::fit(p, "One click picks the best settings for your card.", theme::T_XS, false, room), theme::T_XS, false, ink(FG_SECONDARY));

        let on = TILES.iter().position(|&i| self.l.preset_in_use(i));
        let gap = 10.0;
        let n = TILES.len() + 1;
        let w = (r.width() - gap * (n - 1) as f32) / n as f32;
        let mut parts = Vec::new();
        for k in 0..n {
            let tr = Rect::from_min_size(pos2(r.left() + k as f32 * (w + gap), r.top() + CARD_H + 10.0), vec2(w, TILE_H));
            let preset = TILES.get(k).map(|&i| (i, &PRESETS[i]));
            // (The last: what is in use and no tile, a built-in preset such as the 8 GB card's, or a mix of the player's.)
            let other = (0..PRESETS.len()).find(|i| *i != crate::presets::PRO && !TILES.contains(i) && self.l.preset_in_use(*i)).map(|i| &PRESETS[i]);
            let (name, about) = preset.map(|(_, q)| q).map(|q| (q.name, q.about)).or(other.map(|q| (q.name, "Made for your card."))).unwrap_or(("Custom", "Your own mix."));
            // (The PS5 Pro is a console here, not a mix of the player's.)
            let lit = if preset.is_some() { on == Some(k) } else { on.is_none() && !self.l.preset_in_use(crate::presets::PRO) };
            let mut hot = 0.0;
            if let Some(resp) = self.hit(ui, preset.map(|(i, _)| Target::Tile(i)), tr, view, Id::unique(("tile", k)), Sense::click()) {
                if resp.hovered() {
                    self.told = Some((name.to_owned(), preset.map_or(about.to_owned(), |(i, _)| self.l.row(Item::Preset(i)).about)));
                }
                if let Some((i, _)) = preset {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    hot = self.anim.unit(ui.ctx(), Id::unique(("tile-h", k)), resp.hovered(), 22.0);
                    if resp.clicked() {
                        acts.push(Act::Activate(Item::Preset(i)));
                    }
                }
            }
            theme::panel(p, tr, CUT_CARD, col(CARD, 0.42), BORDER * 0.7);
            if lit || hot > 0.0 {
                theme::chamfer(p, tr, CUT_CARD, col(ACCENT, if lit { 0.14 } else { 0.05 * hot }), col(ACCENT, if lit { 1.0 } else { 0.55 * hot }));
            }
            theme::text(p, tr.left() + 12.0, tr.top() + 22.0, Align::Min, &theme::fit(p, name, T_BASE, true, w - 20.0), T_BASE, true, if lit { col(ACCENT, 1.0) } else { white(FG) });
            let line = theme::wrapped_to(p, &first_sentence(about), theme::T_XS, ink(FG_SECONDARY), w - 20.0, 14.0, 2);
            p.galley(pos2(tr.left() + 12.0, tr.top() + 38.0), line, ink(FG_SECONDARY));
            // Whether the card has room for it, before it is chosen.
            if let Some(fit) = preset.and_then(|(i, _)| crate::fit::fit_of(&self.l, i)) {
                use crate::fit::Verdict;
                let (says, tone) = match fit.verdict {
                    Verdict::Fits => ("Fits", SUCCESS),
                    Verdict::Tight => ("Just fits", ACCENT),
                    Verdict::Over => ("Too much", WARNING),
                };
                let y = tr.bottom() - 14.0;
                p.rect_filled(Rect::from_center_size(pos2(tr.left() + 16.0, y), vec2(7.0, 7.0)), CornerRadius::same(2), col(tone, 1.0));
                theme::text(p, tr.left() + 25.0, y, Align::Min, says, theme::T_XS, true, col(tone, 1.0));
            }
            if preset.is_some() {
                parts.push(tr);
            }
        }
        self.mark(p, Stop::Tiles, parts, false);
    }

    /// The column beside the settings: the card's memory by its parts, and what the setting under the pointer does.
    fn side(&mut self, ui: &mut Ui, p: &Painter, r: Rect, acts: &mut Vec<Act>) {
        let gb = |mb: i64| format!("{:.1}", mb as f64 / 1024.0);
        let pad = 16.0;
        let (x0, x1) = (r.left() + pad, r.right() - pad);
        let mut top = r.top();
        if let Some(fit) = crate::fit::fit(&self.l) {
            use crate::fit::{OFF, Verdict};
            let over = fit.verdict == Verdict::Over;
            let undo = !self.fit_were.is_empty();
            let last = self.l.last_card.as_ref().and_then(|c| c.1);
            let says = theme::wrapped(p, fit.says(), T_SM, if over { col(WARNING, 1.0) } else { ink(FG_SECONDARY) }, x1 - x0, 18.0);
            let note = theme::wrapped(p, if fit.ours { "An estimate from RUM's own flights and play." } else { "An estimate, after VODKA's measurements." }, theme::T_XS, ink(FG_TERTIARY), x1 - x0, 15.0);
            let buttons = if over || undo { 44.0 } else { 0.0 };
            let h = 66.0 + says.size().y + 10.0 + (fit.parts.len() + usize::from(last.is_some())) as f32 * 24.0 + 6.0 + note.size().y + buttons + 14.0;
            let card = Rect::from_min_size(r.min, vec2(r.width(), h));
            theme::panel(p, card, CUT_CARD, col(CARD, 0.56), BORDER * 0.7);
            let y = card.top() + 22.0;
            theme::text(p, x0, y, Align::Min, "VRAM", T_SM, true, white(FG));
            let of = theme::text(p, x1, y, Align::Max, &lang::of(&format!(" of {} GB", gb(fit.budget))), T_SM, false, ink(FG_SECONDARY));
            let tone = match fit.verdict {
                Verdict::Fits => SUCCESS,
                Verdict::Tight => ACCENT,
                Verdict::Over => WARNING,
            };
            theme::text(p, of.left(), y, Align::Max, &format!("{}\u{2013}{}", gb(fit.sum - OFF), gb(fit.sum + OFF)), T_SM, true, col(tone, 1.0));
            // The bar: each part in its colour, and a mark where the card is full.
            let bar = Rect::from_min_max(pos2(x0, y + 18.0), pos2(x1, y + 27.0));
            p.rect_filled(bar, CornerRadius::same(4), col(FIELD, 1.0));
            let all = (fit.budget as f32 * 1.12).max(fit.sum as f32);
            let colours = [ACCENT, theme::TEAL, SUCCESS, WARNING, theme::ACCENT_INK, theme::INK, SUCCESS];
            let mut x = bar.left();
            for (k, (_, mb)) in fit.parts.iter().enumerate() {
                let w = bar.width() * *mb as f32 / all;
                p.rect_filled(Rect::from_min_max(pos2(x, bar.top()), pos2((x + w - 1.0).max(x + 1.0), bar.bottom())), CornerRadius::ZERO, col(colours[k % colours.len()], 1.0));
                x += w;
            }
            let full = bar.left() + bar.width() * fit.budget as f32 / all;
            p.rect_filled(Rect::from_min_max(pos2(full - 1.5, bar.top() - 4.0), pos2(full + 1.5, bar.bottom() + 4.0)), CornerRadius::ZERO, white(FG));
            let mut y = bar.bottom() + 13.0;
            let tall = says.size().y;
            p.galley(pos2(x0, y), says, ink(FG_SECONDARY));
            y += tall + 10.0;
            let mut line = |name: &str, mb: i64, dot: Option<theme::Rgb>| {
                if let Some(c) = dot {
                    p.rect_filled(Rect::from_center_size(pos2(x0 + 4.5, y + 12.0), vec2(9.0, 9.0)), CornerRadius::same(3), col(c, 1.0));
                }
                theme::text(p, x0 + 18.0, y + 12.0, Align::Min, name, T_SM, false, ink(FG_SECONDARY));
                theme::text(p, x1, y + 12.0, Align::Max, &format!("{} GB", gb(mb)), T_SM, true, white(FG));
                y += 24.0;
            };
            for (k, (name, mb)) in fit.parts.iter().enumerate() {
                line(name, *mb, Some(colours[k % colours.len()]));
            }
            if let Some(mb) = last {
                line("Your last run, at most", mb as i64, None);
            }
            y += 6.0;
            let tall = note.size().y;
            p.galley(pos2(x0, y), note, ink(FG_TERTIARY));
            y += tall + 26.0;
            let mut right = x1;
            if undo {
                right = self.button(ui, p, r, right, y, "Undo", Tint::Secondary, true, Some(Target::Fit), Id::unique("fit-undo"), |a| a.push(Act::UndoFit), acts).left() - 10.0;
            }
            if over {
                self.button(ui, p, r, right, y, "Make it fit", Tint::Primary, true, Some(Target::Fit), Id::unique("fit-make"), |a| a.push(Act::MakeItFit), acts);
            }
            top = card.bottom() + 14.0;
        }
        // (Nothing until something is pointed at: the page's line stands in its banner.)
        let Some((name, about)) = self.told.clone() else { return };
        let head = theme::wrapped(p, &name, T_BASE, white(FG), x1 - x0, 20.0);
        let room = r.bottom() - top - 26.0 - head.size().y - 8.0;
        if room < 40.0 {
            return;
        }
        let text = theme::wrapped_to(p, &about, T_SM, ink(FG_SECONDARY), x1 - x0, 18.0, (room / 18.0) as usize);
        let card = Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), 26.0 + head.size().y + 8.0 + text.size().y));
        theme::panel(p, card, CUT_CARD, col(CARD, 0.56), BORDER * 0.7);
        let y = card.top() + 13.0 + head.size().y + 6.0;
        p.galley(pos2(x0, card.top() + 13.0), head, white(FG));
        p.galley(pos2(x0, y), text, ink(FG_SECONDARY));
    }

    /// A row: its name and line at the left, its control at the right, on a card.
    #[allow(clippy::too_many_arguments)]
    fn row(&mut self, ui: &mut Ui, p: &Painter, r: Rect, view: Rect, s: &Shown, now: f64, side: bool, acts: &mut Vec<Act>) {
        let ctx = ui.ctx().clone();
        let page = self.page;
        let line = s.line;
        let mid = r.center().y;
        let item = match line {
            Line::Item(it) => Some(it),
            _ => None,
        };
        let open = self.popup.as_ref().is_some_and(|pp| Some(pp.item) == item);
        let pointer_free = self.popup.is_none();

        // The row takes a right click (its default), a click on a switch's or a select's row.
        let row_resp = self.hit(ui, None, r, view, Id::unique(("row", page, line)), Sense::click());
        let row_over = row_resp.as_ref().is_some_and(|x| x.contains_pointer()) && pointer_free;
        let hot = self.anim.unit(&ctx, Id::unique(("row-h", page, line)), row_over || open, 22.0);
        theme::panel(p, r, CUT_CARD, col(CARD, 0.42), BORDER * 0.7);
        if hot > 0.0 {
            theme::chamfer(p, r, CUT_CARD, white(0.03 * hot), col(ACCENT, 0.55 * hot));
        }
        let warn_ink = col(WARNING, 1.0);

        // The value slides in from the side it changed to.
        let (vt, vdir) = match self.value_anim.get(&line) {
            Some((t, d)) => {
                let vt = ease_out(((now - t) / 0.2) as f32);
                if vt < 1.0 {
                    ctx.request_repaint();
                }
                (vt, *d)
            }
            None => (1.0, 0.0),
        };
        let vshift = (1.0 - vt) * 10.0 * vdir;

        // The control, from the right edge in.
        let right = r.right() - ROW_PAD;
        let mut left;
        let mut row_click: Option<Act> = None;
        // The row's controls for the keyboard, left to right, and whether Enter opens a list.
        let mut parts: Vec<Rect> = Vec::new();
        let mut list = false;
        match &s.kind {
            Kind::Switch { on } => {
                let sr = Rect::from_min_max(pos2(right - 44.0, mid - 12.0), pos2(right, mid + 12.0));
                let knob = self.anim.unit(&ctx, Id::unique(("knob", line)), *on, 18.0);
                if let Some(resp) = self.hit(ui, Some(Target::Row(line)), sr.expand(4.0), view, Id::unique(("switch", page, line)), Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        acts.push(Act::Step(item.unwrap(), 1));
                    }
                    if resp.secondary_clicked() && s.can_default {
                        acts.push(Act::Reset(item.unwrap()));
                    }
                }
                theme::switch(p, sr, knob, hot, s.warn);
                left = sr.left();
                row_click = item.map(|it| Act::Step(it, 1));
                if let Some(it @ Item::Mod(_)) = item {
                    let asking = self.l.confirm.is_some_and(|c| c.0 == it && c.1.elapsed().as_secs_f64() < crate::launcher_more::CONFIRM_FOR);
                    let (label, tint) = if asking { ("Click again", Tint::Danger) } else { ("Remove", Tint::Secondary) };
                    let br = self.button(ui, p, view, sr.left() - 14.0, mid, label, tint, true, Some(Target::Open(line)), Id::unique(("mod-out", page, line)), |a| a.push(Act::Activate(it)), acts);
                    parts.push(br);
                    left = br.left();
                }
                parts.push(sr);
            }
            Kind::Segments { labels, at } if segments_width(p, labels) <= SEG_MAX => {
                let ws: Vec<f32> = labels.iter().map(|l| theme::measure(p, l, T_SM, false) + 22.0).collect();
                let total: f32 = ws.iter().sum::<f32>() + 4.0;
                let box_r = Rect::from_min_max(pos2(right - total, mid - 15.0), pos2(right, mid + 15.0));
                p.rect_filled(box_r, theme::LEAF, col(FIELD, 1.0));
                p.rect_stroke(box_r, theme::LEAF, Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
                let mut xs = Vec::new();
                let mut x = box_r.left() + 2.0;
                for w in &ws {
                    xs.push(x);
                    x += w;
                }
                let sx = self.anim.follow(&ctx, Id::unique(("seg-x", line)), xs[*at], 22.0, 0.3);
                let sw = self.anim.follow(&ctx, Id::unique(("seg-w", line)), ws[*at], 22.0, 0.3);
                let pill = Rect::from_min_max(pos2(sx, box_r.top() + 2.0), pos2(sx + sw, box_r.bottom() - 2.0));
                let tone = if s.warn { WARNING } else { ACCENT };
                p.rect_filled(pill, theme::LEAF, col(tone, 1.0));
                p.rect_stroke(pill, theme::LEAF, Stroke::new(1.0, col(tone, ACCENT_EDGE)), StrokeKind::Inside);
                for (j, l) in labels.iter().enumerate() {
                    let sr = Rect::from_min_size(pos2(xs[j], box_r.top() + 2.0), vec2(ws[j], box_r.height() - 4.0));
                    let next = (*at + 1) % labels.len();
                    let target = if j == *at { Some(Target::Row(line)) } else if j == next { Some(Target::Next(line)) } else { None };
                    let id = Id::unique(("seg", page, line, j));
                    let mut seg_hot = 0.0;
                    if let Some(resp) = self.hit(ui, target, sr, view, id, Sense::click()) {
                        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        seg_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && j != *at, 22.0);
                        if resp.clicked() && j != *at {
                            acts.push(Act::Choose(item.unwrap(), j));
                        }
                        if resp.secondary_clicked() && s.can_default {
                            acts.push(Act::Reset(item.unwrap()));
                        }
                    }
                    let a = if j == *at { FG } else { FG_SECONDARY + (FG - FG_SECONDARY) * seg_hot };
                    let ink = if j == *at { col(theme::INK_ON_PRIMARY, 1.0) } else { ink(a) };
                    theme::text(p, sr.center().x, sr.center().y, Align::Center, l, T_SM, false, ink);
                }
                parts.push(box_r);
                left = box_r.left();
            }
            Kind::Slider { labels, at } => {
                let n = labels.len().max(2);
                let tw = 160.0;
                let track = Rect::from_min_max(pos2(right - tw - 7.0, mid - 2.0), pos2(right - 7.0, mid + 2.0));
                let stop_x = |j: f32| track.left() + track.width() * j / (n - 1) as f32;
                let id = Id::unique(("slider", page, line));
                let kx = self.anim.follow(&ctx, id.with("k"), *at as f32, 20.0, 0.002);
                let mut s_hot = 0.0;
                let mut dragging = false;
                let area = Rect::from_min_max(pos2(track.left() - 9.0, mid - 14.0), pos2(track.right() + 9.0, mid + 14.0));
                let knob_r = Rect::from_center_size(pos2(stop_x(*at as f32), mid), vec2(18.0, 18.0));
                self.hits.push((Target::Row(line), knob_r));
                let next = (*at + 1) % labels.len();
                self.hits.push((Target::Next(line), Rect::from_center_size(pos2(stop_x(next as f32), mid), vec2(10.0, 10.0))));
                if let Some(resp) = self.hit(ui, None, area, view, id, Sense::click_and_drag()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    s_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() || resp.dragged(), 22.0);
                    dragging = resp.dragged();
                    if resp.clicked() || resp.dragged() || resp.drag_started() {
                        if let Some(q) = resp.interact_pointer_pos() {
                            let f = ((q.x - track.left()) / track.width()).clamp(0.0, 1.0);
                            let j = (f * (n - 1) as f32).round() as usize;
                            if j != *at && j < labels.len() {
                                acts.push(Act::Choose(item.unwrap(), j));
                            }
                        }
                    }
                    if resp.secondary_clicked() && s.can_default {
                        acts.push(Act::Reset(item.unwrap()));
                    }
                }
                let accent = if s.warn { WARNING } else { ACCENT };
                p.rect_filled(track, CornerRadius::ZERO, white(BORDER_HEAVY));
                let kxp = stop_x(kx);
                let fill = Rect::from_min_max(track.min, pos2(kxp, track.bottom()));
                if s.warn {
                    p.rect_filled(fill, CornerRadius::ZERO, col(accent, 1.0));
                } else {
                    theme::accent_fill(p, fill, 0.0, 1.0);
                }
                for j in 0..labels.len() {
                    let x = stop_x(j as f32);
                    let on = x <= kxp + 0.5;
                    let tick = Rect::from_center_size(pos2(x, mid), vec2(3.0, 3.0));
                    p.rect_filled(tick, CornerRadius::ZERO, if on { col(SURFACE, 0.55) } else { white(0.30) });
                }
                // The knob: a square of the accent (Kelvaroq's 16), ringed in the ground so it stands off the fill.
                let ks = 14.0 + 2.0 * s_hot + if dragging { 1.0 } else { 0.0 };
                if s_hot > 0.0 {
                    p.rect_filled(Rect::from_center_size(pos2(kxp, mid), vec2(ks + 10.0 * s_hot, ks + 10.0 * s_hot)), CornerRadius::ZERO, col(accent, 0.16 * s_hot));
                }
                let knob = Rect::from_center_size(pos2(kxp, mid), vec2(ks, ks));
                p.rect_filled(knob, theme::LEAF, col(accent, 1.0));
                p.rect_stroke(knob, theme::LEAF, Stroke::new(2.0, col(SURFACE, 1.0)), StrokeKind::Inside);
                let v = &labels[*at];
                let vw = theme::measure_mono(p, v, T_XS);
                let vx = track.left() - 18.0;
                let ink = if s.warn { warn_ink } else { ink(FG_SECONDARY).gamma_multiply(0.4 + 0.6 * vt) };
                theme::mono_text(p, vx + vshift, mid, Align::Max, v, T_XS, ink);
                parts.push(area);
                left = vx - vw;
            }
            Kind::Rate { at } => {
                // Default | Uncapped | a box that takes any number: a click types it; Enter or a click elsewhere sets
                // it, Escape leaves it.
                let it = item.unwrap();
                let labels = ["Default", "Uncapped"];
                let mut ws: Vec<f32> = labels.iter().map(|l| theme::measure(p, l, T_SM, false) + 22.0).collect();
                ws.push(92.0);
                let total: f32 = ws.iter().sum::<f32>() + 4.0;
                let box_r = Rect::from_min_max(pos2(right - total, mid - 15.0), pos2(right, mid + 15.0));
                p.rect_filled(box_r, theme::LEAF, col(FIELD, 1.0));
                p.rect_stroke(box_r, theme::LEAF, Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
                let xs = [box_r.left() + 2.0, box_r.left() + 2.0 + ws[0], box_r.left() + 2.0 + ws[0] + ws[1]];
                let typing = self.typing.as_ref().is_some_and(|t| t.0 == it);
                let lit = if typing { 2 } else { *at };
                let sx = self.anim.follow(&ctx, Id::unique(("seg-x", line)), xs[lit], 22.0, 0.3);
                let sw = self.anim.follow(&ctx, Id::unique(("seg-w", line)), ws[lit], 22.0, 0.3);
                let pill = Rect::from_min_max(pos2(sx, box_r.top() + 2.0), pos2(sx + sw, box_r.bottom() - 2.0));
                let tone = if s.warn { WARNING } else { ACCENT };
                p.rect_filled(pill, theme::LEAF, col(tone, if typing { ACCENT_SOFT } else { 1.0 }));
                p.rect_stroke(pill, theme::LEAF, Stroke::new(1.0, col(tone, if typing { 1.0 } else { ACCENT_EDGE })), StrokeKind::Inside);
                for (j, l) in labels.iter().enumerate() {
                    let sr = Rect::from_min_size(pos2(xs[j], box_r.top() + 2.0), vec2(ws[j], box_r.height() - 4.0));
                    let id = Id::unique(("rate", page, line, j));
                    let mut seg_hot = 0.0;
                    let target = if j == *at { Target::Row(line) } else { Target::Next(line) };
                    // (from a number, the next is Default)
                    let target = (*at < 2 || j == 0).then_some(target);
                    if let Some(resp) = self.hit(ui, target, sr, view, id, Sense::click()) {
                        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        seg_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && j != lit, 22.0);
                        if resp.clicked() && j != *at {
                            acts.push(Act::Choose(it, j));
                        }
                    }
                    let a = if j == lit { FG } else { FG_SECONDARY + (FG - FG_SECONDARY) * seg_hot };
                    theme::text(p, sr.center().x, sr.center().y, Align::Center, l, T_SM, false, if j == lit { col(theme::INK_ON_PRIMARY, 1.0) } else { ink(a) });
                }
                let nr = Rect::from_min_size(pos2(xs[2], box_r.top() + 2.0), vec2(ws[2], box_r.height() - 4.0));
                if typing {
                    theme::text(p, nr.right() - 10.0, mid, Align::Max, "fps", T_SM, false, ink(FG_TERTIARY));
                    let unit_w = theme::measure(p, "fps", T_SM, false) + 10.0 + 4.0;
                    let (_, mut buf, focused) = self.typing.take().unwrap();
                    let old = ui.visuals().clone();
                    {
                        let v = ui.visuals_mut();
                        v.selection.bg_fill = col(ACCENT, 0.35);
                        v.selection.stroke = Stroke::new(1.0, white(FG));
                        v.text_cursor.stroke = Stroke::new(1.5, white(FG));
                        v.extreme_bg_color = Color32::TRANSPARENT;
                    }
                    let edit = egui::TextEdit::singleline(&mut buf)
                        .frame(egui::Frame::NONE)
                        .font(theme::font(T_SM, true))
                        .text_color(white(FG))
                        .align(egui::Align2::CENTER_CENTER)
                        .char_limit(4);
                    let er = Rect::from_min_max(pos2(nr.left() + 8.0, nr.top() + 1.0), pos2(nr.right() - unit_w, nr.bottom() - 1.0));
                    let out = ui.scope_builder(egui::UiBuilder::new().max_rect(er), |ui| edit.desired_width(er.width()).min_size(er.size()).show(ui)).inner;
                    *ui.visuals_mut() = old;
                    let resp = out.response;
                    // Digits only.
                    buf.retain(|c| c.is_ascii_digit());
                    if !focused {
                        resp.request_focus();
                        // All of it chosen, so what is typed replaces it.
                        let mut st = out.state;
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(buf.chars().count()))));
                        st.store(ui.ctx(), resp.id);
                    }
                    match self.typing_done.take().or_else(|| (focused && resp.lost_focus()).then_some(true)) {
                        Some(true) => acts.push(Act::Rate(it, buf)),
                        Some(false) => {}
                        None => self.typing = Some((it, buf, true)),
                    }
                } else {
                    let id = Id::unique(("rate", page, line, 2));
                    let mut n_hot = 0.0;
                    if let Some(resp) = self.hit(ui, Some(Target::Type), nr, view, id, Sense::click()) {
                        let resp = resp.on_hover_cursor(CursorIcon::Text);
                        n_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered(), 22.0);
                        if resp.hovered() {
                            self.want_tip(id.with("tip"), format!("Click to type any frame rate, 1 to {}.", crate::game::FPS_MAX), nr, TIP_DELAY);
                        }
                        if resp.clicked() {
                            acts.push(Act::TypeRate(it));
                        }
                    }
                    let (text, a) = if *at == 2 { (s.value.as_str(), FG) } else { ("Type\u{2026}", FG_SECONDARY + (FG - FG_SECONDARY) * n_hot) };
                    theme::text(p, nr.center().x, mid, Align::Center, text, T_SM, false, if *at == 2 { col(theme::INK_ON_PRIMARY, 1.0) } else { ink(a) });
                }
                parts.push(box_r);
                left = box_r.left();
            }
            Kind::Info => {
                let v = theme::text(p, right, mid, Align::Max, &s.value, T_SM, false, if s.sub_tone == Tone::Fixed { warn_ink } else { ink(FG_SECONDARY) });
                parts.push(v);
                left = v.left();
            }
            Kind::Segments { .. } | Kind::Dropdown => {
                // A select: the value and a chevron; it opens the menu.
                let text_w = theme::measure(p, &s.value, T_SM, false);
                let w = (text_w + 12.0 + 10.0 + 14.0 + 10.0).clamp(120.0, 280.0);
                let tr = Rect::from_min_max(pos2(right - w, mid - 16.0), pos2(right, mid + 16.0));
                let id = Id::unique(("select", page, line));
                // A field: its edge strong, stronger under the pointer, the lighter mint while its menu is open.
                p.rect_filled(tr, theme::LEAF, col(FIELD, 1.0));
                let mut t_hot = 0.0;
                if let Some(resp) = self.hit(ui, Some(Target::Row(line)), tr, view, id, Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    t_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() || open, 22.0);
                    p.rect_filled(tr, theme::LEAF, white(HOVER * t_hot));
                    if resp.clicked() {
                        acts.push(Act::OpenList(item.unwrap(), tr));
                    }
                    if resp.secondary_clicked() && s.can_default {
                        acts.push(Act::Reset(item.unwrap()));
                    }
                }
                let ring = if open { col(ACCENT_INK, 1.0) } else if s.warn { col(WARNING, 0.5) } else { white(BORDER_HEAVY + (BORDER_HOT - BORDER_HEAVY) * t_hot) };
                p.rect_stroke(tr, theme::LEAF, Stroke::new(1.0, ring), StrokeKind::Inside);
                let v = theme::fit(p, &s.value, T_SM, false, w - 12.0 - 34.0);
                let ink = if s.warn { warn_ink } else { ink(FG).gamma_multiply(0.4 + 0.6 * vt) };
                let tp = p.with_clip_rect(tr.shrink(1.0).intersect(p.clip_rect()));
                theme::text(&tp, tr.left() + 12.0 + vshift, mid, Align::Min, &v, T_SM, false, ink);
                theme::glyph(p, Glyph::ChevronDown, pos2(tr.right() - 17.0, mid + 0.5), 12.0, col(ACCENT, 0.8 + 0.2 * hot), self.icons);
                parts.push(tr);
                list = true;
                left = tr.left();
                row_click = item.map(|it| Act::OpenList(it, tr));
            }
            Kind::Action { verb } => {
                let asking = line == Line::ResetAll && self.confirm.is_some_and(|c| c.0 == "all");
                // The preset whose settings all stand says so.
                let loaded = matches!(line, Line::Item(Item::Preset(i)) if self.l.preset_in_use(i));
                let label = if asking { "Click again to reset" } else if loaded { "In use" } else { verb };
                let tint = if line == Line::ResetAll { Tint::Danger } else if loaded { Tint::Ghost } else { Tint::Secondary };
                let br = self.button(ui, p, view, right, mid, label, tint, true, Some(Target::Row(line)), Id::unique(("btn", page, line)), |a| {
                    a.push(match line {
                        Line::ResetAll => Act::ResetAll,
                        Line::Item(it) => Act::Activate(it),
                    })
                }, acts);
                parts.push(br);
                left = br.left();
                if !s.value.is_empty() {
                    let vx = br.left() - 14.0;
                    let v = theme::fit(p, &s.value, T_SM, false, 200.0);
                    let vr = theme::text(p, vx, mid, Align::Max, &v, T_SM, false, if s.warn { warn_ink } else { ink(FG_TERTIARY + 0.1) });
                    left = vr.left();
                }
            }
            Kind::Folder { i, word } => {
                // Open (a ghost icon button), Browse, then Default | Folder.
                let i = *i;
                let or = Rect::from_min_max(pos2(right - 32.0, mid - 16.0), pos2(right, mid + 16.0));
                let oid = Id::unique(("open", page, line));
                if let Some(resp) = self.hit(ui, Some(Target::Open(line)), or, view, oid, Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    let o_hot = self.anim.unit(&ctx, oid.with("h"), resp.hovered(), 22.0);
                    let ink = theme::button_face(p, or, Tint::Ghost, o_hot, resp.is_pointer_button_down_on(), true);
                    theme::glyph(p, Glyph::FolderOpen, or.center(), 15.0, ink, self.icons);
                    if resp.clicked() {
                        acts.push(Act::OpenFolder(i));
                    }
                    if resp.hovered() {
                        self.want_tip(oid.with("tip"), "Open the folder in Explorer".into(), or, 0.4);
                    }
                }
                let br = self.button(ui, p, view, or.left() - 6.0, mid, "Browse", Tint::Secondary, true, Some(Target::Row(line)), Id::unique(("btn", page, line)), |a| {
                    a.push(Act::Activate(Item::Folder(i)))
                }, acts);
                let labels = ["Default", "Folder"];
                let ws: Vec<f32> = labels.iter().map(|l| theme::measure(p, l, T_SM, false) + 20.0).collect();
                let total = ws[0] + ws[1] + 4.0;
                let box_r = Rect::from_min_max(pos2(br.left() - 10.0 - total, mid - 15.0), pos2(br.left() - 10.0, mid + 15.0));
                p.rect_filled(box_r, theme::LEAF, col(FIELD, 1.0));
                p.rect_stroke(box_r, theme::LEAF, Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
                let at = if *word { 0 } else { 1 };
                let xs = [box_r.left() + 2.0, box_r.left() + 2.0 + ws[0]];
                let sx = self.anim.follow(&ctx, Id::unique(("seg-x", line)), xs[at], 22.0, 0.3);
                let sw = self.anim.follow(&ctx, Id::unique(("seg-w", line)), ws[at], 22.0, 0.3);
                let pill = Rect::from_min_max(pos2(sx, box_r.top() + 2.0), pos2(sx + sw, box_r.bottom() - 2.0));
                p.rect_filled(pill, theme::LEAF, col(ACCENT, 1.0));
                p.rect_stroke(pill, theme::LEAF, Stroke::new(1.0, col(ACCENT, ACCENT_EDGE)), StrokeKind::Inside);
                for j in 0..2 {
                    let sr = Rect::from_min_size(pos2(xs[j], box_r.top() + 2.0), vec2(ws[j], box_r.height() - 4.0));
                    let id = Id::unique(("fseg", page, line, j));
                    let mut seg_hot = 0.0;
                    if let Some(resp) = self.hit(ui, if j != at { Some(Target::Next(line)) } else { None }, sr, view, id, Sense::click()) {
                        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        seg_hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && j != at, 22.0);
                        if resp.clicked() && j != at {
                            acts.push(Act::FolderMode(i, j == 1));
                        }
                        if resp.secondary_clicked() && s.can_default {
                            acts.push(Act::Reset(Item::Folder(i)));
                        }
                    }
                    let a = if j == at { FG } else { FG_SECONDARY + (FG - FG_SECONDARY) * seg_hot };
                    theme::text(p, sr.center().x, sr.center().y, Align::Center, labels[j], T_SM, false, if j == at { col(theme::INK_ON_PRIMARY, 1.0) } else { ink(a) });
                }
                parts.push(box_r);
                parts.push(br);
                parts.push(or);
                left = box_r.left();
            }
        }
        self.mark(p, Stop::Row(line), parts, list);

        // Undo: a ghost button that shows on a changed row under the pointer.
        if s.can_default {
            let ur = Rect::from_min_max(pos2(left - 10.0 - 28.0, mid - 14.0), pos2(left - 10.0, mid + 14.0));
            let uid = Id::unique(("undo", page, line));
            let show = self.anim.unit(&ctx, uid.with("show"), row_over, 22.0);
            if show > 0.01 {
                if let Some(resp) = self.hit(ui, None, ur, view, uid, Sense::click()) {
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    let u_hot = self.anim.unit(&ctx, uid.with("h"), resp.hovered(), 22.0);
                    let mut up = p.clone();
                    up.multiply_opacity(show);
                    let ink = theme::button_face(&up, ur, Tint::Ghost, u_hot, resp.is_pointer_button_down_on(), true);
                    theme::glyph(&up, Glyph::Undo, ur.center(), 14.0, ink, self.icons);
                    if resp.clicked() {
                        if let Some(it) = item {
                            acts.push(Act::Reset(it));
                        }
                    }
                    if resp.hovered() {
                        self.want_tip(uid.with("tip"), "Back to the default (or right-click the row)".into(), ur, 0.35);
                    }
                }
            }
            left = left.min(ur.left());
        }

        // The row's own click and right click.
        if let Some(resp) = &row_resp {
            if row_click.is_some() && resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                acts.extend(row_click);
            }
            if resp.secondary_clicked() && s.can_default {
                if let Some(it) = item {
                    acts.push(Act::Reset(it));
                }
            }
        }

        // The name (with Next start after it) and its line.
        let mut lx = r.left() + ROW_PAD;
        if let Some(Item::Link(n)) = item {
            theme::link_mark(p, Rect::from_center_size(pos2(lx + 15.0, mid), vec2(30.0, 30.0)), usize::from(n), Color32::WHITE);
            lx += 46.0;
        }
        let room = left - 20.0 - lx;
        let name_y = mid - 9.0;
        // (What is searched for is marked in it.)
        if !self.search.is_empty() {
            let label = lang::of(&s.label);
            let low = label.to_lowercase();
            for word in self.search.to_lowercase().split_whitespace() {
                if let Some(at) = low.find(word).filter(|_| low.len() == label.len()) {
                    let x = |to: usize| lx + theme::measure(p, label.get(..to).unwrap_or(&label), T_BASE, true).min(room);
                    p.rect_filled(Rect::from_min_max(pos2(x(at) - 1.0, name_y - 9.0), pos2(x(at + word.len()) + 1.0, name_y + 9.0)), CornerRadius::same(3), col(ACCENT, 0.30));
                }
            }
        }
        let lw = theme::fade_text(p, lx, name_y, &s.label, T_BASE, true, ink(FG), room);
        if s.later {
            // A badge.
            let tw = theme::measure(p, "Next start", theme::T_XS, false);
            let br = Rect::from_min_size(pos2(lx + lw + 8.0, name_y - 9.0), vec2(tw + 14.0, 18.0));
            if br.right() < left - 12.0 {
                p.rect_filled(br, theme::LEAF, col(WARNING, STATUS_SOFT));
                theme::text(p, br.center().x, br.center().y, Align::Center, "Next start", theme::T_XS, false, col(WARNING, 1.0));
            }
        }
        let sub_ink = match s.sub_tone {
            Tone::Fixed => col(WARNING, 0.95),
            Tone::Now => col(SUCCESS, 0.95),
            _ => ink(FG_TERTIARY),
        };
        theme::fade_text(p, lx, mid + 11.0, &s.sub, T_SM, false, sub_ink, room);
        // Resting on the name shows the help.
        let info = Rect::from_min_max(pos2(r.left(), r.top()), pos2(left - 12.0, r.bottom()));
        self.hits.push((Target::Info(line), Rect::from_min_max(pos2(lx, r.top() + 8.0), pos2(lx + lw.max(20.0), mid))));
        let on_keys = self.kb_show && matches!(self.kb, Some(Focus::Page(at, _)) if at == Stop::Row(line));
        if side {
            // (In the column beside it, at once.)
            if (row_over || on_keys) && !s.about.is_empty() {
                self.told = Some((s.label.clone(), s.about.clone()));
            }
        } else if let Some(q) = ctx.input(|i| i.pointer.hover_pos()) {
            if info.intersect(view).contains(q) && pointer_free && !s.about.is_empty() {
                let anchor = Rect::from_min_max(pos2(lx - 8.0, r.top()), pos2(info.right(), r.bottom() - 4.0));
                self.want_tip(Id::unique(("about", page, line)), s.about.clone(), anchor, TIP_DELAY);
            }
        }
    }

    /// A button with `label`, its right edge at `right`, its middle at `mid` (32 high in a row). Its box.
    #[allow(clippy::too_many_arguments)]
    fn button(
        &mut self,
        ui: &mut Ui,
        p: &Painter,
        view: Rect,
        right: f32,
        mid: f32,
        label: &str,
        tint: Tint,
        enabled: bool,
        target: Option<Target>,
        id: Id,
        on_click: impl FnOnce(&mut Vec<Act>),
        acts: &mut Vec<Act>,
    ) -> Rect {
        let ctx = ui.ctx().clone();
        let w = theme::measure(p, label, T_SM, true) + 28.0;
        let r = Rect::from_min_max(pos2(right - w, mid - 16.0), pos2(right, mid + 16.0));
        let mut hot = 0.0;
        let mut down = false;
        if let Some(resp) = self.hit(ui, target, r, view, id, Sense::click()) {
            let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
            hot = self.anim.unit(&ctx, id.with("h"), resp.hovered() && enabled, 22.0);
            down = resp.is_pointer_button_down_on() && enabled;
            if resp.clicked() && enabled {
                on_click(acts);
            }
        }
        let ink = theme::button_face(p, r, tint, hot, down, enabled);
        theme::text(p, r.center().x, r.center().y, Align::Center, label, T_SM, true, ink);
        r
    }

    // ---- the menu of a select's values (`DropdownMenu`, `DropdownItem`, `DropdownTitle`) ---------------------------

    fn popup_ui(&mut self, ctx: &egui::Context, acts: &mut Vec<Act>, now: f64) {
        let Some(pop) = &self.popup else { return };
        let (item, anchor, opened, hl) = (pop.item, pop.anchor, pop.opened, pop.hl);
        let kb_a = self.kb_a;
        let row = self.l.row(item);
        let Control::Choice { values, at, default_at, .. } = row.control else {
            self.popup = None;
            return;
        };
        let t = ease_out(((now - opened) / 0.16) as f32);
        if t < 1.0 {
            ctx.request_repaint();
        }
        let n = values.len();
        let pad = 4.0;
        let title_h = 26.0;
        let mp = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::unique("measure")));
        let widest = values.iter().map(|v| theme::measure(&mp, &v.1, T_SM, false)).fold(0.0, f32::max);
        let def_w = theme::measure(&mp, "Default", T_SM, false);
        let w = (2.0 * pad + 8.0 + widest + 10.0 + def_w + 12.0 + 16.0 + 8.0).clamp(anchor.width().max(220.0), 380.0);
        let list_h = n as f32 * MENU_ITEM;
        let vis_h = list_h.min(MENU_MAX_H - title_h - 2.0 * pad);
        let h = 2.0 * pad + title_h + vis_h;
        let screen = ctx.content_rect();
        let (y, from) = if anchor.bottom() + 4.0 + h <= screen.bottom() - 8.0 {
            (anchor.bottom() + 4.0, -1.0)
        } else {
            ((anchor.top() - 4.0 - h).max(screen.top() + 8.0), 1.0)
        };
        let x = (anchor.right() - w).max(screen.left() + 8.0);
        let rect = Rect::from_min_size(pos2(x, y + (1.0 - t) * 6.0 * from), vec2(w, h));
        if let Some(pp) = &mut self.popup {
            pp.rect = rect;
        }
        let mut chosen = None;
        let mut reset = false;
        let mut hits = Vec::new();
        let icons = self.icons;
        egui::Area::new(Id::unique("choice-menu")).order(Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(rect.size(), Sense::click());
            let mut p = ui.painter().clone();
            p.multiply_opacity(t);
            theme::shadow(&p, r, 8.0, 24.0, 0.45);
            theme::panel(&p, r, 0.0, col(MENU, 0.97), BORDER_HEAVY);
            // The title: the row's name.
            theme::text(&p, r.left() + pad + 8.0, r.top() + pad + title_h * 0.5, Align::Min, &row.label, T_SM, false, ink(FG_TERTIARY));
            let inner = Rect::from_min_max(pos2(r.left() + pad, r.top() + pad + title_h), pos2(r.right() - pad, r.bottom() - pad));
            let max_scroll = (list_h - vis_h).max(0.0);
            let ptr = ui.ctx().input(|i| i.pointer.hover_pos());
            if ptr.is_some_and(|q| r.contains(q)) {
                let d = wheel_points(ui.ctx());
                if let Some(pp) = &mut self.popup {
                    pp.scroll = (pp.scroll - d).clamp(0.0, max_scroll);
                }
            }
            let want = self.popup.as_ref().map_or(0.0, |pp| pp.scroll);
            let scroll = self.anim.follow(ui.ctx(), Id::unique("popup-scroll"), want, 18.0, 0.3);
            let lp = p.with_clip_rect(inner);
            let right = inner.right() - if max_scroll > 0.0 { 6.0 } else { 0.0 };
            for j in 0..n {
                let ey = inner.top() + j as f32 * MENU_ITEM - scroll;
                let er = Rect::from_min_max(pos2(inner.left(), ey), pos2(right, ey + MENU_ITEM));
                let vis = er.intersect(inner);
                if vis.height() < 2.0 {
                    continue;
                }
                let id = Id::unique(("entry", item, j));
                let resp = ui.interact(vis, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                hits.push((Target::Entry(j), vis));
                let hot = self.anim.unit(ui.ctx(), id.with("h"), resp.hovered(), 26.0);
                let hot = if hl == Some(j) { hot.max(kb_a) } else { hot };
                if j == at {
                    lp.rect_filled(er, theme::LEAF, col(ACCENT, ACCENT_SOFT));
                    lp.rect_filled(Rect::from_min_max(er.min, pos2(er.left() + 2.0, er.bottom())), CornerRadius::ZERO, col(ACCENT, 1.0));
                }
                if hot > 0.0 {
                    lp.rect_filled(er, theme::LEAF, white(HOVER * hot));
                }
                if hl == Some(j) {
                    theme::focus_ring(&lp, er.shrink(4.0), kb_a);
                }
                if resp.clicked() {
                    chosen = Some(j);
                }
                if resp.secondary_clicked() {
                    reset = true;
                }
                let mid = er.center().y;
                let label = theme::fit(&lp, &values[j].1, T_SM, false, er.width() - 16.0 - def_w - 40.0);
                let lr = theme::text(&lp, er.left() + 10.0, mid, Align::Min, &label, T_SM, false, ink(FG));
                if Some(j) == default_at && !values[j].1.to_lowercase().starts_with("default") {
                    theme::text(&lp, lr.right() + 8.0, mid, Align::Min, "Default", T_SM, false, ink(FG_TERTIARY));
                }
                if j == at {
                    theme::glyph(&lp, Glyph::Check, pos2(er.right() - 15.0, mid), 13.0, col(ACCENT, 1.0), icons);
                }
            }
            if max_scroll > 0.0 {
                let th = (inner.height() * vis_h / list_h).max(24.0);
                let ty = inner.top() + (inner.height() - th) * (scroll / max_scroll);
                p.rect_filled(Rect::from_min_max(pos2(r.right() - 7.0, ty), pos2(r.right() - 3.0, ty + th)), CornerRadius::ZERO, white(0.18));
            }
        });
        self.hits.extend(hits);
        if let Some(j) = chosen {
            acts.push(Act::Choose(item, j));
            return;
        }
        if reset {
            acts.push(Act::Reset(item));
            acts.push(Act::ClosePopup);
            return;
        }
        // A press anywhere else closes it.
        let (pressed, ptr) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
        if let Some(q) = ptr {
            if pressed && !rect.contains(q) && !anchor.contains(q) && now > opened + 0.05 {
                acts.push(Act::ClosePopup);
            }
        }
    }

    // ---- the tooltip ----------------------------------------------------------------------------------------------

    fn tooltip(&mut self, ctx: &egui::Context, now: f64) {
        let pressed = ctx.input(|i| i.pointer.any_down());
        match self.tip_want.take() {
            Some((id, text, anchor, delay)) if !pressed => {
                let keep = self.tip.as_ref().is_some_and(|t| t.id == id);
                if keep {
                    if let Some(t) = &mut self.tip {
                        t.text = text;
                        t.anchor = anchor;
                    }
                } else {
                    self.tip = Some(Tip { id, text, anchor, since: now, delay });
                }
            }
            _ => self.tip = None,
        }
        let Some(tip) = &self.tip else { return };
        let shown_at = tip.since + tip.delay;
        if now < shown_at {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(shown_at - now + 0.01));
            return;
        }
        let a = ease_out(((now - shown_at) / 0.14) as f32);
        if a < 1.0 {
            ctx.request_repaint();
        }
        let mp = ctx.layer_painter(egui::LayerId::new(Order::Tooltip, Id::unique("tip")));
        let max_w = 380.0;
        let g = theme::wrapped(&mp, &tip.text, T_SM, ink(FG), max_w, 18.0);
        let size = g.size() + vec2(16.0, 10.0);
        let screen = ctx.content_rect();
        let mut pos = pos2(tip.anchor.left(), tip.anchor.bottom() + 4.0);
        if pos.y + size.y > screen.bottom() - 8.0 {
            pos.y = tip.anchor.top() - 4.0 - size.y;
        }
        pos.x = pos.x.min(screen.right() - 8.0 - size.x).max(screen.left() + 8.0);
        pos.y += (1.0 - a) * 3.0;
        let r = Rect::from_min_size(pos, size);
        let mut p = mp.clone();
        p.multiply_opacity(a);
        theme::shadow(&p, r, 4.0, 12.0, 0.35);
        theme::panel(&p, r, 0.0, col(MENU, 0.97), BORDER_HEAVY);
        p.galley(r.min + vec2(8.0, 5.0), g, ink(FG));
    }

    // ---- the toast: what happened last (a note of the launcher's) -----------------------------------------------

    fn toast(&mut self, ctx: &egui::Context, now: f64) {
        let Some((text, tone, at)) = &self.l.note else { return };
        let age = at.elapsed().as_secs_f64();
        if age >= TOAST_TIME {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((TOAST_TIME - age).min(0.05).max(0.016)));
        let _ = now;
        let a_in = ease_out((age / 0.22) as f32);
        let a_out = ((TOAST_TIME - age) / 0.3).clamp(0.0, 1.0) as f32;
        let a = a_in * a_out;
        let m = self.main_rect;
        let p0 = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::unique("toast")));
        let room = (m.width() - 80.0).min(560.0);
        let text = theme::fit(&p0, text, T_SM, false, room - 44.0);
        let w = theme::measure(&p0, &text, T_SM, false) + 44.0 + 16.0;
        let h = 40.0;
        let r = Rect::from_min_size(pos2((m.center().x - w * 0.5).round(), m.bottom() - 24.0 - h + (1.0 - a_in) * 12.0), vec2(w, h));
        let mut p = p0.clone();
        p.multiply_opacity(a);
        theme::shadow(&p, r, 10.0, 32.0, 0.40);
        theme::panel(&p, r, CUT_TOAST, col(MENU, 0.97), BORDER_HEAVY);
        let (glyph, tint) = match tone {
            Tone::Fixed => (Glyph::Warning, col(WARNING, 1.0)),
            Tone::Now => (Glyph::Check, col(SUCCESS, 1.0)),
            Tone::Later => (Glyph::Info, col(WARNING, 0.9)),
            Tone::Dim => (Glyph::Info, ink(FG_SECONDARY)),
        };
        p.rect_filled(Rect::from_min_max(r.min, pos2(r.left() + 3.0, r.bottom())), CornerRadius::ZERO, tint);
        theme::glyph(&p, glyph, pos2(r.left() + 22.0, r.center().y), 14.0, tint, self.icons);
        theme::text(&p, r.left() + 38.0, r.center().y, Align::Min, &text, T_SM, false, ink(FG));
    }

    // ---- pictures ---------------------------------------------------------------------------------------------

    fn shots_step(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let Some(shots) = &mut self.shots else { return };
        ctx.request_repaint();
        match shots.phase {
            Phase::Start => {
                let step = &mut shots.steps[shots.at];
                let page = step.page;
                let mut frames: VecDeque<Vec<Input>> = std::mem::take(&mut step.frames).into();
                frames.push_front(vec![Input::Gone]);
                self.inject = frames;
                shots.phase = Phase::Delay(now + 0.5);
                if let Some(p) = page {
                    self.popup = None;
                    self.set_page(p, now);
                }
            }
            Phase::Delay(until) => {
                if now >= until {
                    shots.phase = Phase::Input;
                }
            }
            Phase::Input => {
                if self.inject.is_empty() {
                    // (`RUM_SETTLE`: another moment, to see a motion on its way.)
                    shots.phase = Phase::Settle(now + std::env::var("RUM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0));
                }
            }
            Phase::Settle(until) => {
                if now >= until {
                    let tx = shots.tx.clone();
                    let c = ctx.clone();
                    ctx.request_screenshot(move |img| {
                        let _ = tx.send(img);
                        c.request_repaint();
                    });
                    shots.phase = Phase::Wait(now);
                }
            }
            Phase::Wait(since) => {
                if let Ok(img) = shots.rx.try_recv() {
                    let [w, h] = img.resolution();
                    let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                    let path = shots.dir.join(format!("{}-{}.png", shots.stem, shots.steps[shots.at].name));
                    if shots.screen {
                        let (maxed, inner) = ctx.input(|i| (i.viewport().maximized, i.viewport().inner_rect));
                        println!("{}: maximized {:?}, inner {:?}, {w}x{h} pixels", shots.steps[shots.at].name, maxed, inner);
                    }
                    match crate::png::write(&path, w as u32, h as u32, &bytes) {
                        Ok(()) => shots.saved.push(path),
                        Err(e) => shots.failed = Some(format!("{}: {e}", path.display())),
                    }
                    shots.at += 1;
                    if shots.at >= shots.steps.len() || shots.failed.is_some() {
                        self.exit_code.store(if shots.failed.is_some() { 1 } else { 0 }, AtomicOrdering::SeqCst);
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    } else {
                        shots.phase = Phase::Start;
                    }
                } else if now - since > 6.0 {
                    shots.failed = Some("no picture came back from the window within 6 s".into());
                    self.exit_code.store(1, AtomicOrdering::SeqCst);
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.l.poll();
        // Mods dropped on the window, whatever page it shows.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_owned()).collect());
        if !dropped.is_empty() {
            self.set_page(page("MODS"), ctx.input(|i| i.time));
            self.l.add_mods(&dropped);
        }
        if self.l.minimise {
            self.l.minimise = false;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if self.l.restore {
            self.l.restore = false;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
        let ctx = ui.ctx().clone();
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("drop")));
            let r = ctx.content_rect();
            p.rect_filled(r, CornerRadius::ZERO, col(SURFACE, 0.88));
            theme::text(&p, r.center().x, r.center().y, Align::Center, "Drop to add to your mods", T_HEADING, true, col(ACCENT, 1.0));
        }
        self.shots_step(&ctx);
        if let Some(dir) = self.check.take() {
            let code = self.feature_checks(&ctx, &dir);
            self.exit_code.store(code, AtomicOrdering::SeqCst);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// The pictures' run: the step's pointer events, aimed at where the last frame drew their targets.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.inject(ctx, raw);
        // The pointer in use hides the keyboard's ring.
        if raw.events.iter().any(|e| matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. })) {
            self.kb_show = false;
        }
        // The keys are the launcher's own (`keys`): egui gets none, so none moves egui's focus, clicks by Enter or
        // zooms by its own Ctrl+Plus.
        let mut got = Vec::new();
        if self.typing.is_some() {
            for e in &raw.events {
                if let egui::Event::Key { key, pressed: true, .. } = e {
                    match key {
                        egui::Key::Enter => self.typing_done = Some(true),
                        egui::Key::Escape => self.typing_done = Some(false),
                        _ => {}
                    }
                }
            }
            raw.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Escape | egui::Key::Tab, .. }));
            return;
        }
        // (The search's box has the text; Enter and Down go on to what is found, Esc is out of it.)
        if self.searching {
            for e in &raw.events {
                if let egui::Event::Key { key, pressed: true, .. } = e {
                    match key {
                        egui::Key::Escape => {
                            self.search.clear();
                            self.searching = false;
                        }
                        egui::Key::Enter | egui::Key::ArrowDown => {
                            self.searching = false;
                            self.kb_show = true;
                            self.enter_page(false);
                        }
                        _ => {}
                    }
                }
            }
            raw.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Escape | egui::Key::Tab | egui::Key::ArrowDown, .. }));
            return;
        }
        // (A prompt is egui's own window: it takes Enter and Esc itself.)
        if self.prompt.is_some() {
            raw.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::Tab, .. }));
            return;
        }
        raw.events.retain(|e| match e {
            egui::Event::Key { key, pressed, modifiers, .. } => {
                if *pressed {
                    got.push((*key, modifiers.shift, modifiers.ctrl || modifiers.command));
                }
                false
            }
            egui::Event::Text(_) => false,
            _ => true,
        });
        self.keys.extend(got);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // (Clear where Windows shows what lies behind.)
        let a = theme::glass(0.0);
        SIDEBAR.map(|c| c as f32 / 255.0 * a).into_iter().chain([a]).collect::<Vec<_>>().try_into().expect("four")
    }
}

impl App {
    /// The pictures' run: the step's pointer events and keys, aimed at where the last frame drew their targets.
    fn inject(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(shots) = &mut self.shots else { return };
        // (Windows says it for as long as it is held there.)
        if shots.steps.get(shots.at).is_some_and(|s| s.name.ends_with(HELD)) {
            raw.hovered_files.push(egui::HoveredFile::default());
        }
        if !matches!(shots.phase, Phase::Input) {
            return;
        }
        // (A page that still scrolls takes along what the next event is aimed at.)
        if !self.anim.rests(Id::unique(("scroll", self.page)), self.scroll[self.page]) {
            return;
        }
        let Some(frame) = self.inject.pop_front() else { return };
        for input in frame {
            let at = |t: Target| self.hits.iter().rev().find(|h| h.0 == t).map(|h| h.1.center());
            let target = match input {
                Input::Gone => {
                    raw.events.push(egui::Event::PointerGone);
                    continue;
                }
                Input::Idle => continue,
                Input::Key(key, shift, ctrl) => {
                    let modifiers = egui::Modifiers { shift, ctrl, command: ctrl, ..Default::default() };
                    for pressed in [true, false] {
                        raw.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
                    }
                    continue;
                }
                Input::Text(text) => {
                    raw.events.push(egui::Event::Text(text));
                    continue;
                }
                Input::Size(w, h) => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(w, h)));
                    continue;
                }
                Input::Drop(file) => {
                    raw.dropped_files.push(Arc::new(Let(file)));
                    continue;
                }
                Input::Move(t) | Input::Press(t, _, _) | Input::Wheel(t, _) => t,
            };
            let Some(pos) = at(target) else {
                shots.failed = Some(format!("{}: {target:?} was not drawn", shots.steps[shots.at].name));
                self.exit_code.store(1, AtomicOrdering::SeqCst);
                self.inject.clear();
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            };
            raw.events.push(match input {
                Input::Move(_) => egui::Event::PointerMoved(pos),
                Input::Press(_, secondary, pressed) => egui::Event::PointerButton {
                    pos,
                    button: if secondary { egui::PointerButton::Secondary } else { egui::PointerButton::Primary },
                    pressed,
                    modifiers: Default::default(),
                },
                Input::Wheel(_, lines) => egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: vec2(0.0, lines),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Default::default(),
                },
                Input::Gone | Input::Idle | Input::Key(..) | Input::Text(_) | Input::Size(..) | Input::Drop(_) => egui::Event::PointerGone,
            });
        }
    }
}

// ---- helpers ----------------------------------------------------------------------------------------------------

/// The wheel's turn this frame in points (down is negative, as egui gives it); a line is 48 points.
fn wheel_points(ctx: &egui::Context) -> f32 {
    ctx.input(|i| {
        i.events
            .iter()
            .map(|e| match e {
                egui::Event::MouseWheel { unit, delta, .. } => match unit {
                    egui::MouseWheelUnit::Line => delta.y * 48.0,
                    egui::MouseWheelUnit::Point => delta.y,
                    egui::MouseWheelUnit::Page => delta.y * 400.0,
                },
                _ => 0.0,
            })
            .sum()
    })
}

fn segments_width(p: &Painter, labels: &[String]) -> f32 {
    labels.iter().map(|l| theme::measure(p, l, T_SM, false) + 22.0).sum::<f32>() + 4.0
}


/// `a` toward `b` by `t` (0..1), unmultiplied.
fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(ar, br), m(ag, bg), m(ab, bb), m(aa, ba))
}

/// The help's first sentence (up to its first full stop and space).
fn first_sentence(s: &str) -> String {
    let s = s.trim();
    match s.find(". ") {
        Some(i) => s[..=i].to_owned(),
        None => s.to_owned(),
    }
}

/// "RAY TRACING" as "Ray tracing"; a short name of capitals stays as it is.
fn title_case(t: &str) -> String {
    if t.len() <= 3 || !t.is_ascii() {
        return t.to_owned();
    }
    // (bandaid-enhance: a later word of two letters stays as it is, "THIS PC" -> "This PC")
    t.split(' ')
        .enumerate()
        .map(|(i, w)| {
            if i > 0 && w.len() <= 2 {
                return w.to_owned();
            }
            let mut c = w.chars();
            match c.next() {
                Some(f) if i == 0 => f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase(),
                Some(f) => f.to_ascii_lowercase().to_string() + &c.as_str().to_ascii_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
