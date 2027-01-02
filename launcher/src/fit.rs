//! What the settings chosen take of the graphics card's memory, about: the card beside the settings. The model and its
//! larger cards' numbers are those of VODKA's launcher (skuza, GPL-3.0-or-later; measured there with its own renderer). For
//! cards with 8 GB RUM's own stand in: one setting at a time on the same flight, and the base from ten hours of play
//! (Series S, RTX 5060, December 2026). Beside it stands what the last run here really had on the card.
use crate::ini;
use crate::launcher::{Item, Launcher};
use crate::presets;

/// Whether it goes into the card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Fits,
    Tight,
    Over,
}

pub struct Fit {
    /// Each part's name and MB, the largest first.
    pub parts: Vec<(&'static str, i64)>,
    /// All of it, and what the game can have of the card (MB).
    pub sum: i64,
    pub budget: i64,
    pub verdict: Verdict,
    /// By numbers measured with RUM (Series S on a card of 8 GB); else some of them are VODKA's.
    pub ours: bool,
}

/// How far off the sum may be, either way (MB).
pub const OFF: i64 = 300;

impl Fit {
    pub fn says(&self) -> &'static str {
        match self.verdict {
            Verdict::Fits => "It fits.",
            Verdict::Tight => "It just fits. Far textures may get softer in busy places.",
            Verdict::Over => "Likely too much for this card. Expect stutter or softer textures.",
        }
    }
}

/// What the choices come to on a card with `vram` MB.
struct Chosen<'a> {
    vram: i64,
    series_s: bool,
    pro: bool,
    pixels: f64,
    dlss: bool,
    mode: &'a str,
    ray_reconstruction: bool,
    frames: &'a str,
    neural: Option<f64>,
    textures: &'a str,
    rays: &'a str,
    /// How far is drawn, as a part of the whole.
    draw: f64,
    /// Set by hand, in MB: for textures and shapes; the most of the card.
    stream: Option<i64>,
    most: Option<i64>,
}

fn work_out(c: &Chosen) -> Fit {
    let mut budget = c.vram - (c.vram * 12 / 100).clamp(960, 1600);
    if let Some(most) = c.most {
        budget = budget.min(most);
    }
    // (Smaller cards first, then those with 10 GB or more for the game.)
    let small = budget < 10_240;
    let by = |ours: f64, large: f64| if small { ours } else { large };
    let scale = match c.mode {
        "native" => 1.0,
        "ultra quality" => 0.77,
        "balanced" => 0.58,
        "performance" => 0.5,
        "ultra performance" => 1.0 / 3.0,
        _ => 2.0 / 3.0,
    };
    let scale: f64 = if c.dlss { scale } else { 1.0 };
    let output = ((c.pixels - 2.0736) * by(74.0, 105.0)).round().clamp(-120.0, 2000.0) as i64;
    let inside = ((c.pixels * scale * scale - 0.9216) * by(209.0, 260.0)).round().clamp(-180.0, 3000.0) as i64;
    let mut base = if c.series_s { by(5900.0, 6150.0) } else { by(6350.0, 7200.0) } as i64 + output.min(0) + inside.min(0);
    base -= match c.textures {
        "1 level down" => by(25.0, 320.0) as i64,
        "2 levels down" => by(50.0, 560.0) as i64,
        _ => 0,
    };
    // (Flown on December 29: the rays' shapes on High take 200 MB more than on Low, all of the draw distance 50 more than 80 %. What lies between is
    // taken to be half of it; Ultra's was not measured.)
    base += match c.rays {
        "low" => -100,
        "high" | "ultra" | "ultra+" => 100,
        _ => 0,
    };
    base += ((c.draw - 1.0) * 250.0).clamp(-100.0, 100.0) as i64;
    // (With 8 GB it changes nothing that could be measured.)
    if let Some(stream) = c.stream.filter(|_| !small) {
        let usual = if c.series_s { 3977 } else { 6236 };
        base += ((stream - usual) * 30 / 100).clamp(-500, 1200);
    }
    let larger = ((c.pixels - 2.0736) * 45.0).max(0.0) as i64;
    let mut parts = vec![(if c.series_s { "Series S" } else { "Series X" }, base)];
    let mut add = |on: bool, name: &'static str, mb: i64| if on && mb > 0 { parts.push((name, mb)) };
    add(c.pro, "PS5 Pro detail", by(950.0, 1100.0) as i64);
    add(true, "Resolution", output);
    add(true, "Upscaler mode", inside);
    add(c.dlss && c.ray_reconstruction, "Ray Reconstruction", by(110.0, 490.0) as i64 + larger);
    add(c.dlss && c.neural.is_some(), "Neural rendering", 260 + (160.0 * c.pixels / 2.0736 * c.neural.unwrap_or(1.0).powi(2)) as i64);
    let frames = match c.frames {
        "off" | "default" => 0,
        "2x" => by(220.0, 290.0) as i64 + larger,
        "3x" => by(270.0, 340.0) as i64 + larger,
        _ => by(320.0, 390.0) as i64 + larger,
    };
    add(true, "Frame generation", frames);
    let sum = parts.iter().map(|p| p.1).sum();
    let verdict = if sum >= budget + 150 {
        Verdict::Over
    } else if sum + (budget / 16).max(384) >= budget {
        Verdict::Tight
    } else {
        Verdict::Fits
    };
    Fit { parts, sum, budget, verdict, ours: small && c.series_s && !c.pro && c.neural.is_none() }
}

