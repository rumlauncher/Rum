//! How the game runs, in a corner of the picture: how long its frames take, and what they cost the PC. What the panel says, and in which order, is as in
//! Vodka Continued's (`larp-overlay/src/perf`, GPL-3.0-or-later), so that whoever knows that one knows this one. Rings, a column
//! for each thread and the delay in parts are as in CNF's, whose picture we saw; the code is ours.
use super::page::*;

/// The numbers. Whatever is not known has no line.
#[derive(Clone, Default, Debug)]
pub(super) struct Figures {
    /// How long a frame took on average in the last second (milliseconds, as all of them here).
    pub(super) frame: Option<f32>,
    /// How many pictures the screen shows for each of them, with others put between.
    pub(super) shown: Option<f32>,
    /// What makes the pictures as large as the output, if it is not the engine itself, and the size they are drawn in.
    pub(super) maker: Option<[String; 2]>,
    /// ... on average the slowest hundredth of the frames of the last minute, the slowest thousandth, and the longest.
    pub(super) slow: Option<[f32; 3]>,
    /// How long what the player does is on its way to the screen: in the update, until its picture is drawn, on the card, all as Reflex measured it, and
    /// after it, as good as that can be known.
    pub(super) delay: Option<[f32; 4]>,
    /// The last frames, one after the other.
    pub(super) last: Vec<f32>,
    /// How busy the graphics card is (percent), and its memory: what the game has of it, and what it may have.
    pub(super) card: Option<f32>,
    /// How warm it is (degrees Celsius).
    pub(super) warm: Option<i32>,
    pub(super) card_memory: Option<[u64; 2]>,
    /// How busy the processor is: with the game, with everything.
    pub(super) processor: Option<[f32; 2]>,
    /// How busy each of the processor's threads is, from 0 to 1.
    pub(super) cores: Vec<f32>,
    /// What the card and the processor are called.
    pub(super) names: [Option<String>; 2],
    /// How busy the one of the game's threads is that has the most to do, in percent.
    pub(super) busiest: Option<f32>,
    /// Ordinary memory: what the game has, what is free, and all there is.
    pub(super) memory: Option<[u64; 3]>,
    /// Pipelines that are being made, and those that are.
    pub(super) waiting: u64,
    pub(super) made: Option<u64>,
    /// How large the picture is on the screen.
    pub(super) output: Option<[u32; 2]>,
    /// All of the card's memory; what the renderer has of it ([`KINDS`]); and ordinary memory that the card reads, with how much of that it may have.
    pub(super) card_has: Option<u64>,
    pub(super) kinds: Option<[u64; 4]>,
    pub(super) beside: Option<[u64; 2]>,
    /// Bytes that are copied to the card for a frame.
    pub(super) copied: Option<f32>,
    /// What holds the game back, and what helps.
    pub(super) advice: Option<Advice>,
}

/// Frames in the graph.
const COLUMNS: usize = 200;

/// What the renderer has of the card's memory, and the colours of it; the rest is of others (DLSS, Ray Reconstruction, the driver).
const KINDS: [(&str, Colour); 5] =
    [("Textures", VALUE), ("Pictures", ACCENT), ("Buffers", [0x9a, 0x5a, 0x2a]), ("Ray tracing", [0xd6, 0x70, 0x22]), ("Other", OTHER)];

/// What holds the game back, what helps, and whether it is bad.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Advice {
    pub(super) what: &'static str,
    /// ... in two words.
    pub(super) short: &'static str,
    pub(super) helps: &'static str,
    pub(super) bad: bool,
}

