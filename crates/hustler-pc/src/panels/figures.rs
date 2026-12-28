//! How the game runs, in a corner of the picture: how long its frames take, and what they cost the PC.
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
    /// Ordinary memory: what the game has, and what is free.
    pub(super) memory: Option<[u64; 2]>,
    /// Pipelines that are being made.
    pub(super) waiting: u64,
}

/// Columns of the graph.
const COLUMNS: usize = 200;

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

    /// The panel: all of it, or only how fast the game runs (`more`: with how long a frame takes, and the slowest).
    pub(super) fn page(&self, all: bool, more: bool) -> Page {
        if all { self.whole() } else { self.short(more) }
    }

    /// One thin row, so that the game's own displays stay free. (What it says and in which order is Tequila 0.8.0's `minibar.rs`; GPL-3.0-or-later.)
    fn short(&self, says_more: bool) -> Page {
        const HIGH: f32 = 1.65;
        const LETTERS: f32 = 0.86;
        const AROUND: f32 = 0.45;
        let mut p = Page::wide(AROUND);
        p.more(HIGH);
        for (n, (label, value, least, colour)) in self.row(says_more).into_iter().enumerate() {
            if n > 0 {
                p.fill([p.size[0], HIGH * 0.26], [0.06, HIGH * 0.48], EDGE);
                p.size[0] += AROUND;
            }
            // (Wide enough for the widest letters, and never narrower than usual: the row does not shift with every digit.)
            let mut put = |text: String, least: usize, how: How| {
                let wide = (wide(&text).max(least as f32 * 0.6) + 0.35) * LETTERS;
                p.words([p.size[0], 0.0], [wide, HIGH], text, how.em(LETTERS));
                p.size[0] += wide + if least == 0 { 0.0 } else { AROUND };
            };
            if !label.is_empty() {
                put(label.into(), 0, How::of(QUIET));
            }
            put(value, least, How::of(colour).bold());
        }
        p
    }

    /// The row: what each number is, the number, how many letters it usually has, and its colour.
    fn row(&self, says_more: bool) -> Vec<(&'static str, String, usize, Colour)> {
        let of = |ms: Option<f32>| ms.filter(|&ms| ms > 0.0).map(|ms| 1000.0 / ms);
        let whole = |n: Option<f32>| n.map_or("-".into(), |n| format!("{n:.0}"));
        let rate = of(self.frame);
        let mut row = vec![("FPS", whole(rate), 2, ACCENT)];
        if let (Some(rate), Some(each)) = (rate, self.shown) {
            row.push(("FG", whole(Some(rate * each)), 3, ACCENT));
        }
        if says_more {
            row.push(("", time(self.frame), 7, TEXT));
            row.push(("1%", whole(of(self.slow.map(|s| s[0]))), 2, TEXT));
        }
        if let Some(busy) = self.card {
            row.push(("GPU", format!("{busy:.0}%") + &self.warm.map_or(String::new(), |c| format!(" {c}\u{b0}")), 7, TEXT));
        }
        if let Some([_, everything]) = self.processor {
            row.push(("CPU", format!("{everything:.0}%"), 3, TEXT));
        }
        let gb = |bytes: u64| bytes as f64 / f64::from(1 << 30);
        if let Some([has, may]) = self.card_memory {
            row.push(("VRAM", format!("{:.1}/{:.1}G", gb(has), gb(may)), 8, full(has as f32 / may.max(1) as f32)));
        }
        if says_more && let Some([has, free]) = self.memory {
            row.push(("RAM", format!("{:.1}G", gb(has)), 5, if free < 1 << 30 { WARN } else { TEXT }));
        }
        row
    }

    /// The engine's frames a second, and in brackets the pictures that the screen shows if others are put between them.
    fn rates(&self) -> String {
        match (self.frame.filter(|&ms| ms > 0.0).map(|ms| 1000.0 / ms), self.shown) {
            (Some(rate), Some(each)) => format!("{rate:.0} ({:.0}) fps", rate * each),
            _ => rate(self.frame),
        }
    }

    fn whole(&self) -> Page {
        const WIDTH: f32 = 19.0;
        const MARGIN: f32 = 0.9;
        const INSIDE: f32 = WIDTH - 2.0 * MARGIN;
        let mut p = Page::wide(WIDTH);
        p.more(0.35);
        let y = p.more(2.6);
        p.words([MARGIN, y], [INSIDE, 2.6], self.rates(), How::of(TEXT).em(1.9).bold());
        p.words([MARGIN, y], [INSIDE, 2.6], time(self.frame), How::of(QUIET).em(1.2).at(Side::Right));
        // The lines are sixty frames a second and thirty.
        let y = p.more(3.6);
        let numbers = [vec![0.0; COLUMNS - self.last.len().min(COLUMNS)], self.last.clone()].concat();
        p.fill([MARGIN, y], [INSIDE, 3.2], HEAD);
        p.marks.push(Mark::Columns { at: [MARGIN, y], size: [INSIDE, 3.2], numbers, top: 50.0, lines: vec![1000.0 / 60.0, 1000.0 / 30.0], colour: pace });
        let line = |p: &mut Page, what: &str, value: String, colour: Colour| {
            let y = p.more(1.45);
            p.words([MARGIN, y], [INSIDE, 1.45], what, How::of(QUIET));
            p.words([MARGIN, y], [INSIDE, 1.45], value, How::of(colour).at(Side::Right));
        };
        let bar = |p: &mut Page, part: f32, colour: Colour| {
            let y = p.more(0.55);
            p.fill([MARGIN, y], [INSIDE, 0.25], LINE);
            p.fill([MARGIN, y], [INSIDE * part.clamp(0.0, 1.0), 0.25], colour);
        };
        if let Some([hundredth, thousandth, longest]) = self.slow {
            for (what, t) in [("slowest 1%", hundredth), ("slowest 0.1%", thousandth), ("longest in a minute", longest)] {
                line(&mut p, what, format!("{}   {}", rate(Some(t)), time(Some(t))), pace(t));
            }
        }
        if let Some([measured, seen]) = self.delay {
            line(&mut p, "input delay", format!("{}   screen ~{seen:.0} ms", time(Some(measured))), TEXT);
        }
        if let Some([maker, size]) = &self.maker {
            line(&mut p, "made large by", maker.clone(), TEXT);
            line(&mut p, "drawn in", size.clone(), TEXT);
        }
        if self.card.is_some() || self.card_memory.is_some() {
            p.more(0.35);
            p.rule(MARGIN);
            p.more(0.25);
        }
        if let Some(busy) = self.card {
            let warm = self.warm.map_or(String::new(), |c| format!("   {c} \u{b0}C"));
            line(&mut p, "graphics card", format!("{busy:.0}%{warm}"), TEXT);
            bar(&mut p, busy / 100.0, ACCENT);
        }
        if let Some([has, may]) = self.card_memory {
            // (Beyond what Windows gives the game, the card's memory is swapped, and frames stop for it.)
            let part = has as f32 / may.max(1) as f32;
            line(&mut p, "its memory", format!("{} of {}", gigabytes(has), gigabytes(may)), full(part));
            bar(&mut p, part, full(part));
        }
        if self.processor.is_some() || self.memory.is_some() {
            p.more(0.35);
            p.rule(MARGIN);
            p.more(0.25);
        }
        if let Some([game, everything]) = self.processor {
            line(&mut p, "processor", format!("game {game:.0}%   all {everything:.0}%"), TEXT);
        }
        if let Some([has, free]) = self.memory {
            line(&mut p, "memory", format!("game {}   free {}", gigabytes(has), gigabytes(free)), if free < 1 << 30 { WARN } else { TEXT });
        }
        if self.waiting > 0 {
            line(&mut p, "pipelines being made", self.waiting.to_string(), WARN);
        }
        p.more(0.6);
        p
    }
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

