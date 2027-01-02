//! Panels of ours over the picture (`docs/PC_RENDER.md`, "Panels"): how the game runs (F9) and the player's settings (F10, or View with Menu on a pad).
//!
//! A thread of its own has them. It hears the keys from the window, reads the pads while the menu is open, does what the player wants, and paints a
//! panel anew when something on it has changed. The renderer asks with every picture what lies over it: a look at one number as long as nothing does.
pub(crate) mod building;
mod controls;
mod figures;
mod load;
pub(crate) use load::Spent;
mod menu;
mod mods;
mod notice;
mod page;
mod paint;
mod tabs;
pub(crate) mod waiting;
mod words;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::*};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use hustler_input::{mnk, pad};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VSC_TO_VK_EX, MapVirtualKeyW};
use windows_sys::Win32::UI::WindowsAndMessaging::{WM_CHAR, WM_KEYDOWN, WM_KEYUP, WM_SYSCHAR, WM_SYSKEYDOWN, WM_SYSKEYUP};

use crate::settings::share;
use crate::{render, settings, system};
use figures::Figures;
use load::Load;
use menu::{Act, Do, Is, Item, Leaf, Menu};
use page::Page;

/// A panel as it lies over a picture.
pub(crate) struct Pane {
    /// Its upper left corner in the picture.
    pub(crate) at: [u32; 2],
    pub(crate) size: [u32; 2],
    /// Row by row: blue in the lowest byte, green, red, and how much it covers. The colours are multiplied by that.
    pub(crate) texels: Vec<u32>,
}

/// The menu is open.
static OPEN: AtomicBool = AtomicBool::new(false);
/// How much there is of the figures: none, how fast the game runs, all.
static FIGURES: AtomicU8 = AtomicU8::new(0);
/// The size of the pictures the panels lie over: width, height.
static PICTURE: AtomicU64 = AtomicU64::new(0);
/// Something lies over them.
static ANY: AtomicBool = AtomicBool::new(false);
static PANES: Mutex<Vec<Arc<Pane>>> = Mutex::new(Vec::new());
static THREAD: OnceLock<Sender<Event>> = OnceLock::new();

/// What the thread hears of.
enum Event {
    /// The menu was opened or closed, there are more or fewer figures, or the picture has another size.
    Changed,
    /// A key went down while the menu is open; again and again as long as it is held.
    Key { vk: u8, again: bool },
    /// What the player was asked for is done, or not.
    Said(Result<String, String>),
    /// Something to tell the player while they play: what it is called, and more of it.
    Notice(&'static str, &'static str),
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn tell(event: Event) {
    if let Some(thread) = THREAD.get() {
        let _ = thread.send(event);
    }
}

/// Begins the thread that has the panels. Without it there are none, and the game runs as well.
pub fn install() {
    let (say, heard) = channel();
    match std::thread::Builder::new().name("pc-panels".into()).spawn(move || Panels::default().run(&heard)) {
        Ok(_) => _ = THREAD.set(say),
        Err(e) => tracing::warn!("panels: there are none: {e}"),
    }
    if FIGURES.load(Relaxed) > 0 {
        tell(Event::Changed);
    }
}

/// The figures of how the game runs are there: 1 how fast, 2 all of them; 0 they are not. (F9 goes from each to the next.)
pub(crate) fn figures(which: u8) {
    FIGURES.store(which, Relaxed);
    tell(Event::Changed);
}

/// Tells the player something over the picture, after what they are being told already.
pub(crate) fn notice(name: &'static str, about: &'static str) {
    tell(Event::Notice(name, about));
}

/// The menu opens, or closes: F10, and a chord of the pad's.
pub fn toggle() {
    if THREAD.get().is_some() {
        OPEN.fetch_xor(true, Relaxed);
        tell(Event::Changed);
    }
}

/// The menu is open: pads, keys and the mouse are its own.
pub fn open() -> bool {
    OPEN.load(Relaxed)
}

/// What lies over a picture of this size.
pub(crate) fn over(size: [u32; 2]) -> Vec<Arc<Pane>> {
    let picture = u64::from(size[0]) << 32 | u64::from(size[1]);
    if PICTURE.load(Relaxed) != picture {
        PICTURE.store(picture, Relaxed);
        tell(Event::Changed);
    }
    if ANY.load(Acquire) { lock(&PANES).clone() } else { Vec::new() }
}

/// A message for the game's window. True: it was for a panel, and Windows has nothing more to do with it.
pub(crate) fn message(message: u32, wparam: usize, lparam: isize) -> bool {
    const F9: usize = 0x78;
    const F10: usize = 0x79;
    const STILL_DOWN: isize = 1 << 30;
    if THREAD.get().is_none() {
        return false;
    }
    let down = matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN);
    let again = lparam & STILL_DOWN != 0;
    match (wparam, message) {
        (F9 | F10, WM_KEYUP | WM_SYSKEYUP) => true,
        (F9, _) if down => {
            if !again {
                FIGURES.store((FIGURES.load(Relaxed) + 1) % 3, Relaxed);
                tell(Event::Changed);
            }
            true
        }
        (F10, _) if down => {
            if !again {
                toggle();
            }
            true
        }
        (_, WM_KEYUP | WM_SYSKEYUP | WM_CHAR | WM_SYSCHAR) => open(),
        _ if down && open() => {
            tell(Event::Key { vk: which(wparam, lparam), again });
            true
        }
        _ => false,
    }
}