impl Figures {
    /// What the times of the last minute's frames say, the oldest first.
    pub(super) fn of_frames(times: &[f32]) -> Figures {
        let mut second = 0.0;
        let recent = times.iter().rev().take_while(|&&t| {
            let within = second < 1000.0;
            second += t;
            within
        });
        let recent: Vec<_> = recent.copied().collect();
        let mean = |of: &[f32]| of.iter().sum::<f32>() / of.len() as f32;
        let mut sorted = times.to_vec();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let slowest = |part: usize| mean(&sorted[..sorted.len().div_ceil(part)]);
        Figures {
            frame: (!recent.is_empty()).then(|| mean(&recent)),
            slow: (!sorted.is_empty()).then(|| [slowest(100), slowest(1000), sorted[0]]),
            last: times[times.len().saturating_sub(COLUMNS)..].to_vec(),
            ..Figures::default()
        }
    }

    /// What to tell the player of these numbers. (After Vodka Continued's `Limiter`.)
    pub(super) fn limit(&self) -> Advice {
        let of = |what, short, helps, bad| Advice { what, short, helps, bad };
        let full = self.card_memory.map_or(0.0, |[has, may]| has as f32 / may.max(1) as f32);
        match (self.card.unwrap_or(0.0), self.busiest.unwrap_or(0.0)) {
            _ if full > 1.0 => of("The card's memory is full", "VRAM full", "Lower the textures, or close programs.", true),
            _ if self.waiting > 20 => of("Preparing shaders", "Shaders", "It stutters less once this is done.", false),
            _ if full > 0.95 => of("The card's memory is nearly full", "VRAM nearly full", "Lower the textures if the game begins to stutter.", false),
            (93.0.., _) => of("The graphics card is the limit", "GPU limit", "Lower the upscaling mode one step, or shadows.", false),
            (_, 90.0..) => of("The processor is the limit", "CPU limit", "Lower crowd and traffic density.", false),
            _ => of("Nothing is at its limit", "No limit", "There is room for more quality.", false),
        }
    }

    /// The panel: all of it, or only how fast the game runs (`more`: with the card's memory).
    pub(super) fn page(&self, all: bool, more: bool) -> Page {
        if all { self.whole() } else { self.short(more) }
    }

    /// The pictures a second on the screen, and the engine's own if there are others between them.
    fn rates(&self) -> (String, Option<String>) {
        let rate = self.frame.filter(|&ms| ms > 0.0).map(|ms| 1000.0 / ms);
        let whole = |n: f32| format!("{n:.0}");
        match (rate, self.shown) {
            (Some(rate), Some(each)) => (whole(rate * each), Some(whole(rate))),
            (Some(rate), None) => (whole(rate), None),
            _ => ("-".into(), None),
        }
    }

    /// The pictures a second, large, from this height on.
    fn rate(&self, p: &mut Page, y: f32) {
        const LETTERS: f32 = 3.5;
        let (shown, real) = self.rates();
        let width = wide(&shown) * LETTERS * 0.96;
        p.words([MARGIN - 0.1, y], [width + 1.0, HIGH], shown, How::of(VALUE).em(LETTERS).bold());
        let x = MARGIN + width + 0.6;
        let Some(real) = real else {
            return p.words([x, y + px(30.0)], [4.0, px(24.0)], "FPS", How::of(TEXT).bold());
        };
        p.words([x, y + px(10.0)], [4.0, px(22.0)], "FPS", How::of(TEXT).bold());
        let width = wide(&real);
        p.words([x, y + px(31.0)], [width, px(22.0)], real, How::of(TEXT).bold());
        p.words([x + width + 0.25, y + px(31.0)], [3.0, px(22.0)], "real", How::of(QUIET));
    }

    /// The small one: how fast the game runs, and how full the card is.
    fn short(&self, more: bool) -> Page {
        let memory = self.card_memory.filter(|_| more);
        let width = wide(&self.rates().0) * 3.4 + 2.0 * MARGIN + if self.shown.is_some() { 5.0 } else { 3.4 };
        let mut p = Page::wide(width + if memory.is_some() { 6.6 } else { 0.0 });
        let y = p.more(HIGH + px(12.0)) + px(6.0);
        self.rate(&mut p, y);
        if let Some([has, may]) = memory {
            let room = |y| ([width, y], [6.6 - MARGIN, px(22.0)]);
            let (at, size) = room(y + px(10.0));
            p.words(at, size, gigabytes(has), How::of(full(has as f32 / may.max(1) as f32)).bold().at(Side::Right));
            let (at, size) = room(y + px(31.0));
            p.words(at, size, format!("VRAM of {:.1}", gb(may)), How::of(QUIET).em(0.9).at(Side::Right));
        }
        p
    }