fn rate(ms: Option<f32>) -> String {
    ms.filter(|&ms| ms > 0.0).map_or("- fps".into(), |ms| format!("{:.0} fps", 1000.0 / ms))
}

fn time(ms: Option<f32>) -> String {
    ms.map_or("- ms".into(), |ms| format!("{ms:.1} ms"))
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / f64::from(1 << 30))
}

/// (A little more than a sixtieth and a thirtieth of a second: a limit of so many frames is not held to the microsecond.)
fn pace(ms: f32) -> Colour {
    match ms {
        ..=17.5 => GOOD,
        ..=34.5 => WARN,
        _ => BAD,
    }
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
        let short = f.page(false, true);
        assert_eq!(short.text(), ["FPS", "50", "20.0 ms", "1%", "50"]);
        let between = Figures { shown: Some(1.98), ..f.clone() };
        assert_eq!(between.page(false, true).text(), ["FPS", "50", "FG", "99", "20.0 ms", "1%", "50"]);
        assert_eq!(between.page(false, false).text(), ["FPS", "50", "FG", "99"]);
        assert!(between.page(true, true).text().contains(&"50 (99) fps"));
        let few = f.page(true, true);
        assert!(!few.text().iter().any(|t| ["card", "memory", "delay"].iter().any(|of| t.contains(of))), "{:?}", few.text());
        f.delay = Some([24.13, 35.4]);
        f.maker = Some(["Ray Reconstruction".to_owned(), "2649 x 1109".to_owned()]);
        f.card = Some(97.4);
        f.card_memory = Some([11 << 30, 10 << 30]);
        f.processor = Some([41.6, 55.0]);
        f.memory = Some([13 << 30, 512 << 20]);
        f.waiting = 12;
        let all = f.page(true, true);
        for said in ["24.1 ms   screen ~35 ms", "Ray Reconstruction", "2649 x 1109", "97%", "11.0 GB of 10.0 GB", "game 42%   all 55%", "game 13.0 GB   free 0.5 GB", "12"] {
            assert!(all.text().contains(&said), "{said}: {:?}", all.text());
        }
        assert!(all.size[1] > few.size[1]);
        f.warm = Some(64);
        let row = f.page(false, true);
        assert_eq!(row.text()[5..], ["GPU", "97% 64\u{b0}", "CPU", "55%", "VRAM", "11.0/10.0G", "RAM", "13.0G"]);
        assert!(row.size[1] < 2.0 && row.size[0] < 55.0, "{:?}", row.size);
        assert!(f.page(true, true).text().contains(&"97%   64 \u{b0}C"));
        let colour = |of: &str| all.marks.iter().find_map(|m| if let Mark::Words { text, how, .. } = m { (text == of).then_some(how.colour) } else { None });
        assert_eq!((colour("11.0 GB of 10.0 GB"), colour("game 13.0 GB   free 0.5 GB")), (Some(BAD), Some(WARN)));
        // Without a frame there are no numbers, and nothing is divided by nought.
        assert_eq!(Figures::default().page(false, true).text(), ["FPS", "-", "- ms", "1%", "-"]);
        Figures::default().page(true, true);
    }
}