/// The estimate for what is chosen now; none without a known card.
pub fn fit(l: &Launcher) -> Option<Fit> {
    fit_as(l, None)
}

/// The estimate if the built-in preset `i` were chosen, on the console chosen now.
pub fn fit_of(l: &Launcher, i: usize) -> Option<Fit> {
    fit_as(l, Some(&presets::PRESETS[i]))
}

fn fit_as(l: &Launcher, preset: Option<&presets::Preset>) -> Option<Fit> {
    // (What a preset does not name goes back to its default, as `apply_preset` does.)
    let of = |all: &[&str], list: fn(&presets::Preset) -> &'static [(&'static str, &'static str)], key: &str| {
        preset.filter(|_| all.contains(&key)).map(|p| list(p).iter().find(|s| s.0 == key).map(|s| s.1))
    };
    let vram = l.pc.as_ref().map(|pc| pc.vram_mb as i64).filter(|&mb| mb > 0)?;
    let is = |key: &str| match of(presets::SCREEN, |p| p.screen, key).filter(Option::is_some).or_else(|| of(presets::GAME, |p| p.game, key)) {
        Some(value) => value.unwrap_or("default"),
        None => l.game_rows.iter().find(|r| r.key == key).map_or("default", |r| r.now()),
    };
    let set = |key: &str| match of(presets::OPTIONS, |p| p.options, key) {
        Some(value) => value.and_then(|v| v.parse::<i64>().ok()),
        None => l.ini.get(key).parse::<i64>().ok().filter(|_| !l.ini.get(key).eq_ignore_ascii_case(ini::default_of(key))),
    };
    // (The console's own.)
    let usual = if l.series_s { 2560.0 * 1440.0 } else { 3840.0 * 2160.0 };
    let pixels = is("resolution").split_once('x').and_then(|(w, h)| Some(w.parse::<f64>().ok()? * h.parse::<f64>().ok()?)).unwrap_or(usual) / 1e6;
    let pro = [("bvh_quality", "ultra"), ("vehicle_texture_limit", "ultra")].iter().all(|(key, value)| is(key) == *value);
    Some(work_out(&Chosen {
        vram,
        series_s: l.series_s,
        pro: pro && !l.series_s,
        pixels,
        dlss: is("upscaler") != "off",
        mode: is("upscaler_mode"),
        ray_reconstruction: is("ray_reconstruction") == "on",
        frames: is("frame_generation"),
        neural: (is("neural_rendering") == "on").then(|| is("neural_rendering_scale").trim_end_matches('%').parse::<f64>().map_or(1.0, |n| n / 100.0)),
        textures: is("texture_detail"),
        rays: is("bvh_quality"),
        draw: is("draw_scale").trim_end_matches('%').parse::<f64>().map_or(1.0, |n| n / 100.0),
        stream: set("stream_budget"),
        most: set("card_budget"),
    }))
}