    /// Everything there is to say.
    fn whole(&self) -> Page {
        let mut p = Page::wide(WIDTH);
        let y = p.more(px(40.0));
        p.fill([0.0, y], [WIDTH, px(40.0)], HEAD);
        p.marks.push(Mark::Logo { at: [MARGIN, y + px(8.0)], high: px(25.0) });
        p.words([MARGIN, y], [INSIDE, px(40.0)], VERSION, How::of(QUIET).em(0.9).at(Side::Right));
        let y = p.more(HIGH + px(4.0)) + px(3.0);
        self.rate(&mut p, y);
        p.words([MARGIN, y + px(5.0)], [INSIDE, px(28.0)], time(self.frame), How::of(TEXT).em(1.3).bold().at(Side::Right));
        if let Some(Advice { short, bad, .. }) = self.advice {
            let (long, y) = (0.94 * wide(short) + 1.2, y + px(37.0));
            p.round([MARGIN + INSIDE - long, y], [long, px(21.0)], [if bad { [0x52, 0x1c, 0x1c] } else { CHOSEN }; 2], px(10.5));
            p.words([MARGIN + INSIDE - long, y], [long, px(21.0)], short, How::of(if bad { BAD } else { VALUE }).em(0.84).bold().at(Side::Middle));
        }
        if let Some([maker, drawn]) = &self.maker {
            let y = p.more(px(26.0));
            let size = self.output.map_or(drawn.clone(), |[w, h]| format!("{drawn} to {w} x {h}"));
            p.words([MARGIN, y], [INSIDE, px(26.0)], size, How::of(QUIET).em(0.92));
            let maker = maker.replace("Ray Reconstruction", "DLSS RR");
            let badge = self.shown.map_or(maker.clone(), |each| format!("{maker} \u{b7} FG {each:.0}x"));
            p.words([MARGIN, y], [INSIDE, px(26.0)], badge, How::of(TEXT).em(0.92).at(Side::Right));
        }
        self.graph(&mut p);
        if let Some([hundredth, thousandth, longest]) = self.slow {
            let y = p.more(px(45.0));
            let rate = |ms: f32| if ms > 0.0 { format!("{:.0}", 1000.0 / ms) } else { "-".into() };
            let all = [("1% low", rate(hundredth)), ("0.1% low", rate(thousandth)), ("Longest, last minute", time(Some(longest)))];
            for ((what, value), x) in all.into_iter().zip([0.0, 0.27, 0.54]) {
                let x = MARGIN + INSIDE * x;
                p.words([x, y], [px(162.0), px(20.0)], what, How::of(QUIET).em(0.9));
                p.words([x, y + px(20.0)], [px(140.0), px(24.0)], value, How::of(TEXT).em(1.08).bold());
            }
        }
        if let Some(parts) = self.delay {
            self.way(&mut p, parts);
        }
        if let Some(Advice { what, helps, bad, .. }) = self.advice {
            let y = p.more(px(60.0)) + px(4.0);
            p.round([MARGIN - 0.25, y], [INSIDE + 0.5, px(52.0)], [if bad { [0x52, 0x1c, 0x1c] } else { [0x33, 0x2b, 0x1a] }; 2], 0.6);
            p.words([MARGIN + 0.45, y + px(5.0)], [INSIDE - 0.9, px(21.0)], what, How::of(if bad { BAD } else { VALUE }).em(0.94).bold());
            p.words([MARGIN + 0.45, y + px(26.0)], [INSIDE - 0.9, px(20.0)], helps, How::of(TEXT).em(0.9));
        }
        let [card, processor] = &self.names;
        let warm = self.warm.map(|c| format!("{c}\u{b0}"));
        head(&mut p, "GPU", &card.iter().cloned().chain(warm).collect::<Vec<_>>().join(" \u{b7} "));
        let fills = self.card_memory.map(|[has, may]| has as f32 / may.max(1) as f32);
        let rings = [("Card", self.card.map(|n| n / 100.0), TEXT), ("VRAM", fills, full(fills.unwrap_or(0.0)))];
        let y = p.more(px(72.0));
        circles(&mut p, y, rings);
        let busy = if self.waiting > 0 { format!("{} queued", thousands(self.waiting)) } else { "none".into() };
        let copied = self.copied.map(|bytes| ("Copied per frame", format!("{:.1} MB", bytes / 1_048_576.0)));
        let made = self.made.map(|made| [("Pipelines", format!("{} ready", thousands(made))), ("In progress", busy)]);
        for (i, (what, value)) in copied.into_iter().chain(made.into_iter().flatten()).enumerate() {
            beside(&mut p, y + px(5.0 + 21.0 * i as f32), what, value, TEXT);
        }
        rule(&mut p);
        head(&mut p, "CPU", processor.as_deref().unwrap_or_default());
        let [game, everything] = self.processor.map_or([None; 2], |both| both.map(|n| Some(n / 100.0)));
        let y = p.more(px(72.0));
        circles(&mut p, y, [("Game", game, TEXT), ("Whole PC", everything, hot(everything))]);
        // A column for each of its threads.
        let (room, high) = (ASIDE[1] / self.cores.len().max(1) as f32, px(40.0));
        for (i, &part) in self.cores.iter().enumerate() {
            let (x, long) = (ASIDE[0] + room * i as f32, high * part.clamp(0.0, 1.0));
            p.round([x, y + px(3.0)], [room * 0.84, high], [LINE; 2], 0.12);
            if long > 0.1 {
                p.round([x, y + px(3.0) + high - long], [room * 0.84, long], [if part > 0.9 { VALUE } else { RUM[0] }; 2], 0.12);
            }
        }
        if let Some(busy) = self.busiest {
            beside(&mut p, y + px(49.0), "Busiest thread", format!("{busy:.0}%"), hot(Some(busy / 100.0)));
        }
        rule(&mut p);
        head(&mut p, "Memory", "");
        if self.card_memory.is_some() {
            self.memory(&mut p, MARGIN, INSIDE, true);
        }
        self.ordinary(&mut p);
        p.more(px(10.0));
        p
    }

