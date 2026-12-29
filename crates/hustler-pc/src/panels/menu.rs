//! The player's settings on a panel: where the choice stands, what a key does to it, and how it looks. What comes of a change is not done here:
//! every key is answered with what is to be done ([`Act`]). How it is laid out (pages above, switches and sliders at the right of each line, what there is
//! to say of an option beside them) is as in Vodka Continued's and Tequila's menus (GPL-3.0-or-later), so that whoever knows those knows this one.
use std::time::{Duration, Instant};

use super::figures::{Figures, VERSION};
use super::page::*;
use super::words::{say, wide};

/// How many lines there are for settings; with more of them the page moves along.
const LINES: usize = 12;
/// A value stands for so long before it counts: whoever goes through many of them means the last one.
const RESTS: Duration = Duration::from_millis(450);

#[derive(Clone, PartialEq, Debug)]
pub(super) enum Is {
    /// One of several, and which. The first is what it is if the player says nothing.
    One { of: Vec<String>, at: usize },
    /// A key, or a button of the mouse.
    Key(String),
    /// It does something when it is told to.
    Does,
    /// It is only there to be read.
    Shown(String),
    /// An environment variable says it.
    Fixed { value: String, by: &'static str },
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Item {
    pub(super) key: &'static str,
    pub(super) label: &'static str,
    pub(super) about: String,
    /// What there is to say of when a change counts; nothing: at once.
    pub(super) when: Option<&'static str>,
    /// The first of its values is no value: it is as if the player had said nothing.
    pub(super) usual: bool,
    /// What it asks before it does what it does.
    pub(super) asks: Option<&'static str>,
    pub(super) is: Is,
}

/// One of the menu's pages.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Leaf {
    pub(super) name: &'static str,
    pub(super) items: Vec<Item>,
}

/// What the player wants of the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Do {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
    LeafBefore,
    LeafAfter,
    /// This one as if the player had said nothing, and all of the page.
    Usual,
    AllUsual,
}