/// What is lowered until it fits, what is noticed least first. (Ray Reconstruction stays: the picture stands on it.)
const TRIMS: [(&str, &str); 8] = [
    ("neural_rendering", "off"),
    ("vehicle_texture_limit", "default"),
    // (Before the textures and DLSS: a card that is short with the Series X stays short with those lowered.)
    ("console", "s"),
    ("texture_detail", "1 level down"),
    ("upscaler_mode", "balanced"),
    ("texture_detail", "2 levels down"),
    ("frame_generation", "off"),
    ("upscaler_mode", "performance"),
];

/// Lowers settings one after another until it fits; what they were, for [`undo`].
pub fn make_it_fit(l: &mut Launcher) -> Vec<(String, String)> {
    let mut were: Vec<(String, String)> = Vec::new();
    for (key, value) in TRIMS {
        let Some(now) = fit(l) else { break };
        if now.verdict != Verdict::Over {
            break;
        }
        let was = if key == "console" { l.now(Item::Console) } else { l.game_value(key).to_owned() };
        if was != value && put(l, key, value) && !were.iter().any(|w| w.0 == key) {
            // (One that helps nothing goes back.)
            if key != "console" && fit(l).is_some_and(|then| then.sum >= now.sum) {
                put(l, key, &was);
            } else {
                were.push((key.to_owned(), was));
            }
        }
    }
    were
}

/// The presets for who only plays and for who streams, too (their places in `presets::PRESETS`).
const FOR: [usize; 2] = [0, 4];

/// The card's name without its maker's, and whether the console for it is the Series S.
pub fn card(l: &Launcher) -> Option<(String, bool)> {
    let pc = l.pc.as_ref().filter(|pc| pc.vram_mb > 0)?;
    Some((pc.card.replace("NVIDIA GeForce ", "").replace("AMD Radeon ", "").replace("Intel(R) ", ""), pc.vram_mb < 15_000))
}

/// Whether the settings are those [`for_card`] begins with.
pub fn is_for_card(l: &Launcher, stream: bool) -> bool {
    card(l).is_some_and(|c| c.1 == l.series_s) && l.preset_in_use(FOR[usize::from(stream)])
}

/// What streaming holds the game to on a card under 16 GB: more real frames leave OBS none of the card (RTX 5060: 30 held for five hours).
const RATE: &str = "30";

/// The limit that wakes `engine::pressure`, which makes far textures coarser before the card is full: what is left for OBS and Windows, in MB.
const BESIDE: u64 = 1150;

/// The console and preset for this card, lowered until it fits; what was done, in words. None: it could not be written.
/// For streaming also the frame rate, and the card's limit if the player has set none; for playing alone those two go again.
pub fn for_card(l: &mut Launcher, stream: bool) -> Option<String> {
    let (card, series_s) = card(l)?;
    let limit = (l.pc.as_ref()?.vram_mb.saturating_sub(BESIDE) / 100 * 100).to_string();
    let i = FOR[usize::from(stream)];
    l.apply_preset(i);
    if !l.preset_in_use(i) || !l.set_console(series_s) {
        return None;
    }
    let none = ini::default_of("card_budget");
    let limited = l.ini.get("card_budget");
    if stream {
        if limited.eq_ignore_ascii_case(none) {
            l.ini.set("card_budget", &limit).ok()?;
        }
        if series_s {
            put(l, "frame_rate", RATE);
        }
    } else {
        if limited == limit {
            l.ini.set("card_budget", none).ok()?;
        }
        if l.game_value("frame_rate") == RATE {
            put(l, "frame_rate", "default");
        }
    }
    let n = make_it_fit(l).len();
    let lowered = if n > 0 { format!(", {n} settings lowered so that it fits") } else { String::new() };
    let rate = if stream && series_s { " 30 real frames a second; frame generation (Display) makes them 60." } else { "" };
    Some(format!("Set up for your {card}: Series {}, {}{lowered}.{rate}", if series_s { 'S' } else { 'X' }, presets::PRESETS[i].name))
}