    /// The last frames, and lines for sixty a second and for the slowest hundredth.
    fn graph(&self, p: &mut Page) {
        let high = px(74.0);
        let y = p.more(px(82.0)) + px(2.0);
        let numbers = [vec![0.0; COLUMNS - self.last.len().min(COLUMNS)], self.last.clone()].concat();
        let top = (self.last.iter().fold(0.0, |a: f32, &b| a.max(b)) * 1.15).clamp(40.0, 200.0);
        let sixty = 1000.0 / 60.0;
        let slow = self.slow.map(|[hundredth, ..]| hundredth).filter(|&ms| ms < top);
        p.round([MARGIN, y], [INSIDE, high], [HEAD; 2], 0.45);
        let lines = [sixty].into_iter().chain(slow).collect();
        p.marks.push(Mark::Graph { at: [MARGIN, y], size: [INSIDE, high], numbers, top, lines, filled: true });
        // (Each name stands above its line; the slowest's is left out where it would lie over the other.)
        let at = |ms: f32| y + high * (1.0 - ms / top) - px(16.0);
        let name = |p: &mut Page, ms: f32, what: &str, colour| p.words([MARGIN, at(ms)], [INSIDE - 0.4, px(16.0)], what, How::of(colour).em(0.74).bold().at(Side::Right));
        name(p, sixty, "60", QUIET);
        if let Some(ms) = slow.filter(|&ms| at(ms) >= y && (at(ms) - at(sixty)).abs() > px(14.0)) {
            name(p, ms, "1%", ACCENT);
        }
    }

