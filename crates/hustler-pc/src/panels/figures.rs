//! How the game runs, in a corner of the picture: how long its frames take, and what they cost the PC. What the panel says, and in which order, is as in
//! Vodka Continued's (`larp-overlay/src/perf`, GPL-3.0-or-later), so that whoever knows that one knows this one.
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
    /// How long what the player does is on its way to the finished picture, as Reflex measured it, and to the screen, as good as that can be known.
    pub(super) delay: Option<[f32; 2]>,
    /// The last frames, one after the other.
    pub(super) last: Vec<f32>,
    /// How busy the graphics card is (percent), and its memory: what the game has of it, and what it may have.
    pub(super) card: Option<f32>,
    /// How warm it is (degrees Celsius).
    pub(super) warm: Option<i32>,
    pub(super) card_memory: Option<[u64; 2]>,
    /// How busy the processor is: with the game, with everything.
    pub(super) processor: Option<[f32; 2]>,
    /// How busy the one of its threads is that has the most to do, in percent of one of the processor's.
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
    [("Textures", VALUE), ("Pictures", ACCENT), ("Buffers", [0x9a, 0x5a, 0x2a]), ("Ray tracing", [0xd6, 0x70, 0x22]), ("Other", [0x3f, 0x86, 0x8a])];

/// What holds the game back, what helps, and whether it is bad.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Advice {
    pub(super) what: &'static str,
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
        let of = |what, helps, bad| Advice { what, helps, bad };
        let full = self.card_memory.map_or(0.0, |[has, may]| has as f32 / may.max(1) as f32);
        match (self.card.unwrap_or(0.0), self.busiest.unwrap_or(0.0)) {
            _ if full > 1.0 => of("The card's memory is full", "Lower the textures one step, or close other programs.", true),
            _ if self.waiting > 20 => of("Preparing shaders", "It stutters less once this is done.", false),
            _ if full > 0.95 => of("The card's memory is nearly full", "Lower the textures if the game begins to stutter.", false),
            (93.0.., _) => of("The graphics card is the limit", "Lower the upscaling mode one step, or shadows.", false),
            (_, 90.0..) => of("The processor is the limit", "Lower crowd and traffic density.", false),
            _ => of("Nothing is at its limit", "There is room for more quality.", false),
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
        const WIDTH: f32 = px(384.0);
        const INSIDE: f32 = WIDTH - 2.0 * MARGIN;
        let mut p = Page::wide(WIDTH);
        let y = p.more(px(40.0));
        p.fill([0.0, y], [WIDTH, px(40.0)], HEAD);
        p.marks.push(Mark::Logo { at: [MARGIN, y + px(8.0)], high: px(25.0) });
        p.words([MARGIN, y], [INSIDE, px(40.0)], VERSION, How::of(QUIET).em(0.9).at(Side::Right));
        let y = p.more(HIGH + px(4.0)) + px(3.0);
        self.rate(&mut p, y);
        if let Some([maker, drawn]) = &self.maker {
            let y = p.more(px(26.0));
            let size = self.output.map_or(drawn.clone(), |[w, h]| format!("{drawn} to {w} x {h}"));
            p.words([MARGIN, y], [INSIDE, px(26.0)], size, How::of(QUIET).em(0.92));
            let maker = maker.replace("Ray Reconstruction", "DLSS RR");
            let badge = self.shown.map_or(maker.clone(), |each| format!("{maker} \u{b7} FG {each:.0}x"));
            p.words([MARGIN, y], [INSIDE, px(26.0)], badge, How::of(TEXT).em(0.92).at(Side::Right));
        }
        let two = |p: &mut Page, high: f32, what: &str, value: String, colour: Colour| {
            let y = p.more(high);
            p.words([MARGIN, y], [INSIDE, high], what, How::of(QUIET).em(0.96));
            p.words([MARGIN, y], [INSIDE, high], value, How::of(colour).em(0.96).bold().at(Side::Right));
        };
        two(&mut p, px(26.0), "Real frame time", time(self.frame), TEXT);
        // The lines are sixty frames a second and thirty.
        let y = p.more(px(82.0)) + px(2.0);
        let numbers = [vec![0.0; COLUMNS - self.last.len().min(COLUMNS)], self.last.clone()].concat();
        let top = (self.last.iter().fold(0.0, |a: f32, &b| a.max(b)) * 1.15).clamp(40.0, 200.0);
        p.round([MARGIN, y], [INSIDE, px(74.0)], [HEAD; 2], 0.45);
        p.marks.push(Mark::Graph { at: [MARGIN, y], size: [INSIDE, px(74.0)], numbers, top, lines: vec![1000.0 / 60.0, 1000.0 / 30.0], filled: true });
        if let Some([hundredth, thousandth, longest]) = self.slow {
            let y = p.more(px(48.0));
            let rate = |ms: f32| if ms > 0.0 { format!("{:.0}", 1000.0 / ms) } else { "-".into() };
            let all = [("1% low", rate(hundredth)), ("0.1% low", rate(thousandth)), ("Longest, last minute", time(Some(longest)))];
            for ((what, value), x) in all.into_iter().zip([0.0, 0.26, 0.54]) {
                let x = MARGIN + INSIDE * x;
                p.words([x, y], [px(160.0), px(20.0)], what, How::of(QUIET).em(0.9));
                p.words([x, y + px(20.0)], [px(140.0), px(25.0)], value, How::of(TEXT).em(1.08).bold());
            }
        }
        rule(&mut p);
        if let Some(Advice { what, helps, bad }) = self.advice {
            let y = p.more(px(68.0)) + px(3.0);
            p.round([MARGIN - 0.25, y], [INSIDE + 0.5, px(56.0)], [if bad { [0x52, 0x1c, 0x1c] } else { [0x33, 0x2b, 0x1a] }; 2], 0.6);
            p.words([MARGIN + 0.45, y + px(6.0)], [INSIDE - 0.9, px(22.0)], what, How::of(if bad { BAD } else { VALUE }).em(0.94).bold());
            p.words([MARGIN + 0.45, y + px(28.0)], [INSIDE - 0.9, px(20.0)], helps, How::of(TEXT).em(0.9));
        }
        let meter = |p: &mut Page, what: &str, part: f32, value: String, colour: Colour| {
            two(p, px(25.0), what, value, colour);
            p.bar([MARGIN + px(114.0), p.size[1] - px(16.0)], [px(140.0), px(7.0)], part, RUM);
        };
        let percent = |busy: f32| (busy / 100.0, format!("{busy:.0}%"), if busy >= 90.0 { VALUE } else { TEXT });
        if let Some(busy) = self.card {
            let warm = self.warm.map_or(String::new(), |c| format!("  {c}\u{b0}"));
            meter(&mut p, "GPU", busy / 100.0, format!("{busy:.0}%{warm}"), TEXT);
        }
        if let Some([game, everything]) = self.processor {
            for (what, busy) in [("CPU", game), ("Whole PC", everything)] {
                let (part, value, colour) = percent(busy);
                meter(&mut p, what, part, value, colour);
            }
        }
        if let Some(busy) = self.busiest {
            let (part, value, colour) = percent(busy);
            meter(&mut p, "Busiest thread", part, value, colour);
        }
        if let Some([has, free, all]) = self.memory {
            meter(&mut p, "RAM", has as f32 / all.max(1) as f32, gigabytes(has), if free < 1 << 30 { WARN } else { TEXT });
        }
        if let Some(bytes) = self.copied {
            two(&mut p, px(25.0), "Copied per frame", format!("{:.1} MB", bytes / 1_048_576.0), TEXT);
        }
        if self.card_memory.is_some() {
            rule(&mut p);
            self.memory(&mut p, MARGIN, INSIDE, true);
        }
        if let Some([_, may]) = self.card_memory {
            two(&mut p, px(24.0), "Windows budget", gigabytes(may), TEXT);
        }
        if let Some([has, may]) = self.beside {
            two(&mut p, px(24.0), "Shared memory", format!("{:.1} of {}", gb(has), gigabytes(may)), TEXT);
        }
        if let Some([measured, seen]) = self.delay {
            rule(&mut p);
            two(&mut p, px(24.0), "Input delay", format!("{measured:.0} ms, screen ~{seen:.0} ms"), TEXT);
        }
        if let Some(made) = self.made {
            rule(&mut p);
            two(&mut p, px(24.0), "Pipelines", format!("{} ready", thousands(made)), TEXT);
            two(&mut p, px(24.0), "In progress", if self.waiting > 0 { format!("{} queued", thousands(self.waiting)) } else { "none".into() }, TEXT);
        }
        p.more(px(12.0));
        p
    }

    /// The card's memory as a bar of what has it, `width` wide, and (`named`) what that is. The line across the bar is as much as Windows gives the game.
    pub(super) fn memory(&self, p: &mut Page, x: f32, width: f32, named: bool) {
        let Some([has, may]) = self.card_memory else { return };
        let all = self.card_has.unwrap_or(may).max(has).max(1);
        let y = p.more(px(24.0));
        p.words([x, y], [width, px(24.0)], "VRAM", How::of(TEXT).em(0.94).bold());
        let of = format!("of {:.1} GB", gb(all));
        p.words([x, y], [width, px(24.0)], of.clone(), How::of(QUIET).em(0.86).at(Side::Right));
        p.words([x, y], [width - 0.75 * wide(&of) - 0.3, px(24.0)], format!("{:.1}", gb(has)), How::of(full(has as f32 / may.max(1) as f32)).bold().at(Side::Right));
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
        for row in parts.iter().zip(KINDS).collect::<Vec<_>>().chunks(2) {
            let y = p.more(px(21.0));
            for (&(&bytes, (name, colour)), x) in row.iter().zip([x, x + half + px(24.0)]) {
                p.round([x, y + px(6.0)], [px(9.0), px(9.0)], [colour; 2], 0.15);
                p.words([x + 1.0, y], [half - 1.0, px(21.0)], name, How::of(QUIET).em(0.92));
                p.words([x, y], [half, px(21.0)], format!("{:.1}", gb(bytes)), How::of(TEXT).em(0.92).bold().at(Side::Right));
            }
        }
        p.more(px(4.0));
    }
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
        for of in ["GPU", "VRAM", "RAM", "Input delay", "Pipelines", "Shared memory", "Copied per frame", "Busiest thread"] {
            assert!(!few.text().contains(&of), "{of}: {:?}", few.text());
        }
        f.shown = Some(2.0);
        f.delay = Some([24.13, 35.4]);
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
            "100", "50", "1120 x 624 to 1920 x 1080", "DLSS RR \u{b7} FG 2x", "20.0 ms", "24 ms, screen ~35 ms", "97%  64\u{b0}", "42%", "95%", "78%", "13.0 GB", "1.5 MB",
            "6.0", "of 8.0 GB", "5.0 GB", "1.0 of 16.0 GB", "Textures", "2.0", "Other", "15,704 ready", "12 queued", "The card's memory is full",
        ] {
            assert!(all.text().contains(&said), "{said}: {:?}", all.text());
        }
        // It fits on the screen at its usual size: text is a sixty-fourth of the picture high.
        assert!(all.size[1] > few.size[1] && all.size[1] < 0.94 * 64.0, "{:?}", all.size);
        assert_eq!(f.page(false, true).text()[4..], ["6.0 GB", "VRAM of 5.0"]);
        assert_eq!(f.page(false, false).text().len(), 4);
        let colour = |of: &str| all.marks.iter().find_map(|m| if let Mark::Words { text, how, .. } = m { (text == of).then_some(how.colour) } else { None });
        assert_eq!((colour("6.0"), colour("13.0 GB"), colour("95%")), (Some(BAD), Some(WARN), Some(VALUE)));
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