/// The best preset for this card, lowered until it fits; what was done, in words. The card's own for an NVIDIA RTX card;
/// for any other what [`for_card`] sets, since those have Ray Reconstruction.
pub fn best(l: &mut Launcher) -> Option<String> {
    let (card, _) = card(l)?;
    if !card.contains("RTX") {
        return for_card(l, false);
    }
    // (20 GB and more: an RTX 3090, 4090 or 5090, which have the speed for it, too. A 16 GB card may be a slow one.)
    let vram = l.pc.as_ref()?.vram_mb;
    let i = if vram >= 20_000 { presets::PRO } else { presets::for_card(vram)? };
    l.apply_preset(i);
    if !l.preset_in_use(i) {
        return None;
    }
    make_it_fit(l);
    let console = if i == presets::PRO { "" } else if l.series_s { "Series S, " } else { "Series X, " };
    Some(format!("Set up for your {card}: {console}{}.", presets::PRESETS[i].name))
}

/// What is chosen now is too much for this card (its memory, or no RTX card).
pub fn too_much(l: &Launcher) -> bool {
    l.pc.as_ref().is_some_and(|pc| !pc.card.is_empty() && !pc.card.contains("RTX")) || fit(l).is_some_and(|f| f.verdict == Verdict::Over)
}

/// The PS5 Pro's settings chosen on a card that is not enough for them (its memory, or no RTX card): what to expect.
pub fn too_much_pro(l: &Launcher) -> Option<String> {
    let pc = l.pc.as_ref().filter(|pc| !pc.card.is_empty() && l.now(Item::Console) == "pro")?;
    if !too_much(l) {
        return None;
    }
    let (name, series_s) = card(l).map_or((pc.card.clone(), pc.vram_mb < 12_000), |c| (c.0, c.1));
    Some(format!("Your {name} is not enough for PS5 Pro. Expect low fps, stutter, soft textures or a crash. Series {} suits it better.", if series_s { 'S' } else { 'X' }))
}

/// Everything as it was before [`make_it_fit`].
pub fn undo(l: &mut Launcher, were: &[(String, String)]) {
    for (key, value) in were {
        put(l, key, value);
    }
}

/// Sets one; whether it holds that value then.
pub(crate) fn put(l: &mut Launcher, key: &str, value: &str) -> bool {
    if key == "console" {
        // (Not by its row: that one sets the PS5 Pro's settings, or takes them away.)
        return l.set_console(value == "s");
    }
    if key == "frame_rate" && value != "default" {
        // (Typed: its list has the default and no cap alone.)
        l.type_rate(value);
        return l.game_value(key) == value;
    }
    let Some(item) = l.game_rows.iter().position(|r| r.key == key).map(|i| Item::GameSet(i as u16)) else { return false };
    match l.choices(item).and_then(|(_, all)| all.iter().position(|v| v.0.eq_ignore_ascii_case(value))) {
        Some(at) => l.choose(item, at),
        None => l.reset(item),
    }
    true
}

/// The headline over the settings.
pub fn headline(l: &Launcher, fit: Option<&Fit>) -> String {
    let what = if l.now(Item::Console) == "pro" {
        "PS5 Pro".to_owned()
    } else {
        presets::TILES.iter().find(|&&i| l.preset_in_use(i)).map_or("Your mix".to_owned(), |&i| presets::PRESETS[i].name.to_owned())
    };
    let card = card(l).map_or(String::new(), |c| c.0);
    match fit.map(|f| f.verdict) {
        None => what,
        Some(Verdict::Fits) => format!("{what} fits your {card}"),
        Some(Verdict::Tight) => format!("{what} just fits your {card}"),
        Some(Verdict::Over) => format!("{what} needs more memory than your {card} has"),
    }
}

/// The most a log says was on the card, in MB ("6298 of 6933 MiB on the card").
pub fn on_the_card(log: &str) -> Option<u64> {
    log.lines()
        .filter_map(|line| {
            let mut words = line.split(" MiB on the card").next().filter(|before| before.len() < line.len())?.rsplit(' ');
            let _budget: u64 = words.next()?.parse().ok()?;
            (words.next()? == "of").then_some(())?;
            words.next()?.parse().ok()
        })
        .max()
}