    /// How long what the player does is on its way, and where.
    fn way(&self, p: &mut Page, parts: [f32; 4]) {
        const NAMES: [(&str, Colour); 4] = [("Update", VALUE), ("Drawing", ACCENT), ("Card", RUM[0]), ("Screen", OTHER)];
        let y = p.more(px(23.0));
        let all: f32 = parts.iter().sum();
        p.words([MARGIN, y], [INSIDE, px(23.0)], "Input delay", How::of(TEXT).em(0.94).bold());
        p.words([MARGIN + px(106.0), y], [INSIDE, px(23.0)], "to the screen, about", How::of(QUIET).em(0.8));
        p.words([MARGIN, y], [INSIDE, px(23.0)], format!("{all:.0} ms"), How::of(TEXT).bold().at(Side::Right));
        let (y, mut from) = (p.more(px(18.0)) + px(4.0), MARGIN);
        for (ms, (_, colour)) in parts.iter().zip(NAMES) {
            let long = INSIDE * ms / all.max(0.1);
            if long > 0.15 {
                p.round([from, y], [long - 0.1, px(10.0)], [colour; 2], 0.18);
            }
            from += long;
        }
        let y = p.more(px(21.0));
        for ((name, colour), x) in NAMES.into_iter().zip([0.0, 0.25, 0.52, 0.76]) {
            named(p, [MARGIN + INSIDE * x, y], name, colour);
        }
    }

    /// The card's memory as a bar of what has it, `width` wide, and (`named`) what that is. The line across the bar is as much as Windows gives the game.
    pub(super) fn memory(&self, p: &mut Page, x: f32, width: f32, named: bool) {
        let Some([has, may]) = self.card_memory else { return };
        let all = self.card_has.unwrap_or(may).max(has).max(1);
        amount(p, [x, width], "VRAM", has, all, full(has as f32 / may.max(1) as f32));
        let (y, high) = (p.more(px(25.0)) + px(6.0), px(10.0));
        p.round([x, y], [width, high], [LINE; 2], high / 2.0);
        // (What the renderer counts may be a little more than what Windows has put there.)
        let mut rest = has;
        let mut parts: Vec<_> = self.kinds.unwrap_or_default().iter().map(|&n| { let n = n.min(rest); rest -= n; n }).collect();
        parts.push(rest);
        let mut from = x;
        for (&bytes, (_, colour)) in parts.iter().zip(KINDS) {
            let long = width * bytes as f32 / all as f32;
            if long > 0.15 {
                p.round([from, y], [long - 0.1, high], [colour; 2], 0.12);
            }
            from += long;
        }
        p.fill([x + (width * may as f32 / all as f32).min(width - 0.15), y - 0.1], [0.15, high + 0.2], TEXT);
        if !named || self.kinds.is_none() {
            return;
        }
        let half = (width - px(24.0)) / 2.0;
        let windows = (may, ("Windows budget", TEXT));
        for row in parts.into_iter().zip(KINDS).chain([windows]).collect::<Vec<_>>().chunks(2) {
            let y = p.more(px(20.0));
            for (&(bytes, (name, colour)), x) in row.iter().zip([x, x + half + px(24.0)]) {
                self::named(p, [x, y], name, colour);
                p.words([x, y], [half, px(20.0)], format!("{:.1}", gb(bytes)), How::of(TEXT).em(0.92).bold().at(Side::Right));
            }
        }
        p.more(px(4.0));
    }