/// What comes of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Act {
    /// A setting gets another value: which one of [`Is::One`].
    Set { key: &'static str, to: usize },
    /// A control gets a key; none: it has none any more.
    Bind { key: &'static str, to: Option<u8> },
    /// These are as if the player had said nothing of them.
    Usual(Vec<&'static str>),
    /// An [`Is::Does`] was told to.
    Told(&'static str),
    /// The next key is for a control, whatever it is; or not any more.
    Listen(bool),
    Close,
}

const ESCAPE: u8 = 0x1b;
const DELETE: u8 = 0x2e;

pub(super) struct Menu {
    leaves: Vec<Leaf>,
    leaf: usize,
    /// For each leaf: the item the player is at, and the first one that is seen.
    places: Vec<(usize, usize)>,
    /// The item the player is at has got another value, and nobody knows of it yet: since when.
    changed: Option<Instant>,
    listening: bool,
    /// The player was asked whether they mean this; the same again says that they do.
    asked: Option<Do>,
    /// What there is to say of the last change, and its colour: whether it went wrong.
    said: Option<(String, Colour)>,
    /// How the game runs meanwhile.
    figures: Figures,
}

/// How a value is shown.
#[derive(PartialEq, Debug)]
enum Looks {
    /// On or off.
    Switch(bool),
    /// So far along, and what is written beside it.
    Slider(f32, String),
    /// One of so many, and which.
    Pick(usize, usize),
}

impl Looks {
    /// Values that are only on and off are a switch, numbers are a slider. `usual`: the first is what it is if the player says nothing, `default (on)`.
    fn of(of: &[String], at: usize, usual: bool) -> Looks {
        let pick = Looks::Pick(of.len(), at);
        let Some(said) = of.get(at) else { return pick };
        let all = &of[usize::from(usual)..];
        let shown = if at > 0 || !usual { said } else { said.split_once('(').map_or("", |(_, inner)| inner.trim_end_matches(')')) };
        let (on, off) = (say("menu.choice.on", "on"), say("menu.choice.off", "off"));
        if all.len() == 2 && [on, off].iter().all(|word| all.iter().any(|v| v == word)) && (shown == on || shown == off) {
            return Looks::Switch(shown == on);
        }
        let number = |text: &str| text.trim_end_matches('%').trim().parse::<f32>().ok();
        let numbers: Option<Vec<f32>> = all.iter().map(|text| number(text)).collect();
        if let (Some(numbers), Some(n)) = (numbers.filter(|all| all.len() > 3 && all.is_sorted()), number(shown)) {
            let below = numbers.iter().filter(|&&other| other < n).count();
            return Looks::Slider(below as f32 / (numbers.len() - 1) as f32, shown.to_owned());
        }
        pick
    }
}

impl Menu {
    pub(super) fn new(leaves: Vec<Leaf>) -> Menu {
        let places = vec![(0, 0); leaves.len()];
        Menu { leaves, leaf: 0, places, changed: None, listening: false, asked: None, said: None, figures: Figures::default() }
    }

    /// How the game runs by now.
    pub(super) fn knows(&mut self, figures: Figures) {
        self.figures = figures;
    }

    /// The settings as they are by now. The player stays where they are.
    pub(super) fn renew(&mut self, leaves: Vec<Leaf>) {
        self.places.resize(leaves.len(), (0, 0));
        self.leaves = leaves;
        self.leaf = self.leaf.min(self.leaves.len().saturating_sub(1));
        for (leaf, place) in self.leaves.iter().zip(&mut self.places) {
            place.0 = place.0.min(leaf.items.len().saturating_sub(1));
        }
        self.changed = None;
    }

    /// How it went with a change.
    pub(super) fn went(&mut self, key: &str, how: Result<(), String>) {
        let label = self.leaves.iter().flat_map(|leaf| &leaf.items).find(|item| item.key == key).map_or("", |item| item.label);
        let here = self.item().filter(|item| item.key == key).map(|item| item.when.unwrap_or_default());
        self.said = match (how, here) {
            (Err(why), _) => Some((format!("{label}: {why}"), BAD)),
            (Ok(()), Some(when)) => Some((format!("Kept. {when}").trim_end().to_owned(), GOOD)),
            // (The player has gone on already.)
            (Ok(()), None) => return,
        };
    }

    /// Something is wrong that the player should know of.
    pub(super) fn tells(&mut self, wrong: String) {
        self.said = Some((wrong, BAD));
    }

    /// Something else came of a change of `key`, which the player should know of; and when the change counts, if that is not at once.
    pub(super) fn adds(&mut self, key: &str, what: &str) {
        let when = self.leaves.iter().flat_map(|leaf| &leaf.items).find(|item| item.key == key).and_then(|item| item.when);
        self.said = Some((format!("{} {what}", when.unwrap_or_default()).trim_start().to_owned(), GOOD));
    }

    /// What came of something the player had told it to do.
    pub(super) fn says(&mut self, how: Result<String, String>) {
        self.said = Some(match how {
            Ok(what) => (what, GOOD),
            Err(why) => (why, BAD),
        });
    }

    /// The next key is for a control.
    pub(super) fn listens(&self) -> bool {
        self.listening
    }

    fn item(&mut self) -> Option<&mut Item> {
        let at = self.places.get(self.leaf)?.0;
        self.leaves.get_mut(self.leaf)?.items.get_mut(at)
    }

    /// The value that nobody knows of yet, if it has stood long enough.
    pub(super) fn due(&mut self, now: Instant) -> Option<Act> {
        self.changed.filter(|&since| now.saturating_duration_since(since) >= RESTS)?;
        self.settle()
    }

    /// ... or at once.
    pub(super) fn settle(&mut self) -> Option<Act> {
        self.changed.take()?;
        let item = self.item()?;
        if let Is::One { at, .. } = item.is { Some(Act::Set { key: item.key, to: at }) } else { None }
    }

    pub(super) fn act(&mut self, what: Do, now: Instant) -> Vec<Act> {
        let mut acts = Vec::new();
        if what == Do::Usual {
            self.changed = None;
        } else if !matches!(what, Do::Left | Do::Right | Do::Enter) {
            acts.extend(self.settle());
        }
        self.said = None;
        let meant = self.asked.take() == Some(what);
        match what {
            Do::Up | Do::Down => self.go(what == Do::Down),
            Do::LeafBefore | Do::LeafAfter => {
                let n = self.leaves.len().max(1);
                self.leaf = (self.leaf + if what == Do::LeafAfter { 1 } else { n - 1 }) % n;
            }
            Do::Back => acts.push(Act::Close),
            Do::Usual => acts.extend(self.usual()),
            Do::AllUsual => {
                let chosen = |item: &Item| item.usual && matches!(item.is, Is::One { at: 1.., .. });
                let keys: Vec<_> = self.leaves.get(self.leaf).into_iter().flat_map(|leaf| &leaf.items).filter(|item| chosen(item)).map(|item| item.key).collect();
                if meant && !keys.is_empty() {
                    acts.push(Act::Usual(keys));
                } else if !keys.is_empty() {
                    self.asks(what, say("look.reset.text", "The settings in this tab will be set back to their defaults."));
                }
            }
            Do::Enter if !meant && let Some(asks) = self.item().and_then(|item| item.asks) => self.asks(what, asks),
            Do::Left | Do::Right | Do::Enter => acts.extend(self.turn(what, now)),
        }
        acts
    }

    /// The player has to do the same again before it is done.
    fn asks(&mut self, what: Do, asks: &str) {
        let again = if what == Do::Enter { "Enter" } else { "F" };
        self.said = Some((format!("{again}: {asks}"), WARN));
        self.asked = Some(what);
    }

    /// The item the player is at is as if they had said nothing.
    fn usual(&mut self) -> Option<Act> {
        let item = self.item().filter(|item| item.usual)?;
        match &mut item.is {
            Is::One { at, .. } if *at > 0 => {
                *at = 0;
                Some(Act::Set { key: item.key, to: 0 })
            }
            _ => None,
        }
    }

    fn go(&mut self, down: bool) {
        let (Some(leaf), Some((at, top))) = (self.leaves.get(self.leaf), self.places.get_mut(self.leaf)) else { return };
        let n = leaf.items.len().max(1);
        *at = (*at + if down { 1 } else { n - 1 }) % n;
        *top = (*top).clamp((*at + 1).saturating_sub(LINES), *at);
    }

    /// Something is done to the item the player is at.
    fn turn(&mut self, what: Do, now: Instant) -> Option<Act> {
        let item = self.item()?;
        let key = item.key;
        match &mut item.is {
            Is::One { of, at } => {
                let n = of.len().max(1);
                *at = (*at + if what == Do::Left { n - 1 } else { 1 }) % n;
                self.changed = Some(now);
                None
            }
            Is::Key(_) if what == Do::Enter => {
                self.listening = true;
                Some(Act::Listen(true))
            }
            Is::Does if what == Do::Enter => Some(Act::Told(key)),
            Is::Fixed { by, .. } => {
                let said = say("menu.note.fixed_by_env", "Fixed by {0} in the environment: not changed here.").replace("{0}", by);
                self.said = Some((said, BAD));
                None
            }
            Is::Key(_) | Is::Does | Is::Shown(_) => None,
        }
    }

    /// The key that was waited for: a key's or a mouse button's number.
    pub(super) fn heard(&mut self, vk: u8) -> Vec<Act> {
        self.listening = false;
        let mut acts = vec![Act::Listen(false)];
        match (self.item().map(|item| item.key), vk) {
            (_, ESCAPE) => self.said = Some(("It stays as it was.".into(), GOOD)),
            (Some(key), DELETE) => acts.push(Act::Bind { key, to: None }),
            (Some(key), vk) => acts.push(Act::Bind { key, to: Some(vk) }),
            (None, _) => {}
        }
        acts
    }

    pub(super) fn page(&self) -> Page {
        const WIDTH: f32 = px(1420.0);
        const MARGIN: f32 = px(26.0);
        const TOP: f32 = px(76.0);
        const FOOT: f32 = px(50.0);
        /// Where the lines end, and what there is to say of them begins.
        const LINE: f32 = px(944.0);
        const BESIDE: f32 = MARGIN + LINE + px(30.0);
        const WIDE: f32 = WIDTH - MARGIN - BESIDE;
        const EACH: f32 = px(51.0);
        let mut p = Page::wide(WIDTH);
        let y = p.more(TOP);
        p.fill([0.0, y], [WIDTH, TOP], HEAD);
        p.marks.push(Mark::Logo { at: [MARGIN, y + px(14.0)], high: px(46.0) });
        let rate = self.figures.frame.filter(|&ms| ms > 0.0).map(|ms| 1000.0 / ms * self.figures.shown.unwrap_or(1.0));
        let right = if let Some(rate) = rate {
            p.words([WIDTH - MARGIN - px(34.0), y + px(8.0)], [px(34.0), px(58.0)], "FPS", How::of(QUIET).em(0.8).at(Side::Right));
            p.words([WIDTH - MARGIN - px(124.0), y], [px(86.0), px(70.0)], format!("{rate:.0}"), How::of(VALUE).em(1.8).bold().at(Side::Right));
            px(120.0)
        } else {
            0.0
        };
        // (Some languages have long words: then the names of the pages are smaller, so that all of them are seen.)
        let left = MARGIN + px(46.0) * LOGO + px(18.0);
        let widths: Vec<f32> = self.leaves.iter().map(|leaf| 0.58 * wide(leaf.name) + 1.5).collect();
        let em = ((WIDTH - MARGIN - right - left) / widths.iter().sum::<f32>()).min(1.0);
        let mut x = left;
        for (i, (leaf, width)) in self.leaves.iter().zip(&widths).enumerate() {
            let width = width * em;
            let this = i == self.leaf;
            if this {
                p.round([x, y + px(18.0)], [width, px(38.0)], [ACCENT, VALUE], 0.5);
            }
            let how = How::of(if this { DARK } else { QUIET }).em(em * 0.96).bold().at(Side::Middle);
            p.words([x, y + px(18.0)], [width, px(38.0)], leaf.name, how);
            x += width;
        }
        let waves = |i: i32| 0.5 + 0.22 * (i as f32 * 0.31).sin() + 0.16 * (i as f32 * 0.13 + 1.0).sin();
        p.marks.push(Mark::Graph { at: [0.0, TOP - px(8.0)], size: [WIDTH, px(16.0)], numbers: (0..=240).map(waves).collect(), top: 1.0, lines: vec![], filled: false });
        let from = p.more(px(24.0)) + px(24.0);
        let (items, (at, top)) = match (self.leaves.get(self.leaf), self.places.get(self.leaf)) {
            (Some(leaf), Some(&place)) => (&leaf.items[..], place),
            _ => (&[][..], (0, 0)),
        };
        for line in 0..LINES {
            let y = p.more(EACH);
            let Some(item) = items.get(top + line) else { continue };
            let this = top + line == at;
            if this {
                p.round([MARGIN, y], [LINE, EACH], [CHOSEN, SHADE], 0.6);
                p.round([MARGIN, y + px(6.0)], [px(4.0), EACH - px(12.0)], [ACCENT; 2], 0.1);
            } else {
                p.fill([MARGIN, y + EACH - 0.06], [LINE, 0.06], CARD);
            }
            let label = How::of(if this { TEXT } else { QUIET }).em(1.06);
            p.words([MARGIN + 1.0, y], [LINE - px(350.0), EACH], item.label, if this { label.bold() } else { label });
            self.value(&mut p, item, this, [MARGIN + LINE - px(316.0), y], [px(300.0), EACH]);
        }
        // How far along the page is, beside the lines.
        if items.len() > LINES {
            let (all, high) = (LINES as f32 * EACH, items.len() as f32);
            let x = MARGIN + LINE + px(10.0);
            p.round([x, from], [px(4.0), all], [CARD; 2], 0.12);
            p.round([x, from + all * top as f32 / high], [px(4.0), all * LINES as f32 / high], [EDGE; 2], 0.12);
        }
        p.more(px(18.0));
        // Beside them: the card's memory, and what there is to say of the option.
        let mut beside = Page::wide(WIDTH);
        beside.more(from);
        if self.figures.card_memory.is_some() {
            beside.round([BESIDE, from], [WIDE, px(76.0)], [CARD; 2], 0.7);
            beside.more(px(14.0));
            self.figures.memory(&mut beside, BESIDE + px(20.0), WIDE - px(40.0), false);
            beside.size[1] = from + px(92.0);
        }
        let (x, inside, y) = (BESIDE + px(20.0), WIDE - px(40.0), beside.size[1]);
        let item = items.get(at);
        beside.round([BESIDE, y], [WIDE, from + LINES as f32 * EACH - y], [CARD; 2], 0.7);
        beside.more(px(14.0));
        let y = beside.more(px(54.0));
        beside.words([x, y], [inside, px(54.0)], item.map_or("", |i| i.label), How::of(TEXT).em(1.24).bold().wrap());
        let end = from + LINES as f32 * EACH;
        let y = beside.more(px(8.0)) + px(4.0);
        beside.words([x, y], [inside, end - px(186.0) - y], item.map_or("", |i| &i.about), How::of(TEXT).em(0.94).wrap());
        let when = item.and_then(|i| i.when);
        if let Some((text, colour)) = self.said.clone().or_else(|| when.map(|when| (when.to_owned(), VALUE))) {
            beside.words([x, end - px(180.0)], [inside, px(92.0)], text, How::of(colour).em(0.94).wrap());
        }
        let usual = item.filter(|i| i.usual).and_then(|i| if let Is::One { of, .. } = &i.is { of.first()?.split_once('(').map(|(_, v)| v.trim_end_matches(')').to_owned()) } else { None });
        for (n, (what, value)) in [("Applies", when.map_or("Now", |_| "See above").to_owned()), ("Default", usual.unwrap_or_default())].into_iter().enumerate() {
            if item.is_none() || value.is_empty() {
                continue;
            }
            let y = end - px(80.0) + px(30.0) * n as f32;
            beside.words([x, y], [inside, px(30.0)], what, How::of(QUIET).em(0.94));
            beside.words([x + 5.0, y], [inside - 5.0, px(30.0)], value, How::of(TEXT).em(0.94).bold().at(Side::Right));
        }
        p.marks.extend(beside.marks);
        let y = p.more(FOOT);
        p.fill([0.0, y], [WIDTH, FOOT], HEAD);
        let count = if items.is_empty() { VERSION.to_owned() } else { format!("{VERSION}   {} / {}", at + 1, items.len()) };
        p.words([MARGIN, y], [px(300.0), FOOT], count, How::of(QUIET).em(0.9));
        let [change, page, close] =
            [("look.foot.select", "Select"), ("look.foot.switch_tab", "Switch tab"), ("look.foot.back", "Back")].map(|(key, ours)| say(key, ours));
        let one = say("look.foot.reset_default", "Reset to default");
        let whole = say("look.foot.reset_all", "Reset all");
        let keys: &[(&str, &str)] = match item.map(|i| &i.is) {
            _ if self.listening => &[("Esc", "as it was"), ("Delete", "no key")],
            Some(Is::Key(_)) => &[("Enter", "another key"), ("Tab", page), ("Esc", close)],
            Some(Is::Does) => &[("Enter", change), ("Tab", page), ("Esc", close)],
            Some(Is::Shown(_)) => &[("Tab", page), ("Esc", close)],
            _ if item.is_some_and(|i| i.usual) => &[("Left/Right", change), ("X", one), ("F", whole), ("Tab", page), ("Esc", close)],
            _ => &[("Left/Right", change), ("Tab", page), ("Esc", close)],
        };
        let mut x = WIDTH - MARGIN;
        for (key, does) in keys.iter().rev() {
            let (says, chip) = (0.5 * wide(does) + 0.6, 0.5 * wide(key) + 0.9);
            x -= says;
            p.words([x, y], [says + 1.0, FOOT], *does, How::of(QUIET).em(0.9));
            x -= chip + 0.4;
            p.round([x, y + px(13.0)], [chip, px(24.0)], [EDGE; 2], 0.35);
            p.round([x + 0.07, y + px(13.0) + 0.07], [chip - 0.14, px(24.0) - 0.14], [CARD; 2], 0.3);
            p.words([x, y + px(13.0)], [chip, px(24.0)], *key, How::of(TEXT).em(0.8).bold().at(Side::Middle));
            x -= 1.2;
        }
        p
    }

    /// What an option is, at the right of its line.
    fn value(&self, p: &mut Page, item: &Item, this: bool, at: [f32; 2], size: [f32; 2]) {
        let ([x, y], [width, high]) = (at, size);
        let plain = |p: &mut Page, text: String, colour: Colour| p.words(at, size, text, How::of(colour).bold().at(Side::Right));
        let (of, n) = match &item.is {
            _ if this && self.listening => return plain(p, "press a key or a mouse button".into(), WARN),
            Is::Key(key) => return plain(p, key.clone(), VALUE),
            Is::Does => return plain(p, "Enter".into(), if this { TEXT } else { QUIET }),
            Is::Shown(value) | Is::Fixed { value, .. } => return plain(p, value.clone(), QUIET),
            Is::One { of, at } => (of, *at),
        };
        // (What nobody chose stands back.)
        let chosen = n > 0 || !item.usual;
        let usual = |p: &mut Page| if !chosen { p.words(at, [width - px(70.0), high], say("menu.value.default", "default"), How::of(QUIET).em(0.82).at(Side::Right)) };
        match Looks::of(of, n, item.usual) {
            Looks::Switch(on) => {
                let (from, middle) = (x + width - px(54.0), y + (high - px(29.0)) / 2.0);
                p.round([from, middle], [px(54.0), px(29.0)], if on { RUM } else { [LINE_OFF; 2] }, 1.0);
                p.round([from + px(if on { 29.0 } else { 4.0 }), middle + px(4.0)], [px(21.0); 2], [if on { DARK } else { QUIET }; 2], 1.0);
                usual(p);
            }
            Looks::Slider(part, text) => {
                let (long, middle) = (width - px(80.0), y + high / 2.0);
                p.bar([x, middle - px(3.0)], [long, px(6.0)], part, RUM);
                p.round([x + long * part - px(9.0), middle - px(9.0)], [px(18.0); 2], [if chosen { TEXT } else { QUIET }; 2], 1.0);
                p.words([x + long, y], [width - long, high], text, How::of(if chosen { VALUE } else { QUIET }).bold().at(Side::Right));
            }
            Looks::Pick(many, n) => {
                let (upper, tall) = (y + px(4.0), high - px(8.0));
                p.round([x, upper], [width, tall], [HEAD; 2], 0.6);
                let dashes = (2..=9).contains(&many);
                let how = How::of(if chosen { VALUE } else { TEXT }).em(0.94).bold().at(Side::Middle);
                p.words([x + 1.4, upper], [width - 2.8, if dashes { tall - px(8.0) } else { tall }], of.get(n).cloned().unwrap_or_default(), how);
                if dashes {
                    let from = x + (width - many as f32 * px(19.0) + px(4.0)) / 2.0;
                    for i in 0..many {
                        p.round([from + i as f32 * px(19.0), upper + tall - px(9.0)], [px(15.0), px(3.0)], [if i == n { VALUE } else { LINE_OFF }; 2], 0.1);
                    }
                }
                if this {
                    p.words([x + 0.5, upper - 0.1], [1.2, tall], "\u{2039}", How::of(ACCENT).em(1.4).bold());
                    p.words([x + width - 1.7, upper - 0.1], [1.2, tall], "\u{203a}", How::of(ACCENT).em(1.4).bold().at(Side::Right));
                }
            }
        }
    }
}

/// Words on the rum's own colour; the end of the chosen line; a switch that is off.
const DARK: Colour = [0x22, 0x10, 0x04];
const SHADE: Colour = [0x26, 0x24, 0x18];
const LINE_OFF: Colour = [0x2b, 0x55, 0x58];

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &'static str, is: Is) -> Item {
        let usual = matches!(is, Is::One { .. });
        Item { key, label: key, about: format!("about {key}"), when: None, usual, asks: None, is }
    }

    fn one(key: &'static str, n: usize) -> Item {
        item(key, Is::One { of: (0..n).map(|i| format!("{key}{i}")).collect(), at: 0 })
    }

    fn menu() -> Menu {
        let keys = vec![item("Jump", Is::Key("Space".into())), item("back", Is::Does), item("set", Is::Fixed { value: "on".into(), by: "LARP_SET" })];
        let many: Vec<Item> = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p"].into_iter().map(|k| one(k, 3)).collect();
        Menu::new(vec![Leaf { name: "Picture", items: many }, Leaf { name: "Keys", items: keys }])
    }

    #[test]
    fn a_value_counts_once_it_stands_or_the_player_goes_on() {
        let (mut m, t) = (menu(), Instant::now());
        let later = |ms| t + Duration::from_millis(ms);
        assert_eq!(m.act(Do::Right, t), []);
        assert_eq!(m.act(Do::Right, later(200)), []);
        assert!(m.changed.is_some() && m.page().text().contains(&"a2"));
        assert_eq!(m.due(later(400)), None, "not that long since the last key");
        assert_eq!(m.due(later(700)), Some(Act::Set { key: "a", to: 2 }));
        assert_eq!((m.due(later(9000)), m.changed.is_some()), (None, false));
        // Round and round; and whoever goes on has made up their mind.
        assert_eq!(m.act(Do::Right, later(1000)), []);
        assert_eq!(m.act(Do::Left, later(1100)), []);
        assert_eq!(m.act(Do::Down, later(1200)), [Act::Set { key: "a", to: 2 }]);
        assert_eq!(m.act(Do::Left, later(1300)), []);
        assert_eq!(m.act(Do::Back, later(1400)), [Act::Set { key: "b", to: 2 }, Act::Close]);
        assert_eq!(m.act(Do::LeafAfter, later(1500)), []);
    }

    #[test]
    fn a_value_is_a_switch_a_slider_or_one_of_several() {
        let of = |all: &[&str], at| Looks::of(&all.iter().map(ToString::to_string).collect::<Vec<_>>(), at, !all.first().is_some_and(|first| *first == "off"));
        let switch = ["default (on)", "off", "on"];
        assert_eq!([0, 1, 2].map(|at| of(&switch, at)), [Looks::Switch(true), Looks::Switch(false), Looks::Switch(true)]);
        assert_eq!([0, 1].map(|at| of(&["off", "on"], at)), [Looks::Switch(false), Looks::Switch(true)]);
        // (Nobody knows what it is if the player says nothing: then it is no switch.)
        assert_eq!(of(&["default", "off", "on"], 0), Looks::Pick(3, 0));
        let numbers = ["default (50%)", "0%", "25%", "50%", "75%", "100%"];
        assert_eq!([0, 1, 5].map(|at| of(&numbers, at)), [Looks::Slider(0.5, "50%".into()), Looks::Slider(0.0, "0%".into()), Looks::Slider(1.0, "100%".into())]);
        assert_eq!(of(&["default (low)", "low", "high"], 2), Looks::Pick(3, 2));
        assert_eq!(of(&[], 0), Looks::Pick(0, 0));
    }

    #[test]
    fn the_page_moves_along_with_the_player() {
        let (mut m, t) = (menu(), Instant::now());
        let seen = |m: &Menu| m.page().marks.iter().filter_map(|m| if let Mark::Words { at, text, .. } = m { (at[0] < 10.0).then(|| text.clone()) } else { None }).filter(|t| t.len() == 1 && t.is_ascii()).collect::<String>();
        assert_eq!(seen(&m), "abcdefghijkl");
        for _ in 0..12 {
            m.act(Do::Down, t);
        }
        assert_eq!((seen(&m).as_str(), m.item().unwrap().key), ("bcdefghijklm", "m"));
        for _ in 0..4 {
            m.act(Do::Down, t);
        }
        assert_eq!((seen(&m).as_str(), m.item().unwrap().key), ("abcdefghijkl", "a"), "the first follows the last");
        m.act(Do::Up, t);
        assert_eq!((seen(&m).as_str(), m.item().unwrap().key), ("efghijklmnop", "p"));
        assert!(m.page().text().iter().any(|t| t.ends_with("16 / 16")));
        // Fewer of them: nobody stands beside the page.
        let mut fewer = menu().leaves;
        fewer[0].items.truncate(3);
        m.renew(fewer);
        assert_eq!(m.item().unwrap().key, "c");
        m.renew(Vec::new());
        assert!(m.item().is_none() && m.act(Do::Down, t).is_empty() && m.act(Do::Right, t).is_empty());
        m.page();
    }

    #[test]
    fn a_control_gets_the_next_key() {
        let (mut m, t) = (menu(), Instant::now());
        m.act(Do::LeafAfter, t);
        assert_eq!(m.act(Do::Right, t), [], "only Enter begins that");
        assert_eq!(m.act(Do::Enter, t), [Act::Listen(true)]);
        assert!(m.listens() && m.page().text().contains(&"press a key or a mouse button"));
        assert_eq!(m.heard(b'E'), [Act::Listen(false), Act::Bind { key: "Jump", to: Some(b'E') }]);
        assert!(!m.listens());
        m.act(Do::Enter, t);
        assert_eq!(m.heard(DELETE), [Act::Listen(false), Act::Bind { key: "Jump", to: None }]);
        m.act(Do::Enter, t);
        assert_eq!(m.heard(ESCAPE), [Act::Listen(false)]);
        m.act(Do::Down, t);
        assert_eq!(m.act(Do::Enter, t), [Act::Told("back")]);
        // What the environment says stays.
        m.act(Do::Down, t);
        assert_eq!(m.act(Do::Right, t), []);
        assert!(m.changed.is_none() && m.page().text().iter().any(|t| t.contains("LARP_SET")));
        // The one that does something is told by Enter alone, and the last page is followed by the first.
        m.act(Do::Up, t);
        assert_eq!(m.act(Do::Left, t), []);
        m.act(Do::LeafAfter, t);
        assert_eq!(m.item().unwrap().key, "a");
    }

    #[test]
    fn what_went_wrong_is_said_until_the_next_key() {
        let (mut m, t) = (menu(), Instant::now());
        m.leaves[0].items[0].when = Some("from the next start on");
        assert!(m.page().text().contains(&"from the next start on"));
        m.went("a", Err("the disk is full".into()));
        let page = m.page();
        assert!(page.text().contains(&"a: the disk is full") && !page.text().contains(&"from the next start on"));
        m.act(Do::Down, t);
        assert!(!m.page().text().contains(&"a: the disk is full"));
        // It went well: that is said where the player is, not of what they have left.
        m.went("a", Ok(()));
        assert!(m.said.is_none());
        m.went("b", Ok(()));
        assert!(m.page().text().contains(&"Kept."));
        m.act(Do::Up, t);
        m.went("a", Ok(()));
        assert!(m.page().text().contains(&"Kept. from the next start on"));
        // What was changed along with it does not hide that, also where the player has gone on.
        m.adds("a", "Also set: b.");
        assert!(m.page().text().contains(&"from the next start on Also set: b."));
        m.act(Do::Down, t);
        m.adds("a", "Also set: b.");
        assert!(m.page().text().contains(&"from the next start on Also set: b."));
        m.adds("b", "Also set: a.");
        assert!(m.page().text().contains(&"Also set: a."));
    }

    #[test]
    fn one_option_or_a_whole_page_goes_back_to_what_is_usual() {
        let (mut m, t) = (menu(), Instant::now());
        // It is that already: there is nothing to do.
        assert_eq!((m.act(Do::Usual, t), m.act(Do::AllUsual, t), m.said.is_none()), (vec![], vec![], true));
        m.act(Do::Right, t);
        assert_eq!(m.act(Do::Usual, t), [Act::Set { key: "a", to: 0 }], "at once, and what was not told yet is forgotten");
        assert!(m.changed.is_none());
        for key in ["a", "b"] {
            m.act(Do::Right, t);
            assert_eq!(m.act(Do::Down, t), [Act::Set { key, to: 1 }]);
        }
        // All of them: only whoever says it twice means it.
        assert_eq!(m.act(Do::AllUsual, t), []);
        assert!(m.page().text().iter().any(|t| t.starts_with("F: ")));
        assert_eq!(m.act(Do::Up, t), []);
        assert_eq!(m.act(Do::AllUsual, t), []);
        assert_eq!(m.act(Do::AllUsual, t), [Act::Usual(vec!["a", "b"])]);
        // Keys are none of those.
        m.act(Do::LeafAfter, t);
        assert_eq!((m.act(Do::Usual, t), m.act(Do::AllUsual, t)), (vec![], vec![]));
    }

    #[test]
    fn what_cannot_be_undone_asks_first() {
        let (mut m, t) = (menu(), Instant::now());
        m.leaves[1].items[1].asks = Some("really?");
        m.act(Do::LeafAfter, t);
        m.act(Do::Down, t);
        assert_eq!(m.act(Do::Enter, t), []);
        assert!(m.page().text().contains(&"Enter: really?"));
        assert_eq!(m.act(Do::Up, t), []);
        m.act(Do::Down, t);
        assert_eq!((m.act(Do::Enter, t), m.act(Do::Enter, t)), (vec![], vec![Act::Told("back")]));
    }
}