/// How a run went, by its log: "30.0 fps on average, 27.2 in its slowest five seconds, at most 5958 MB on the card."
pub fn how_it_ran(log: &str) -> Option<String> {
    let (mut frames, mut secs, mut slowest) = (0.0, 0.0, f64::MAX);
    for line in log.lines().filter(|line| line.contains("ms a frame, the longest ")) {
        let before = |unit: &str| line.split_once(unit)?.0.rsplit(' ').next()?.parse::<f64>().ok();
        let (Some(fps), Some(ms), Some(longest)) = (before(" fps, "), before(" ms a frame"), line.split_once("the longest ").and_then(|l| l.1.split(' ').next()?.parse::<f64>().ok())) else {
            continue;
        };
        // (A line says it every five seconds or so; one with a frame of a second or more was loading.)
        if longest < 1000.0 && ms > 0.0 {
            (frames, secs, slowest) = (frames + fps * 5.0, secs + 5.0, slowest.min(fps));
        }
    }
    // (Under half a minute says nothing.)
    let average = (secs >= 30.0).then(|| frames / secs)?;
    let most = on_the_card(log).unwrap_or(0);
    Some(format!("{average:.1} fps on average, {slowest:.1} in its slowest five seconds, at most {most} MB on the card."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(vram: i64) -> Chosen<'static> {
        Chosen { vram, series_s: true, pro: false, pixels: 2.0736, dlss: true, mode: "balanced", ray_reconstruction: false, frames: "off", neural: None, textures: "full", rays: "default", draw: 1.0, stream: None, most: None }
    }

    #[test]
    fn what_takes_more_counts_more() {
        let sum = |c: &Chosen| work_out(c).sum;
        let base = chosen(8151);
        assert!(sum(&Chosen { ray_reconstruction: true, ..chosen(8151) }) > sum(&base));
        assert!(sum(&Chosen { frames: "4x", ..chosen(8151) }) > sum(&Chosen { frames: "2x", ..chosen(8151) }));
        assert!(sum(&Chosen { textures: "1 level down", ..chosen(8151) }) < sum(&base));
        assert!(sum(&Chosen { stream: Some(1200), ..chosen(16_303) }) < sum(&chosen(16_303)));
        assert!(sum(&Chosen { series_s: false, pixels: 8.2944, ..chosen(8151) }) > sum(&base));
        assert_eq!(work_out(&base).verdict, Verdict::Fits);
        let pro = |vram| Chosen { series_s: false, pro: true, pixels: 8.2944, mode: "quality", ray_reconstruction: true, ..chosen(vram) };
        assert_eq!((work_out(&pro(8151)).verdict, work_out(&pro(16_303)).verdict), (Verdict::Over, Verdict::Fits));
    }

    /// Ten hours of play with these: 6000 to 6250 MB most of the time.
    #[test]
    fn eight_gb_cards_have_what_was_measured() {
        let played = Chosen { ray_reconstruction: true, frames: "2x", textures: "1 level down", stream: Some(1200), ..chosen(8151) };
        let fit = work_out(&played);
        // (December's builds had the rays' shapes on Low and 80 % of the distance then. v0.0.9 takes less: five hours of it on January 1 with the
        // defaults and 2x had 5900 MB in the middle and 6400 at their fullest.)
        assert!((6000..=6250).contains(&fit.sum) && fit.ours, "{}", fit.sum);
        assert!(!work_out(&Chosen { series_s: false, ..played }).ours);
    }

    #[test]
    fn a_logs_memory_is_read() {
        let log = "x: 35.3 fps, 28.3 ms a frame; 6298 of 6933 MiB on the card, 1993 beside it\n6310 of 6933 MiB on the card\nnothing\n9 MiB on the card";
        assert_eq!(on_the_card(log), Some(6310));
        assert_eq!(on_the_card("nothing"), None);
    }

    #[test]
    fn a_log_says_how_its_run_went() {
        let line = |fps: &str, longest: &str| format!("x: {fps} fps, 33.3 ms a frame, the longest {longest} ms; 5958 of 6846 MiB on the card, 1777 beside it\n");
        let log = line("30.0", "47.9").repeat(9) + &line("20.0", "90.0") + &line("3.0", "4000.0") + "x: 1.0 fps, 9 ms/frame\n";
        assert_eq!(how_it_ran(&log).as_deref(), Some("29.0 fps on average, 20.0 in its slowest five seconds, at most 5958 MB on the card."));
        assert_eq!(how_it_ran(&line("30.0", "47.9").repeat(5)), None);
    }
}