    /// Ordinary memory: what the game has of it, and the others.
    fn ordinary(&self, p: &mut Page) {
        let shared = self.beside.map(|[has, _]| format!("Shared {:.1}", gb(has)));
        if let Some([has, free, all]) = self.memory {
            amount(p, [MARGIN, INSIDE], "RAM", has, all, if free < 1 << 30 { WARN } else { TEXT });
            let (y, high) = (p.more(px(20.0)) + px(6.0), px(10.0));
            p.round([MARGIN, y], [INSIDE, high], [LINE; 2], high / 2.0);
            // (Some of the game's may be put away, and is in none of the PC's.)
            let used = all.saturating_sub(free);
            let game = has.min(used);
            let mut from = MARGIN;
            for (bytes, colour) in [(game, VALUE), (used - game, OTHER)] {
                let long = INSIDE * bytes as f32 / all.max(1) as f32;
                if long > 0.15 {
                    p.round([from, y], [long - 0.1, high], [colour; 2], 0.12);
                }
                from += long;
            }
        }
        if self.memory.is_none() && shared.is_none() {
            return;
        }
        let y = p.more(px(22.0));
        if self.memory.is_some() {
            named(p, [MARGIN, y], "Game", VALUE);
            named(p, [MARGIN + px(68.0), y], "Other programs", OTHER);
        }
        if let Some(shared) = shared {
            p.words([MARGIN, y], [INSIDE, px(20.0)], shared, How::of(QUIET).em(0.8).at(Side::Right));
        }
    }
}

/// How wide the panel is, and what is on it.
const WIDTH: f32 = px(384.0);
const INSIDE: f32 = WIDTH - 2.0 * MARGIN;
/// Where that begins which stands beside two rings, and how wide it is.
const ASIDE: [f32; 2] = [px(160.0), px(208.0)];
/// What is not the game's.
const OTHER: Colour = [0x3f, 0x86, 0x8a];

/// What the next lines are about, and of which one.
fn head(p: &mut Page, what: &str, of: &str) {
    let y = p.more(px(24.0));
    p.round([MARGIN, y + px(4.0)], [px(4.0), px(16.0)], [ACCENT; 2], px(2.0));
    p.words([MARGIN + px(11.0), y], [INSIDE, px(24.0)], what, How::of(VALUE).em(0.94).bold());
    p.words([MARGIN + px(70.0), y], [INSIDE - px(70.0), px(24.0)], of, How::of(QUIET).em(0.84).at(Side::Right));
}

/// Rings beside each other from this height on: what each is of, how much there is, and the colour it is said in.
fn circles(p: &mut Page, y: f32, all: [(&str, Option<f32>, Colour); 2]) {
    let high = px(56.0);
    for ((what, part, colour), x) in all.into_iter().zip([0.0, px(68.0)]) {
        let Some(part) = part else { continue };
        let x = MARGIN + x;
        p.marks.push(Mark::Ring { at: [x, y], high, part, colour: RUM });
        p.words([x, y], [high, high], format!("{:.0}%", 100.0 * part), How::of(colour).em(0.84).bold().at(Side::Middle));
        p.words([x - px(6.0), y + px(50.0)], [high + px(12.0), px(20.0)], what, How::of(QUIET).em(0.8).at(Side::Middle));
    }
}

/// A line beside the rings.
fn beside(p: &mut Page, y: f32, what: &str, value: String, colour: Colour) {
    p.words([ASIDE[0], y], [ASIDE[1], px(21.0)], what, How::of(QUIET).em(0.88));
    p.words([ASIDE[0], y], [ASIDE[1], px(21.0)], value, How::of(colour).em(0.88).bold().at(Side::Right));
}

/// What a colour stands for.
fn named(p: &mut Page, [x, y]: [f32; 2], name: &str, colour: Colour) {
    p.round([x, y + px(6.0)], [px(9.0), px(9.0)], [colour; 2], 0.15);
    p.words([x + 1.0, y], [px(150.0), px(20.0)], name, How::of(QUIET).em(0.88));
}