/// The key that went down: of those there are two of, which one.
fn which(wparam: usize, lparam: isize) -> u8 {
    const EXTENDED: isize = 1 << 24;
    const SHIFT: usize = 0x10;
    const CONTROL: usize = 0x11;
    const ALT: usize = 0x12;
    let right = lparam & EXTENDED != 0;
    match wparam {
        // SAFETY: a plain question.
        SHIFT => match unsafe { MapVirtualKeyW((lparam >> 16 & 0xff) as u32, MAPVK_VSC_TO_VK_EX) } {
            0xa1 => 0xa1,
            _ => 0xa0,
        },
        CONTROL => 0xa2 + u8::from(right),
        ALT => 0xa4 + u8::from(right),
        other => other as u8,
    }
}

/// What a key wants of the menu. (Held down, only the ones that go somewhere do it again.)
fn wanted(vk: u8, again: bool) -> Option<Do> {
    let what = match vk {
        0x26 => Do::Up,
        0x28 => Do::Down,
        0x25 => Do::Left,
        0x27 => Do::Right,
        0x0d => Do::Enter,
        0x1b => Do::Back,
        0x21 => Do::LeafBefore,
        0x22 | 0x09 => Do::LeafAfter,
        // X, Space and Delete; F.
        0x58 | 0x20 | 0x2e => Do::Usual,
        0x46 => Do::AllUsual,
        _ => return None,
    };
    (!again || matches!(what, Do::Up | Do::Down | Do::Left | Do::Right)).then_some(what)
}

/// The pads as the menu uses them: what goes down counts, and a direction that is held counts again and again.
#[derive(Default)]
struct Pads {
    held: Option<u32>,
    again: Option<(u32, Instant)>,
}

impl Pads {
    const DIRECTIONS: u32 = pad::UP | pad::DOWN | pad::LEFT | pad::RIGHT;
    const FIRST: Duration = Duration::from_millis(350);
    const EVERY: Duration = Duration::from_millis(90);

    /// The buttons that are pressed; the left stick is the four of the cross as well.
    fn buttons(now: &pad::PadState) -> u32 {
        let far = |v: f32, less: u32, more: u32| match v {
            ..=-0.6 => less,
            0.6.. => more,
            _ => 0,
        };
        now.buttons | far(now.left_y, pad::DOWN, pad::UP) | far(now.left_x, pad::LEFT, pad::RIGHT)
    }

    fn read(&mut self, buttons: u32, now: Instant) -> Option<Do> {
        // (What is held while the menu opens was meant for the game.)
        let before = self.held.replace(buttons).unwrap_or(buttons);
        let new = buttons & !before;
        let mut what = new;
        if new & Self::DIRECTIONS != 0 {
            self.again = Some((new & Self::DIRECTIONS, now + Self::FIRST));
        } else if let Some((which, at)) = self.again {
            if buttons & which == 0 {
                self.again = None;
            } else if now >= at {
                self.again = Some((which, now + Self::EVERY));
                what |= which;
            }
        }
        let all = [
            (pad::UP, Do::Up),
            (pad::DOWN, Do::Down),
            (pad::LEFT, Do::Left),
            (pad::RIGHT, Do::Right),
            (pad::A, Do::Enter),
            (pad::B, Do::Back),
            (pad::LEFT_SHOULDER, Do::LeafBefore),
            (pad::RIGHT_SHOULDER, Do::LeafAfter),
            (pad::X, Do::Usual),
            (pad::Y, Do::AllUsual),
        ];
        all.iter().find(|(button, _)| what & button != 0).map(|&(_, what)| what)
    }
}