/// So much of all there is.
fn amount(p: &mut Page, [x, width]: [f32; 2], what: &str, has: u64, all: u64, colour: Colour) {
    let y = p.more(px(24.0));
    p.words([x, y], [width, px(24.0)], what, How::of(TEXT).em(0.94).bold());
    let of = format!("of {:.1} GB", gb(all));
    p.words([x, y], [width, px(24.0)], of.clone(), How::of(QUIET).em(0.86).at(Side::Right));
    p.words([x, y], [width - 0.75 * wide(&of) - 0.3, px(24.0)], format!("{:.1}", gb(has)), How::of(colour).bold().at(Side::Right));
}

/// The colour of what may be too busy.
fn hot(part: Option<f32>) -> Colour {
    if part.is_some_and(|part| part >= 0.9) { VALUE } else { TEXT }
}

/// How large these panels are beside the others: as wide on the screen as Vodka Continued's, 303 texels of 1920.
pub(super) const SIZE: f32 = 0.79;

/// What is free at both sides of the panel, and how high its largest line is.
const MARGIN: f32 = px(16.0);
const HIGH: f32 = px(62.0);

/// This build's version, as the panels say it.
pub(super) const VERSION: &str = match option_env!("HUSTLER_BUILD_ID") {
    Some(id) => id,
    None => "dev",
};

fn rule(p: &mut Page) {
    p.more(px(6.0));
    p.rule(MARGIN);
    p.more(px(6.0));
}

/// How wide a line is at the most, in the height of its text: bold letters of Windows' own, a little generous.
fn wide(text: &str) -> f32 {
    let letter = |c| match c {
        '%' => 0.92,
        'M' | 'G' => 0.82,
        'A'..='Z' => 0.7,
        'm' => 0.95,
        '.' | ' ' | '/' | '-' | '\u{b0}' => 0.42,
        _ => 0.6,
    };
    text.chars().map(letter).sum()
}

fn time(ms: Option<f32>) -> String {
    ms.map_or("- ms".into(), |ms| format!("{ms:.1} ms"))
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1 << 30)
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", gb(bytes))
}

/// 15704 as 15,704.
fn thousands(n: u64) -> String {
    if n < 1000 { n.to_string() } else { format!("{},{:03}", thousands(n / 1000), n % 1000) }
}

fn full(part: f32) -> Colour {
    match part {
        ..=0.9 => TEXT,
        ..=1.0 => WARN,
        _ => BAD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_second_and_the_slowest_frames_of_a_minute() {
        // A minute of sixty a second, of which three frames are late, then a second of a hundred.
        let mut times = vec![1000.0 / 60.0; 3600];
        (times[7], times[900], times[1800]) = (300.0, 60.0, 90.0);
        times.extend([10.0; 100]);
        let f = Figures::of_frames(&times);
        assert_eq!(f.frame, Some(10.0));
        let [hundredth, thousandth, longest] = f.slow.unwrap();
        // Thirty-seven of 3700, and four.
        let usual = 1000.0 / 60.0;
        assert!((hundredth - (450.0 + 34.0 * usual) / 37.0).abs() < 1e-2, "{hundredth}");
        assert!((thousandth - (450.0 + usual) / 4.0).abs() < 1e-2, "{thousandth}");
        assert_eq!((longest, f.last.len()), (300.0, COLUMNS));
        // One frame longer than a second is the last second's; and before the first there is nothing.
        assert_eq!(Figures::of_frames(&[5.0, 2000.0]).frame, Some(2000.0));
        let none = Figures::of_frames(&[]);
        assert!(none.frame.is_none() && none.slow.is_none() && none.last.is_empty());
    }

    #[test]
    fn only_what_is_known_has_a_line() {
        let mut f = Figures::of_frames(&[20.0; 100]);
        assert_eq!(f.page(false, true).text(), ["50", "FPS"]);
        let between = Figures { shown: Some(1.98), ..f.clone() };
        assert_eq!(between.page(false, true).text(), ["99", "FPS", "50", "real"]);
        let few = f.page(true, true);
        for of in ["Card", "VRAM", "RAM", "Input delay", "Pipelines", "Game", "Copied per frame", "Busiest thread"] {
            assert!(!few.text().contains(&of), "{of}: {:?}", few.text());
        }
        f.shown = Some(2.0);
        f.delay = Some([10.0, 8.13, 6.0, 11.27]);
        f.cores = vec![0.95, 0.0, 0.4, 1.0];
        f.names = [Some("GeForce RTX 5060".into()), Some("Ryzen 7 9700X".into())];
        f.maker = Some(["Ray Reconstruction".to_owned(), "1120 x 624".to_owned()]);
        f.output = Some([1920, 1080]);
        (f.card, f.warm) = (Some(97.4), Some(64));
        f.card_memory = Some([6 << 30, 5 << 30]);
        f.card_has = Some(8 << 30);
        f.kinds = Some([2 << 30, 1 << 30, 512 << 20, 512 << 20]);
        f.beside = Some([1 << 30, 16 << 30]);
        f.processor = Some([41.6, 95.0]);
        f.busiest = Some(78.0);
        f.memory = Some([13 << 30, 512 << 20, 32 << 30]);
        f.copied = Some(1.5 * 1024.0 * 1024.0);
        (f.waiting, f.made) = (12, Some(15_704));
        f.advice = Some(f.limit());
        let all = f.page(true, true);
        for said in [
            "100", "50", "1120 x 624 to 1920 x 1080", "DLSS RR \u{b7} FG 2x", "20.0 ms", "35 ms", "Drawing", "97%", "GeForce RTX 5060 \u{b7} 64\u{b0}", "120%", "42%", "95%", "Ryzen 7 9700X", "78%",
            "13.0", "of 32.0 GB", "1.5 MB", "VRAM full",
            "6.0", "of 8.0 GB", "5.0", "Shared 1.0", "Textures", "2.0", "Other", "15,704 ready", "12 queued", "The card's memory is full",
        ] {
            assert!(all.text().contains(&said), "{said}: {:?}", all.text());
        }
        // It fits on the screen at its usual size: text is a sixty-fourth of the picture high.
        assert!(all.size[1] > few.size[1] && all.size[1] < 0.94 * 64.0, "{:?}", all.size);
        assert_eq!(f.page(false, true).text()[4..], ["6.0 GB", "VRAM of 5.0"]);
        assert_eq!(f.page(false, false).text().len(), 4);
        let colour = |of: &str| all.marks.iter().find_map(|m| if let Mark::Words { text, how, .. } = m { (text == of).then_some(how.colour) } else { None });
        assert_eq!((colour("6.0"), colour("13.0"), colour("95%")), (Some(BAD), Some(WARN), Some(VALUE)));
        // Without a frame there are no numbers, and nothing is divided by nought.
        assert_eq!(Figures::default().page(false, true).text(), ["-", "FPS"]);
        Figures::default().page(true, true);
        Figures { card_memory: Some([0, 0]), kinds: Some([1 << 30; 4]), ..Figures::default() }.page(true, true);
    }

    #[test]
    fn the_worst_is_what_the_player_is_told_of() {
        let with = |card, busiest, has: u64, waiting| Figures { card: Some(card), busiest: Some(busiest), card_memory: Some([has, 100]), waiting, ..Figures::default() }.limit();
        assert!(with(99.0, 99.0, 101, 50).bad);
        let all = [with(99.0, 99.0, 90, 50), with(99.0, 99.0, 97, 0), with(99.0, 99.0, 90, 0), with(60.0, 95.0, 90, 0), with(60.0, 60.0, 90, 0)];
        let what = ["Preparing shaders", "The card's memory is nearly full", "The graphics card is the limit", "The processor is the limit", "Nothing is at its limit"];
        assert_eq!(all.map(|a| a.what), what);
        assert_eq!([thousands(7), thousands(1_000), thousands(1_234_567)], ["7", "1,000", "1,234,567"]);
    }
}