/// All settings as the menu shows them.
fn leaves() -> Vec<Leaf> {
    let mut all = settings::shown();
    all.sort_by_key(|o| tabs::place(o.def));
    let leaf = |(tab, &(key, ours, _)): (usize, &(&str, &'static str, _))| {
        let items = all.iter().filter(|o| tabs::place(o.def).0 == tab).map(item).collect();
        Leaf { name: words::say(key, ours), items }
    };
    let mut leaves: Vec<_> = tabs::TABS.iter().enumerate().map(leaf).filter(|leaf: &Leaf| !leaf.items.is_empty()).collect();
    let restart = Item {
        key: RESTART,
        label: words::say("look.restart.label", "Restart game"),
        about: words::say("look.restart.about", "Closes the game and starts it again at once, to use the changes that wait for the next start. Progress not saved is lost.").into(),
        when: None,
        usual: false,
        asks: Some(words::say("look.restart.again", "Press again to restart (unsaved progress is lost).")),
        is: Is::Does,
    };
    let does = |key, label, about: String| Item { key, label, about, when: None, usual: false, asks: None, is: Is::Does };
    let export = "Writes every F10 setting to {0} beside settings.ini and shows it in Explorer, so you can share it. Folders, paths and anything specific to this PC are left out.";
    let import = "Reads an exported .ini chosen in the Windows dialog and applies it. Unknown keys are ignored; invalid values, folders and paths are skipped.";
    // (At the end of the last one, Game, as in the launcher.)
    if let Some(game) = leaves.last_mut() {
        game.items.push(does(EXPORT, words::say("look.share.export.label", "Export settings"), words::say("look.share.export.about", export).replace("{0}", share::NAME)));
        game.items.push(does(IMPORT, words::say("look.share.import.label", "Import settings"), words::say("look.share.import.about", import).into()));
        game.items.push(does(SAVE, "Save game", "Has the game save now, into its autosave, as it does between missions. During a mission it may refuse.".into()));
        game.items.push(restart);
        game.items.push(Item {
            key: CLOSE,
            label: "Close game",
            about: "Ends the game and goes back to Windows. Progress not saved is lost.".into(),
            when: None,
            usual: false,
            asks: Some("Press again to close the game (unsaved progress is lost)."),
            is: Is::Does,
        });
    }
    // (Beside what it changes.)
    if let Some(leaf) = leaves.iter_mut().find(|leaf| leaf.items.iter().any(|item| item.key == "upscaler_mode")) {
        let label = if share::faster() { ("look.preset.performance.restore", "Restore previous") } else { ("look.start.graphics_preset.label", "Performance preset") };
        let about = "Applies a reversible graphics preset: ultra-performance upscaling and textures two levels down. It leaves resolution, frame generation, memory \
            budgets and other settings unchanged. Press A to apply or restore the previous values.";
        leaf.items.push(does(PERFORMANCE, words::say(label.0, label.1), words::say("look.start.graphics_preset.about", about).into()));
    }
    let game = leaves.pop();
    leaves.extend([controls::leaf(), mods::leaf(), notice::leaf()]);
    leaves.extend(game);
    leaves
}

/// The row that has the game save.
const SAVE: &str = "save";
/// The row that ends the game and begins it anew.
const RESTART: &str = "restart";
/// The row that ends it.
const CLOSE: &str = "close";
/// The rows that write the settings into a file for others, and take those of such a file.
const EXPORT: &str = "export";
const IMPORT: &str = "import";
/// The row that makes the game faster, and undoes it.
const PERFORMANCE: &str = "performance";

fn item(o: &settings::Shown) -> Item {
    use larp_game::settings::When;
    // (Beside a mode of the upscaler stands how large the pictures are that it begins with.)
    let said = |value: &str| match settings::drawn(o.def, value) {
        Some([w, h]) => format!("{} \u{b7} {w} x {h}", words::value(o.def, value)),
        None => words::value(o.def, value),
    };
    let is = match &o.fixed {
        Some((value, by)) => Is::Fixed { value: said(value), by },
        None => {
            let usual = words::say("menu.value.default", "default");
            let usual = if o.usual.is_empty() { usual.into() } else { format!("{usual} ({})", said(&o.usual)) };
            let mut of: Vec<_> = std::iter::once(usual).chain(o.def.choices.iter().map(|c| said(c.text))).collect();
            let at = o.pick.map_or(0, |pick| pick + 1);
            // (In the row itself: the picture stays as it was, and the line below is easily missed.)
            if let Some(chosen) = of.get_mut(at).filter(|_| o.later) {
                *chosen = format!("{chosen} \u{b7} {}", words::say("menu.when.start", "next start"));
            }
            Is::One { of, at }
        }
    };
    let when = match o.def.when {
        _ if settings::waits_for_start(o.def) => Some(words::say("look.console.next", "It counts from the next start on.")),
        When::Reset => Some(words::say("menu.effect.reset", "The engine makes its pictures anew for it, which takes a moment.")),
        _ => None,
    };
    // (What is missing comes first: there is not room for everything.)
    let about = settings::missing(o.def).into_iter().chain([words::about(o.def)]).collect::<Vec<_>>().join(" ");
    Item { key: o.def.key, label: words::label(o.def), about, when, usual: o.fixed.is_none(), asks: None, is }
}

/// What the thread has.
#[derive(Default)]
struct Panels {
    menu: Option<Menu>,
    pads: Pads,
    /// The figures: how much of them is painted, and when they are painted anew.
    figures: u8,
    load: Option<Load>,
    next: Option<Instant>,
    /// When the open menu is painted anew with how the game runs.
    menu_next: Option<Instant>,
    /// What the player is to be told, one after the other; and until when the first of it is there.
    notices: VecDeque<[&'static str; 2]>,
    until: Option<Instant>,
    /// When the notice is painted anew: while it moves.
    moves: Option<Instant>,
    /// The panels as they were painted last: the menu, the figures, a notice.
    painted: [Option<Arc<Pane>>; 3],
    /// The size of the picture they were painted for.
    picture: [u32; 2],
    failed: bool,
}

impl Panels {
    /// How often the pads are read while the menu is open.
    const PADS: Duration = Duration::from_millis(12);
    /// How often there are new figures.
    const FIGURES: Duration = Duration::from_millis(250);
    /// ... in the menu.
    const MENU: Duration = Duration::from_millis(500);
    /// How long a notice is there.
    const NOTICE: Duration = Duration::from_secs(notice::LASTS as u64);
    /// How often a notice is painted while it moves.
    const MOVES: Duration = Duration::from_millis(16);

    fn run(mut self, heard: &Receiver<Event>) {
        loop {
            let event = if self.menu.is_some() {
                heard.recv_timeout(Self::PADS)
            } else if let Some(next) = self.next.into_iter().chain(self.until).chain(self.moves).min() {
                heard.recv_timeout(next.saturating_duration_since(Instant::now()))
            } else {
                heard.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            let event = match event {
                Ok(event) => Some(event),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            self.turn(event, Instant::now());
        }
    }

    fn turn(&mut self, event: Option<Event>, now: Instant) {
        let packed = PICTURE.load(Relaxed);
        let picture = [(packed >> 32) as u32, packed as u32];
        let another = std::mem::replace(&mut self.picture, picture) != picture;
        let figures = FIGURES.load(Relaxed);
        let mut menu_changed = another;
        let event = match event {
            Some(Event::Notice(name, about)) => {
                self.notices.push_back([name, about]);
                None
            }
            other => other,
        };
        if open() && self.menu.is_none() {
            let mut menu = Menu::new(leaves());
            if let Some(first) = settings::trouble().or_else(|| mnk::trouble().into_iter().next()) {
                menu.tells(first);
            }
            self.menu = Some(menu);
            self.pads = Pads::default();
            menu_changed = true;
        }
        if let Some(menu) = &mut self.menu {
            let mut acts = Vec::new();
            if !open() {
                // (The key that closes it ends what was begun.)
                acts.extend(menu.settle());
                acts.push(Act::Close);
            }
            match event {
                Some(Event::Key { vk, again }) if menu.listens() => {
                    if !again {
                        acts.extend(menu.heard(vk));
                    }
                }
                Some(Event::Key { vk, again }) => {
                    if let Some(what) = wanted(vk, again) {
                        acts.extend(menu.act(what, now));
                        menu_changed = true;
                    }
                }
                Some(Event::Said(how)) => {
                    menu.renew(leaves());
                    menu.says(how);
                    menu_changed = true;
                }
                _ => {}
            }
            if menu.listens() {
                acts.extend(mnk::take_rebind_mouse_vk().map(|vk| menu.heard(vk)).unwrap_or_default());
            }
            if let Some(what) = self.pads.read(Pads::buttons(&hustler_input::pads_now()), now) {
                // (No button of a pad can be a key.)
                let what = if menu.listens() { menu.heard(0x1b) } else { menu.act(what, now) };
                acts.extend(what);
                menu_changed = true;
            }
            acts.extend(menu.due(now));
            menu_changed |= !acts.is_empty();
            let closes = acts.contains(&Act::Close);
            for act in acts {
                done(menu, act);
            }
            if closes {
                mnk::set_capturing_rebind(false);
                OPEN.store(false, Relaxed);
                self.menu = None;
            }
        }
        let figures_due = figures > 0 && (another || figures != self.figures || self.next.is_none_or(|next| now >= next));
        let notice_over = self.until.is_some_and(|until| now >= until);
        let notice_due = notice_over || self.until.map_or(!self.notices.is_empty(), |_| another || self.moves.is_some_and(|next| now >= next));
        let menu_due = self.menu.is_some() && self.menu_next.is_none_or(|next| now >= next);
        if !menu_changed && !menu_due && !figures_due && !notice_due && figures == self.figures {
            return;
        }
        self.figures = figures;
        if picture[0] == 0 {
            return;
        }
        if self.menu.is_some() && self.menu_next.is_none_or(|next| now >= next) {
            self.menu_next = Some(now + Self::MENU);
            let numbers = self.numbers(now, figures == 2);
            if let Some(menu) = &mut self.menu {
                menu.knows(numbers);
            }
            menu_changed = true;
        }
        if menu_changed {
            self.painted[0] = self.menu.as_ref().map(Menu::page).and_then(|page| self.paint(page, settings::menu_look(), [None; 2]));
        }
        if self.menu.is_none() {
            self.menu_next = None;
        }
        if figures == 0 {
            (self.painted[1], self.next) = (None, None);
            if self.menu.is_none() {
                self.load = None;
            }
        } else if figures_due {
            self.next = Some(now + Self::FIGURES);
            let all = figures == 2;
            let mut numbers = self.numbers(now, all);
            if all {
                numbers.delay = crate::streamline::input_delay();
            }
            let page = numbers.page(all, settings::figures_say_more());
            self.painted[1] = self.paint(page, { let looks = settings::figures_look(); settings::Looks { scale: looks.scale * figures::SIZE, ..looks } }, settings::figures_place().map(Some));
        }
        if notice_due {
            if notice_over {
                self.notices.pop_front();
                self.until = None;
            }
            self.painted[2] = self.notices.front().copied().and_then(|what| {
                let until = *self.until.get_or_insert(now + Self::NOTICE);
                let t = notice::LASTS - until.saturating_duration_since(now).as_secs_f32();
                // (While it stands still nothing is painted, until it goes.)
                self.moves = (!notice::Pose::still(t)).then(|| now + Self::MOVES).or_else(|| until.checked_sub(notice::GOES)).filter(|&next| next < until);
                self.told(what, notice::Pose::at(t))
            });
            if self.painted[2].is_none() && self.until.is_none() {
                self.moves = None;
            }
        }
        let panes: Vec<_> = self.painted.iter().rev().flatten().cloned().collect();
        let any = !panes.is_empty();
        *lock(&PANES) = panes;
        ANY.store(any, Release);
    }

    /// A notice as it stands at one moment, above in the middle.
    fn told(&mut self, what: [&str; 2], pose: notice::Pose) -> Option<Arc<Pane>> {
        let card = Arc::into_inner(self.paint(notice::page(what, pose), settings::menu_look(), [None, Some(false)])?)?;
        Some(Arc::new(notice::placed(card, self.picture[0], pose)))
    }

    /// How the game runs by now.
    fn numbers(&mut self, now: Instant, all: bool) -> Figures {
        let frames = Figures::of_frames(&render::frames::last_minute());
        let mut numbers = Figures { shown: crate::streamline::shown_for_each(), maker: crate::dlss::maker(), output: Some(self.picture), ..frames };
        self.load.get_or_insert_with(Load::default).fill(&mut numbers, now, all);
        numbers
    }

    /// A panel for the picture as it is, in the middle or in a corner (at the right side, at the bottom).
    fn paint(&mut self, mut page: Page, looks: settings::Looks, far: [Option<bool>; 2]) -> Option<Arc<Pane>> {
        page.covers *= looks.solid;
        page.ground = page::GROUNDS.get(looks.colour).copied().unwrap_or(page.ground);
        let [width, height] = self.picture.map(|n| n as f32);
        // Text is a little over a sixtieth of the picture high, and smaller where the panel would not fit.
        let em = (height / 64.0 * looks.scale).min(0.94 * width / page.size[0]).min(0.94 * height / page.size[1]).max(6.0);
        match paint::paint(&page, em) {
            Ok((size, texels)) => {
                let free = [0, 1].map(|i| self.picture[i].saturating_sub(size[i]));
                let margin = em.round() as u32;
                // In the middle, or at the near or the far side, across and down.
                let at = [0, 1].map(|i| match far[i] {
                    None => free[i] / 2,
                    Some(true) => free[i].saturating_sub(margin),
                    Some(false) => margin.min(free[i]),
                });
                Some(Arc::new(Pane { at, size, texels }))
            }
            Err(why) => {
                if !std::mem::replace(&mut self.failed, true) {
                    tracing::warn!("panels: {why}");
                }
                None
            }
        }
    }
}

/// Does what the player wanted, and lets the menu say how it went.
fn done(menu: &mut Menu, act: Act) {
    let mut also = Vec::new();
    let (key, went) = match act {
        Act::Close => return,
        Act::Listen(on) => return mnk::set_capturing_rebind(on),
        Act::Set { key, to } if controls::has(key) => (key, controls::set(key, to)),
        Act::Set { key, to } if mods::has(key) => (key, mods::set(key, to)),
        Act::Set { key, to } => (key, settings::choose(key, to.checked_sub(1)).map(|with| also = with)),
        Act::Bind { key, to } => (key, controls::bind(key, to)),
        Act::Usual(keys) => {
            let went = keys.iter().map(|&key| settings::choose(key, None).map(|_| ())).fold(Ok(()), Result::and);
            (keys.first().copied().unwrap_or_default(), went)
        }
        Act::Told(RESTART) => return system::again(),
        Act::Told(CLOSE) => return system::close(),
        Act::Told(which @ (EXPORT | IMPORT | PERFORMANCE | SAVE)) => {
            let went = match which {
                EXPORT => exported(),
                SAVE => crate::scene::save::ask(Box::new(|went| tell(Event::Said(went)))).map(|()| "Saving…".into()),
                IMPORT => share::ask(|went| tell(Event::Said(imported(went)))).map(|()| words::say("share.choose", "Choose the exported .ini in the Windows dialog (it may need the mouse).").into()),
                _ => faster(),
            };
            if let Err(why) = &went {
                tracing::warn!("panels: {which}: {why}");
            }
            menu.renew(leaves());
            return menu.says(went);
        }
        Act::Told(key) => (key, controls::told(key)),
    };
    if let Err(why) = &went {
        tracing::warn!("panels: {key}: {why}");
    }
    menu.renew(leaves());
    menu.went(key, went);
    if !also.is_empty() {
        let to = |of, pick: Option<usize>| pick.map_or_else(|| words::say("menu.value.default", "default").to_owned(), |i| words::value(of, of.choices[i].text));
        let also: Vec<_> = also.iter().map(|&(of, pick)| format!("{}: {}", words::label(of), to(of, pick))).collect();
        menu.adds(key, &words::say("menu.note.also_set", "Also set: {0}.").replace("{0}", &also.join(", ")));
    }
}

fn exported() -> Result<String, String> {
    match share::export() {
        Ok((many, path)) => {
            let said = words::say("share.exported", "Exported {0} settings to {1}");
            Ok(said.replace("{0}", &many.to_string()).replace("{1}", &path.display().to_string()))
        }
        Err(why) => Err(words::say("share.export_failed", "Export failed: {0}").replace("{0}", &why)),
    }
}

fn imported(went: Option<Result<share::Taken, String>>) -> Result<String, String> {
    match went {
        None => Ok(words::say("share.cancelled", "Import cancelled.").into()),
        Some(Err(why)) => Err(words::say("share.import_failed", "Not imported: {0}").replace("{0}", &why)),
        Some(Ok(share::Taken { options, skipped, unknown, later })) => {
            let numbers = [("{0}", options), ("{1}", skipped), ("{2}", unknown)];
            let said = words::say("share.imported", "Imported: {0} applied, {1} skipped, {2} ignored.");
            let said = numbers.iter().fold(said.to_owned(), |said, (at, n)| said.replace(at, &n.to_string()));
            Ok(if later { format!("{said} {}", words::say("share.restart", "Some need a restart.")) } else { said })
        }
    }
}

fn faster() -> Result<String, String> {
    match share::change_performance()? {
        Some(true) => Ok(words::say("look.preset.performance.applied", "Performance preset applied. Select Restore previous to undo it.").into()),
        Some(false) => Ok(words::say("look.preset.performance.restored", "Previous graphics settings restored.").into()),
        None => Err(words::say("look.preset.performance.fixed", "Performance preset not applied: its settings are fixed by environment variables.").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_to_the_menu_only_while_it_is_open() {
        assert_eq!((wanted(0x26, true), wanted(0x0d, false), wanted(0x0d, true), wanted(b'W', false)), (Some(Do::Up), Some(Do::Enter), None, None));
        const RIGHT: isize = 1 << 24;
        assert_eq!([which(0x11, 0), which(0x11, RIGHT), which(0x12, RIGHT), which(b'Q'.into(), RIGHT)], [0xa2, 0xa3, 0xa5, b'Q']);
        // (The left and the right one have places of their own on every keyboard.)
        assert_eq!([which(0x10, 0x2a << 16), which(0x10, 0x36 << 16)], [0xa0, 0xa1]);
        // Without the thread nobody would close it again.
        assert!(!message(WM_KEYDOWN, 0x79, 0) && !open());
    }

    /// `RUM_PANELS=folder` writes the panels there as they look, with numbers made up for it.
    #[test]
    fn the_panels_as_pictures() {
        let Ok(folder) = std::env::var("RUM_PANELS") else { return };
        let mut times = vec![33.4; 3000];
        for (i, t) in times.iter_mut().enumerate() {
            *t += 2.0 * (i as f32 * 1.7).sin() + if i % 67 == 5 { 12.0 } else { 0.0 };
        }
        let mut f = Figures { shown: Some(2.0), maker: Some(["Ray Reconstruction".into(), "1120 x 624".into()]), output: Some([1920, 1080]), ..Figures::of_frames(&times) };
        (f.card, f.warm, f.processor, f.busiest) = (Some(94.0), Some(67), Some([46.0, 61.0]), Some(78.0));
        (f.card_memory, f.card_has, f.kinds) = (Some([5_900 << 20, 7_100 << 20]), Some(8 << 30), Some([2_400 << 20, 1_000 << 20, 900 << 20, 700 << 20]));
        (f.beside, f.memory, f.copied) = (Some([600 << 20, 15_600 << 20]), Some([13 << 30, 9 << 30, 32 << 30]), Some(4e5));
        (f.waiting, f.made, f.delay) = (14, Some(15_704), Some([24.0, 13.0, 22.0, 19.0]));
        f.cores = vec![0.78, 0.3, 0.55, 0.42, 0.66, 0.35, 0.5, 0.28, 0.95, 0.38, 0.44, 0.33, 0.6, 0.25, 0.48, 0.3];
        f.names = [Some("GeForce RTX 5060".into()), Some("Ryzen 7 9700X".into())];
        f.advice = Some(f.limit());
        // (All options there are, as if nobody had chosen any.)
        let mut all = leaves();
        for (tab, (_, name, _)) in tabs::TABS.iter().enumerate() {
            let on = larp_game::settings::SETTINGS.iter().filter(|def| tabs::place(def).0 == tab);
            let items = on.map(|def| item(&settings::Shown { def, usual: def.target.layer_default().unwrap_or_default().into(), pick: None, fixed: None, later: false }));
            let at = if tab + 1 < tabs::TABS.len() { tab } else { all.len() };
            all.insert(at, Leaf { name, items: items.collect() });
        }
        let mut menu = Menu::new(all);
        menu.act(Do::LeafAfter, Instant::now());
        menu.act(Do::LeafAfter, Instant::now());
        menu.act(Do::Down, Instant::now());
        menu.knows(f.clone());
        for (name, page, size) in [("small", f.page(false, true), figures::SIZE), ("full", f.page(true, true), figures::SIZE), ("menu", menu.page(), 1.0)] {
            let ([w, h], texels) = paint::paint(&page, 1080.0 / 64.0 * size).unwrap();
            let bytes: Vec<u8> = [w, h].into_iter().chain(texels).flat_map(u32::to_le_bytes).collect();
            std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
        }
    }

    #[test]
    fn notices_are_there_one_after_the_other_and_go_by_themselves() {
        let (mut panels, t) = (Panels { picture: [1920, 1080], ..Default::default() }, Instant::now());
        PICTURE.store(1920 << 32 | 1080, Relaxed);
        let at = |s| t + Duration::from_secs(s);
        panels.turn(Some(Event::Notice("one", "of two")), at(0));
        panels.turn(Some(Event::Notice("two", "of two")), at(1));
        let there = |p: &Panels| (p.notices.front().map(|n| n[0]), p.painted[2].is_some(), p.until);
        assert_eq!(there(&panels), (Some("one"), true, Some(at(6))));
        // (Above in the middle.)
        panels.turn(None, at(2));
        assert_eq!(panels.moves, Some(at(6) - notice::GOES), "it stands still until it goes");
        let pane = panels.painted[2].clone().unwrap();
        assert_eq!(pane.at[0], (1920 - pane.size[0]) / 2);
        assert_eq!(pane.at[1], 0);
        panels.turn(None, at(6));
        assert_eq!(there(&panels), (Some("two"), true, Some(at(12))));
        panels.turn(None, at(12));
        assert_eq!(there(&panels), (None, false, None));
        assert!(lock(&PANES).is_empty());
    }

    #[test]
    fn a_row_says_that_what_is_chosen_counts_from_the_next_start_on() {
        let def = larp_game::settings::SETTINGS.iter().find(|of| of.key == "rt_local_shadows").unwrap();
        let full = def.choice_named("full");
        let row = |pick, later| match item(&settings::Shown { def, usual: "low".into(), pick, fixed: None, later }).is {
            Is::One { of, at } => (of[at].clone(), of.iter().filter(|text| text.contains("next start")).count()),
            _ => unreachable!(),
        };
        assert_eq!(row(full, true), (format!("{} \u{b7} next start", words::value(def, "full")), 1));
        assert_eq!((row(full, false), row(None, false).1), ((words::value(def, "full"), 0), 0));
    }

    #[test]
    fn a_pad_goes_through_the_menu() {
        let (mut pads, t) = (Pads::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!(pads.read(pad::A | pad::DOWN, at(0)), None, "held since before the menu");
        assert_eq!(pads.read(pad::A, at(10)), None);
        assert_eq!(pads.read(pad::DOWN, at(20)), Some(Do::Down));
        assert_eq!(pads.read(pad::DOWN, at(300)), None);
        assert_eq!(pads.read(pad::DOWN, at(371)), Some(Do::Down));
        assert_eq!(pads.read(pad::DOWN, at(400)), None);
        assert_eq!(pads.read(pad::DOWN, at(465)), Some(Do::Down));
        assert_eq!(pads.read(pad::DOWN | pad::B, at(470)), Some(Do::Back));
        assert_eq!(pads.read(0, at(480)), None);
        assert_eq!(pads.read(0, at(900)), None);
        let stick = |left_x, left_y| Pads::buttons(&pad::PadState { left_x, left_y, buttons: pad::X, ..Default::default() });
        assert_eq!([stick(0.0, 0.9), stick(-0.7, 0.3), stick(0.5, -0.5)], [pad::X | pad::UP, pad::X | pad::LEFT, pad::X]);
    }
}
