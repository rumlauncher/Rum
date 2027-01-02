//! RUM's look: a bottle against the sea at night. Bottle green, cream paper and one gold (#F0A030); bars and cards of glass, through which
//! what lies behind the window shows, blurred by Windows ([`glass`]); soft corners all round. The bottle, the name filled with rum, and the
//! banner (rum behind a wavy edge, the head of a cask) are drawn by art/draw.py. It draws on what was here before: Kelvaroq's launcher
//! (its levels of ink, glows, motion and controls).
//!
//! Faces: Georgia Bold for headings, Segoe UI Semibold for names, labels and buttons, Segoe UI for text, Bahnschrift for figures and Segoe
//! Fluent Icons for the line icons, all read from the system's font folder; Plus Jakarta Sans (compiled in from assets/fonts, SIL Open Font
//! License 1.1, see assets/fonts/OFL.txt) where one lacks, then egui's own faces.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Galley, Id, Mesh, Painter, Pos2,
    Rect, Shape, Stroke, StrokeKind, Vec2, pos2, text::LayoutJob, vec2,
};

use crate::lang;
use crate::launcher::Icon;

// ---- colours ----------------------------------------------------------------------------------------------------

pub type Rgb = [u8; 3];

/// Whether Windows shows what lies behind the window, blurred ([`crate::sys::glass_window`]).
static GLASS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_glass(on: bool) {
    GLASS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// How much a ground of the window's covers: `a` of what lies behind it where that is blurred, else all.
pub fn glass(a: f32) -> f32 {
    if GLASS.load(std::sync::atomic::Ordering::Relaxed) { a } else { 1.0 }
}

/// The main surface (Kelvaroq's base).
pub const SURFACE: Rgb = [7, 24, 27];
/// The bars at the window's top and foot.
pub const SIDEBAR: Rgb = [4, 15, 17];
/// Cards (its surface, drawn at 88 %: its glass).
pub const CARD: Rgb = [20, 48, 51];
/// Menus, tooltips, toasts and (its raised, also its selection).
pub const MENU: Rgb = [14, 42, 45];
/// Fields: a select's box, a switch's track, a segmented choice's tray (its field).
pub const FIELD: Rgb = [3, 14, 16];
/// The text on the accent's fill (its accentInk).
pub const INK_ON_PRIMARY: Rgb = [34, 16, 4];
/// The foreground: text at full strength, and every hairline and wash at an alpha (its ink).
pub const INK: Rgb = [250, 242, 226];
/// Text of less weight (its muted) and the least (its faint).
pub const MUTED: Rgb = [205, 207, 192];
pub const FAINT: Rgb = [152, 170, 162];

/// The accent: rum against the light (also the focus ring).
pub const ACCENT: Rgb = [240, 160, 48];
/// Its lighter end: where the accent's fill starts, and a select's ring while its menu is open.
pub const ACCENT_INK: Rgb = [255, 205, 118];
/// Copper: where the accent's fill ends.
pub const TEAL: Rgb = [214, 112, 34];
/// The sky's other glows: the cask's brown and the sea.
pub const VIOLET: Rgb = [132, 62, 16];
pub const DEEP: Rgb = [14, 92, 98];

/// Status colours: success (the shallows), warning (coral, apart from the gold), error.
pub const SUCCESS: Rgb = [126, 218, 176];
pub const WARNING: Rgb = [255, 146, 104];
pub const ERROR: Rgb = [255, 112, 118];

// The foreground's levels (`ink`): the ink, the muted, the faint.
pub const FG: f32 = 1.0;
pub const FG_SECONDARY: f32 = 0.70;
pub const FG_TERTIARY: f32 = 0.50;
// Ink overlays: its edge, edgeStrong and edgeHover; its hover wash.
pub const BORDER: f32 = 0.10;
pub const BORDER_HEAVY: f32 = 0.20;
pub const BORDER_HOT: f32 = 0.40;
pub const HOVER: f32 = 0.06;
// The accent's soft fill and its edge (its accentSoft and accentEdge); a status colour's soft fill (amberSoft).
pub const ACCENT_SOFT: f32 = 0.14;
pub const ACCENT_EDGE: f32 = 0.45;
pub const STATUS_SOFT: f32 = 0.12;

// How round the two round corners are ([`outline`]) of the start card's Play, a card, a toast and the start card.
pub const CUT_PLAY: f32 = 14.0;
pub const CUT_CARD: f32 = 12.0;
pub const CUT_TOAST: f32 = 10.0;
pub const CUT_BANNER: f32 = 18.0;

// Type sizes: its label, detail, body, card title and page title.
pub const T_XS: f32 = 12.0;
pub const T_SM: f32 = 13.0;
pub const T_BASE: f32 = 14.0;
pub const T_LG: f32 = 17.0;
pub const T_HEADING: f32 = 34.0;

/// `c` at alpha `a` (0..1).
pub fn col(c: Rgb, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The ink at alpha `a`: hairlines, washes, a scrollbar.
pub fn white(a: f32) -> Color32 {
    col(INK, a)
}

/// Text at a level of the foreground: FG the ink, FG_SECONDARY the muted, FG_TERTIARY the faint, mixed between them;
/// below FG_TERTIARY the faint fading out.
pub fn ink(level: f32) -> Color32 {
    let l = level.clamp(0.0, 1.0);
    if l >= FG_SECONDARY {
        col(mix(MUTED, INK, (l - FG_SECONDARY) / (FG - FG_SECONDARY)), 1.0)
    } else if l >= FG_TERTIARY {
        col(mix(FAINT, MUTED, (l - FG_TERTIARY) / (FG_SECONDARY - FG_TERTIARY)), 1.0)
    } else {
        col(FAINT, l / FG_TERTIARY)
    }
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The accent's fill at `t` (0..1) along it: the lighter mint, the mint at 45 %, the teal (its accentFill).
pub fn accent_at(t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    if t < 0.45 { mix(ACCENT_INK, ACCENT, t / 0.45) } else { mix(ACCENT, TEAL, (t - 0.45) / 0.55) }
}

// ---- faces ------------------------------------------------------------------------------------------------------

pub const SEMIBOLD: &str = "semibold";
pub const MONO: &str = "mono";
/// Headings: SemiBold text from T_LG on.
pub const HEADING: &str = "heading";
pub const ICONS: &str = "icons";
/// The capitals' height over the em: Segoe UI's (both weights') and Georgia Bold's.
const TEXT_CAP: f32 = 0.7;
const HEADING_CAP: f32 = 0.692;

static TEXT_REGULAR: &[u8] = include_bytes!("../assets/fonts/PlusJakartaSans-Regular.ttf");

pub fn font(size: f32, semibold: bool) -> FontId {
    if semibold && size >= T_LG {
        return FontId::new(size, FontFamily::Name(HEADING.into()));
    }
    if semibold { FontId::new(size, FontFamily::Name(SEMIBOLD.into())) } else { FontId::new(size, FontFamily::Proportional) }
}

/// How high the capitals of [`font`]'s face are.
fn cap(size: f32, semibold: bool) -> f32 {
    size * if semibold && size >= T_LG { HEADING_CAP } else { TEXT_CAP }
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO.into()))
}

/// What the system's font folder gave: an icon face.
pub struct Faces {
    pub icons: bool,
}

/// The faces the top of this file names, each with those after it for the characters it lacks.
pub fn load_fonts(ctx: &egui::Context) -> Faces {
    let dir = std::env::var_os("WINDIR").map_or_else(|| std::path::PathBuf::from(r"C:\Windows"), std::path::PathBuf::from).join("Fonts");
    let mut defs = FontDefinitions::default();
    let fallback = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    defs.font_data.insert("jakarta".to_owned(), Arc::new(FontData::from_static(TEXT_REGULAR)));
    let mut load = |name: &'static str, file: &str| -> bool {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => {
                defs.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
                true
            }
            Err(_) => false,
        }
    };
    let text = load("bahnschrift", "bahnschrift.ttf");
    let segoe = load("segoe", "segoeui.ttf");
    let semibold = load("segoe-semibold", "seguisb.ttf");
    let georgia = load("georgia", "georgiab.ttf");
    let fluent = load("segoe-fluent", "SegoeIcons.ttf");
    let mdl2 = !fluent && load("segoe-mdl2", "segmdl2.ttf");
    let symbols = load("segoe-symbol", "seguisym.ttf");
    let chain = |first: &[(&str, bool)]| -> Vec<String> {
        let mut v: Vec<String> = first.iter().filter(|f| f.1).map(|f| f.0.to_owned()).collect();
        if symbols {
            v.push("segoe-symbol".into());
        }
        v.extend(fallback.iter().cloned());
        v
    };
    defs.families.insert(FontFamily::Proportional, chain(&[("segoe", segoe), ("jakarta", true)]));
    defs.families.insert(FontFamily::Name(SEMIBOLD.into()), chain(&[("segoe-semibold", semibold), ("segoe", segoe), ("jakarta", true)]));
    defs.families.insert(FontFamily::Name(HEADING.into()), chain(&[("georgia", georgia), ("segoe-semibold", semibold), ("jakarta", true)]));
    defs.families.insert(FontFamily::Name(MONO.into()), chain(&[("bahnschrift", text), ("jakarta", true), ("segoe", segoe)]));
    defs.families.insert(FontFamily::Monospace, chain(&[("bahnschrift", text), ("jakarta", true)]));
    defs.families.insert(FontFamily::Name(ICONS.into()), chain(&[("segoe-fluent", fluent), ("segoe-mdl2", mdl2)]));
    ctx.set_fonts(defs);
    Faces { icons: fluent || mdl2 }
}

pub fn style(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        s.visuals = egui::Visuals::dark();
        s.visuals.override_text_color = Some(white(FG));
        s.visuals.selection.bg_fill = col(ACCENT, 0.35);
        s.interaction.tooltip_delay = 10_000.0;
    });
}

// ---- text -------------------------------------------------------------------------------------------------------

/// The baseline's distance from a galley's top.
pub fn baseline(g: &Galley) -> f32 {
    g.rows.first().map_or(g.size().y * 0.8, |r| r.pos.y + r.row.glyphs.first().map_or(g.size().y * 0.75, |gl| gl.pos.y))
}

/// `g`'s top-left with its left, middle or right at `x` and the middle of its capitals (`cap` high) at `mid`.
fn place(g: &Galley, x: f32, mid: f32, align: Align, cap: f32) -> Pos2 {
    let w = g.size().x;
    let left = match align {
        Align::Min => x,
        Align::Center => x - w * 0.5,
        Align::Max => x - w,
    };
    pos2(left.round(), (mid + cap * 0.5 - baseline(g)).round())
}

/// `s` with its capitals' middle at `mid` and its left, middle or right at `x`. Its box.
#[allow(clippy::too_many_arguments)]
pub fn text(p: &Painter, x: f32, mid: f32, align: Align, s: &str, size: f32, semibold: bool, c: Color32) -> Rect {
    typed_text(p, x, mid, align, &lang::of(s), size, semibold, c)
}

/// The same for what the player typed: as it is.
#[allow(clippy::too_many_arguments)]
pub fn typed_text(p: &Painter, x: f32, mid: f32, align: Align, s: &str, size: f32, semibold: bool, c: Color32) -> Rect {
    let c = readable(mid, c);
    let g = p.layout_no_wrap(s.to_owned(), font(size, semibold), c);
    let at = place(&g, x, mid, align, cap(size, semibold));
    let r = Rect::from_min_size(at, g.size());
    p.galley(at, g, c);
    r
}

/// A tab's name, its middle at `c` (the labels' face at any size).
pub fn tab_text(p: &Painter, c: Pos2, s: &str, size: f32, ink: Color32) {
    text(p, c.x, c.y, Align::Center, s, size.min(T_LG - 0.5), true, ink);
}

pub fn measure_tab(p: &Painter, s: &str, size: f32) -> f32 {
    measure(p, s, size.min(T_LG - 0.5), true)
}

pub fn measure(p: &Painter, s: &str, size: f32, semibold: bool) -> f32 {
    p.layout_no_wrap(lang::of(s).to_string(), font(size, semibold), Color32::WHITE).size().x
}

/// `s` at `x`, cut at `room` with its last 16 px fading out instead of an ellipsis. Its width.
#[allow(clippy::too_many_arguments)]
pub fn fade_text(p: &Painter, x: f32, mid: f32, s: &str, size: f32, semibold: bool, c: Color32, room: f32) -> f32 {
    let c = readable(mid, c);
    if room <= 4.0 {
        return 0.0;
    }
    let f = font(size, semibold);
    let g = p.layout_no_wrap(lang::of(s).to_string(), f.clone(), c);
    if g.size().x <= room {
        let at = place(&g, x, mid, Align::Min, cap(size, semibold));
        let w = g.size().x;
        p.galley(at, g, c);
        return w;
    }
    let fade = 16.0f32.min(room * 0.5);
    let mut job = LayoutJob::default();
    if let Some(row) = g.rows.first() {
        for gl in &row.row.glyphs {
            let gx = gl.pos.x;
            if gx >= room {
                break;
            }
            let right = gx + gl.advance_width;
            let a = if right <= room - fade { 1.0 } else { ((room - gx) / (fade + gl.advance_width)).clamp(0.0, 1.0) };
            let mut fc = c;
            fc = fc.gamma_multiply(a);
            job.append(&gl.chr.to_string(), 0.0, egui::TextFormat { font_id: f.clone(), color: fc, ..Default::default() });
        }
    }
    let g2 = p.layout_job(job);
    let at = place(&g2, x, mid, Align::Min, cap(size, semibold));
    p.with_clip_rect(Rect::from_min_max(pos2(x, mid - size * 2.0), pos2(x + room, mid + size * 2.0)).intersect(p.clip_rect())).galley(at, g2, c);
    room
}

/// `s` cut at a character with an ellipsis so that it is at most `room` wide.
pub fn fit(p: &Painter, s: &str, size: f32, semibold: bool, room: f32) -> String {
    if room <= 0.0 {
        return String::new();
    }
    let s = &*lang::of(s);
    if measure(p, s, size, semibold) <= room {
        return s.to_owned();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid].iter().collect::<String>().trim_end().to_owned() + "\u{2026}";
        if measure(p, &t, size, semibold) <= room { lo = mid } else { hi = mid - 1 }
    }
    if lo == 0 {
        return String::new();
    }
    chars[..lo].iter().collect::<String>().trim_end().to_owned() + "\u{2026}"
}

/// Wrapped text, at most `width` wide.
pub fn wrapped(p: &Painter, s: &str, size: f32, c: Color32, width: f32, line_height: f32) -> Arc<Galley> {
    wrapped_to(p, s, size, c, width, line_height, usize::MAX)
}

/// ... of so many lines: the last one ends with an ellipsis if there is more.
pub fn wrapped_to(p: &Painter, s: &str, size: f32, c: Color32, width: f32, line_height: f32, rows: usize) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        lang::of(s).to_string(),
        egui::TextFormat { font_id: font(size, false), color: c, line_height: Some(line_height), ..Default::default() },
    );
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

/// `s` in the mono face (figures), placed as `text`. Its box.
pub fn mono_text(p: &Painter, x: f32, mid: f32, align: Align, s: &str, size: f32, c: Color32) -> Rect {
    let g = p.layout_no_wrap(lang::of(s).to_string(), mono(size), c);
    let at = place(&g, x, mid, align, size * TEXT_CAP);
    let r = Rect::from_min_size(at, g.size());
    p.galley(at, g, c);
    r
}

pub fn measure_mono(p: &Painter, s: &str, size: f32) -> f32 {
    p.layout_no_wrap(lang::of(s).to_string(), mono(size), Color32::WHITE).size().x
}

/// A drop, its left at `x` and its middle at `mid`.
pub fn drop(p: &Painter, x: f32, mid: f32, c: Color32) {
    let (r, at) = (4.0, pos2(x + 4.0, mid + 1.5));
    p.circle_filled(at, r, c);
    p.add(Shape::convex_polygon(vec![pos2(at.x, mid - 7.0), at + vec2(r * 0.88, -1.6), at + vec2(-r * 0.88, -1.6)], c, Stroke::NONE));
}

/// A section's title behind a drop.
pub fn caps(p: &Painter, x: f32, mid: f32, s: &str, c: Color32) {
    // (On the rum's surface it gets a dark ground, or the gold would run through it.)
    let ground = Rect::from_min_max(pos2(x - 8.0, mid - 12.0), pos2(x + 26.0 + measure(p, s, T_BASE, true), mid + 12.0));
    let dark = in_rum(ground);
    if dark > 0.66 {
        p.rect_filled(ground, CornerRadius::same(8), col([20, 10, 6], (dark - 0.66) / 0.28 * 0.94));
    }
    drop(p, x, mid, col(ACCENT, 1.0));
    text(p, x + 16.0, mid, Align::Min, s, T_BASE, true, c);
}

// ---- motion -----------------------------------------------------------------------------------------------------

/// An ease-out curve: a quick start, a long settle.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(4)
}

/// Values that follow their targets (exponentially, snapping when close), asking for frames only while one still
/// moves: an idle window draws nothing.
#[derive(Default)]
pub struct Anim {
    values: HashMap<Id, f32>,
}

impl Anim {
    /// `id`'s value moved toward `target` at `rate` a second; it starts at `target`, and snaps within `eps`.
    pub fn follow(&mut self, ctx: &egui::Context, id: Id, target: f32, rate: f32, eps: f32) -> f32 {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 1.0 / 30.0);
        let v = self.values.entry(id).or_insert(target);
        if (*v - target).abs() > eps {
            *v += (target - *v) * (1.0 - (-rate * dt).exp());
            if (*v - target).abs() <= eps {
                *v = target;
            } else {
                ctx.request_repaint();
            }
        } else {
            *v = target;
        }
        *v
    }

    /// A 0..1 value for a hover or a state: about 150 ms to settle at `rate` 22.
    pub fn unit(&mut self, ctx: &egui::Context, id: Id, on: bool, rate: f32) -> f32 {
        self.follow(ctx, id, if on { 1.0 } else { 0.0 }, rate, 0.004)
    }

    pub fn set(&mut self, id: Id, v: f32) {
        self.values.insert(id, v);
    }

    /// Whether `id`'s value is where it goes to.
    pub fn rests(&self, id: Id, target: f32) -> bool {
        self.values.get(&id).is_none_or(|v| *v == target)
    }
}

// ---- shapes -----------------------------------------------------------------------------------------------------

/// A soft drop shadow under `r`.
pub fn shadow(p: &Painter, r: Rect, offset_y: f32, blur: f32, alpha: f32) {
    glow(p, r, offset_y, blur, Color32::from_black_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8));
}

/// `r` blurred in `c`, `offset_y` lower: a shadow, or the glow under Play.
pub fn glow(p: &Painter, r: Rect, offset_y: f32, blur: f32, c: Color32) {
    let s = egui::epaint::Shadow { offset: [0, offset_y.round() as i8], blur: blur.round().clamp(0.0, 255.0) as u8, spread: 0, color: c };
    p.add(s.as_shape(r, LEAF));
}

/// The corners of what is small: soft all round, as a bottle's.
pub const LEAF: CornerRadius = CornerRadius { nw: 7, ne: 7, sw: 7, se: 7 };

/// `r`'s outline, clockwise from its top-left, its corners rounded by `round` (square at 0).
pub fn outline(r: Rect, round: f32) -> Vec<Pos2> {
    let c = round.min(r.width() * 0.5).min(r.height() * 0.5);
    if c < 0.5 {
        return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    }
    let steps = 8;
    let quarter = std::f32::consts::FRAC_PI_2;
    let i = r.shrink(c);
    [(i.left_top(), 2.0), (i.right_top(), 3.0), (i.right_bottom(), 0.0), (i.left_bottom(), 1.0)]
        .into_iter()
        .flat_map(|(centre, from)| {
            (0..=steps).map(move |k| {
                let at = (from + k as f32 / steps as f32) * quarter;
                centre + vec2(at.cos(), at.sin()) * c
            })
        })
        .collect()
}

/// `r` filled, its corners rounded by `cut`, with a hairline of `edge` just inside the outline (each left out when clear).
pub fn chamfer(p: &Painter, r: Rect, cut: f32, fill: Color32, edge: Color32) {
    if r.width() < 1.0 || r.height() < 1.0 {
        return;
    }
    if fill.a() > 0 {
        p.add(Shape::convex_polygon(outline(r, cut), fill, Stroke::NONE));
    }
    if edge.a() > 0 {
        // Half a point in, so that the hairline lies on whole pixels at 100 %; the cut moved in with it.
        p.add(Shape::closed_line(outline(r.shrink(0.5), cut), Stroke::new(1.0, edge)));
    }
}

/// A card: `r` in `fill`, its corners rounded by `cut`, its edge the ink at `ring`.
pub fn panel(p: &Painter, r: Rect, cut: f32, fill: Color32, ring: f32) {
    let dark = in_rum(r);
    if dark > 0.0 {
        fill_mesh(p, &outline(r, cut), |_| col([20, 10, 6], dark));
    }
    chamfer(p, r, cut, fill, white(ring));
    // Light in the pane: from its upper edge, gone at a third of a tall one.
    let lit = r.height().min(90.0) * 0.6;
    fill_mesh(p, &outline(r, cut), |q| white(0.075 * (1.0 - (q.y - r.top()) / lit).clamp(0.0, 1.0)));
    // A pane wholly in the rum is a block of ice: a pale edge, and light on its upper left corner. (Straight, and dark inside: its words are to be read.)
    let ice = ((r.top() - RUM.with(std::cell::Cell::get) - 8.0) / 24.0).clamp(0.0, 1.0);
    if ice > 0.0 {
        chamfer(p, r, cut, col(ICE, 0.09 * ice), col(ICE, 0.55 * ice));
        // (The block is thick: its inner face.)
        chamfer(p, r.shrink(5.0), cut - 4.0, col([14, 12, 12], 0.34 * ice), col(ICE, 0.15 * ice));
        let (x, y) = (r.left() + cut + 3.0, r.top() + cut + 3.0);
        let glint = Stroke::new(1.8, white(0.75 * ice));
        p.line_segment([pos2(x, r.top() + 3.0), pos2(x + 26.0, r.top() + 3.0)], glint);
        p.line_segment([pos2(r.left() + 3.0, y), pos2(r.left() + 3.0, (y + 12.0).min(r.bottom() - cut))], glint);
    }
    pointer_light(p, r, cut);
}

/// How far the pointer's light reaches.
const LIGHT: f32 = 320.0;

/// The pointer's light at a point `d` from it: 1 there, nothing from [`LIGHT`] on.
fn lit_at(d: f32) -> f32 {
    let left = (1.0 - d / LIGHT).clamp(0.0, 1.0);
    left * left
}

/// Light around the pointer in a pane's body and, stronger, along its edge (after Tequila's launcher).
fn pointer_light(p: &Painter, r: Rect, cut: f32) {
    let Some(at) = p.ctx().input(|i| i.pointer.hover_pos()).filter(|q| r.distance_to_pos(*q) < LIGHT) else { return };
    let cut = cut.min(r.width() * 0.5).min(r.height() * 0.5);
    let light = |q: Pos2, a: f32| col(ACCENT_INK, a * lit_at(q.distance(at)));
    // The body: columns that end on the outline, so that the round corners are lit to their edge.
    let steps = |from: f32, to: f32, each: f32| {
        let n = ((to - from) / each).ceil().max(1.0) as usize;
        (0..n).map(move |k| from + (to - from) * k as f32 / n as f32)
    };
    let xs: Vec<f32> = steps(r.left(), r.left() + cut, 1.5).chain(steps(r.left() + cut, r.right() - cut, 24.0)).chain(steps(r.right() - cut, r.right(), 1.5)).chain([r.right()]).collect();
    let rows = (r.height() / 24.0).ceil().max(1.0) as u32;
    let mut m = Mesh::default();
    for (k, &x) in xs.iter().enumerate() {
        let into = (cut - (x - r.left()).min(r.right() - x)).max(0.0);
        let inset = cut - (cut * cut - into * into).max(0.0).sqrt();
        for j in 0..=rows {
            let q = pos2(x, r.top() + inset + (r.height() - 2.0 * inset) * j as f32 / rows as f32);
            m.colored_vertex(q, light(q, 0.09));
            if k > 0 && j > 0 {
                let v = k as u32 * (rows + 1) + j;
                m.add_triangle(v, v - 1, v - rows - 1);
                m.add_triangle(v - 1, v - rows - 2, v - rows - 1);
            }
        }
    }
    p.add(Shape::mesh(m));
    // The edge, in pieces short enough for the light to fade along it.
    let pts = outline(r.shrink(0.5), cut);
    let edge = pts.iter().enumerate().flat_map(|(k, &a)| {
        let b = pts[(k + 1) % pts.len()];
        steps(0.0, 1.0, 12.0 / (b - a).length().max(1.0)).map(move |t| a + (b - a) * t)
    });
    let ring = egui::epaint::PathStroke::new_uv(1.0, move |_, q| col(ACCENT_INK, 0.60 * lit_at(q.distance(at))));
    p.add(egui::epaint::PathShape::closed_line(edge.collect(), ring));
}

/// The accent's fill over `r` (135 degrees: the lighter mint at the top-left, the teal at the bottom-right), its
/// corners rounded by `cut`, at alpha `a`.
pub fn accent_fill(p: &Painter, r: Rect, cut: f32, a: f32) {
    if r.width() < 1.0 || r.height() < 1.0 || a <= 0.0 {
        return;
    }
    let d = vec2(1.0, 1.0) / 2f32.sqrt();
    let t0 = r.left_top().to_vec2().dot(d);
    let span = (r.right_bottom().to_vec2().dot(d) - t0).max(1.0);
    fill_mesh(p, &outline(r, cut), |q| col(accent_at((q.to_vec2().dot(d) - t0) / span), a));
}

/// A convex outline (clockwise) filled with a colour for each place (`at`): its edges split every 8 points so that
/// the colour follows them, and feathered over a pixel as egui's own shapes are.
fn fill_mesh(p: &Painter, pts: &[Pos2], at: impl Fn(Pos2) -> Color32) {
    let n = pts.len();
    let mut dense = Vec::new();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let k = ((b - a).length() / 8.0).ceil().max(1.0) as usize;
        for j in 0..k {
            dense.push(a + (b - a) * (j as f32 / k as f32));
        }
    }
    let m = dense.len();
    // The outward normal of the edge from `a` to `b` (y down, clockwise: its right-hand side).
    let normal = |a: Pos2, b: Pos2| {
        let e = b - a;
        vec2(e.y, -e.x).normalized()
    };
    let feather = 1.0 / p.pixels_per_point();
    let centre = (pts.iter().fold(Vec2::ZERO, |s, q| s + q.to_vec2()) / n as f32).to_pos2();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, at(centre));
    for i in 0..m {
        let (prev, q, next) = (dense[(i + m - 1) % m], dense[i], dense[(i + 1) % m]);
        let (n1, n2) = (normal(prev, q), normal(q, next));
        let bis = (n1 + n2).normalized();
        let off = bis * (feather * 0.5 / bis.dot(n1).max(0.3));
        mesh.colored_vertex(q - off, at(q));
        mesh.colored_vertex(q + off, Color32::TRANSPARENT);
    }
    for i in 0..m as u32 {
        let j = (i + 1) % m as u32;
        let (a_in, a_out, b_in, b_out) = (1 + 2 * i, 2 + 2 * i, 1 + 2 * j, 2 + 2 * j);
        mesh.add_triangle(0, a_in, b_in);
        mesh.add_triangle(a_in, a_out, b_out);
        mesh.add_triangle(a_in, b_out, b_in);
    }
    p.add(Shape::mesh(mesh));
}

/// Kelvaroq's sky over `r`: its glows, here of the sea (top) and of rum (bottom right), each fading
/// from its middle to nothing at its edge.
pub fn sky(p: &Painter, r: Rect) {
    for (c, a, at, size) in [(DEEP, 0.62, (0.12, 0.0), (0.60, 0.80)), (DEEP, 0.34, (0.80, 0.25), (0.40, 0.55)), (VIOLET, 0.72, (0.95, 1.05), (0.72, 0.80)), (ACCENT, 0.20, (0.88, 1.10), (0.50, 0.50))] {
        let centre = pos2(r.left() + r.width() * at.0, r.top() + r.height() * at.1);
        glow_ellipse(p, centre, vec2(r.width() * size.0, r.height() * size.1), col(c, a));
    }
}

/// `c` at `centre`, fading smoothly to nothing at `radii` from it.
pub fn glow_ellipse(p: &Painter, centre: Pos2, radii: Vec2, c: Color32) {
    const SEGMENTS: u32 = 48;
    const RINGS: u32 = 8;
    let mut m = Mesh::default();
    m.colored_vertex(centre, c);
    for k in 1..=RINGS {
        let f = k as f32 / RINGS as f32;
        let left = 1.0 - f;
        let ck = c.gamma_multiply(left * left * (3.0 - 2.0 * left));
        for s in 0..SEGMENTS {
            let ang = s as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            m.colored_vertex(centre + vec2(ang.cos() * radii.x * f, ang.sin() * radii.y * f), ck);
        }
    }
    let at = |k: u32, s: u32| 1 + (k - 1) * SEGMENTS + s % SEGMENTS;
    for s in 0..SEGMENTS {
        m.add_triangle(0, at(1, s), at(1, s + 1));
        for k in 1..RINGS {
            m.add_triangle(at(k, s), at(k + 1, s), at(k + 1, s + 1));
            m.add_triangle(at(k, s), at(k + 1, s + 1), at(k, s + 1));
        }
    }
    p.add(Shape::mesh(m));
}

/// Button colours: fill at rest, under the pointer, pressed; the text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tint {
    /// The one thing to do: filled with the accent.
    Primary,
    /// Secondary (Kelvaroq's button): no fill, a strong edge, ink text.
    Secondary,
    /// Ghost: no fill and no edge; muted text, the ink under the pointer.
    Ghost,
    /// Danger: the danger's edge and text.
    Danger,
}

/// A button's face: `hot` 0..1 under the pointer, `down` pressed, `enabled`. The text's colour.
pub fn button_face(p: &Painter, r: Rect, tint: Tint, hot: f32, down: bool, enabled: bool) -> Color32 {
    let k = if enabled { 1.0 } else { 0.42 };
    let press = if down { 0.05 } else { 0.0 };
    let clear = Color32::TRANSPARENT;
    match tint {
        Tint::Primary => {
            chamfer(p, r, LEAF.nw as f32, col(ACCENT, (0.90 + 0.10 * hot - press) * k), clear);
            col(INK_ON_PRIMARY, k)
        }
        Tint::Secondary => {
            let edge = BORDER_HEAVY + (BORDER_HOT - BORDER_HEAVY) * hot;
            chamfer(p, r, LEAF.nw as f32, white((HOVER * hot + press) * k), white(edge * k));
            ink(FG).gamma_multiply(k)
        }
        Tint::Ghost => {
            chamfer(p, r, LEAF.nw as f32, white((HOVER * hot + press) * k), clear);
            ink(FG_SECONDARY + (FG - FG_SECONDARY) * hot).gamma_multiply(k)
        }
        Tint::Danger => {
            chamfer(p, r, LEAF.nw as f32, col(ERROR, (STATUS_SOFT * hot + press) * k), col(ERROR, 0.45 * k));
            col(ERROR, k)
        }
    }
}

/// The start card's Play (Kelvaroq's): the accent's fill, soft corners, a glow of it below and the
/// light on its top half; washed white under the pointer, a little smaller pressed. Unusable, a Secondary button's
/// face. The text's colour.
pub fn play_face(p: &Painter, r: Rect, hot: f32, down: bool, enabled: bool) -> Color32 {
    if !enabled {
        return button_face(p, r, Tint::Secondary, 0.0, false, false);
    }
    let r = if down { r.shrink2(r.size() * 0.0125) } else { r };
    let cut = CUT_PLAY.min(r.height() * 0.4);
    glow(p, r.shrink2(vec2(2.0, 2.0)), 5.0, 22.0, col(ACCENT, 0.22 + 0.16 * hot));
    accent_fill(p, r, cut, 1.0);
    let (top, h) = (r.top(), r.height());
    fill_mesh(p, &outline(r, cut), |q| col([255, 255, 255], 0.275 * (1.0 - ((q.y - top) / h / 0.55).clamp(0.0, 1.0))));
    chamfer(p, r, cut, col([255, 255, 255], 0.22 * hot), Color32::TRANSPARENT);
    col(INK_ON_PRIMARY, 1.0)
}

/// A switch (Kelvaroq's): a square track and a square knob; on, the track takes the accent's fill (the amber's when
/// `warn`) and the knob, now at the right, its dark ink. `on` 0..1 slides it.
pub fn switch(p: &Painter, r: Rect, on: f32, hot: f32, warn: bool) {
    chamfer(p, r, LEAF.nw as f32, col(FIELD, 1.0), Color32::TRANSPARENT);
    if on > 0.0 {
        if warn {
            chamfer(p, r, LEAF.nw as f32, col(WARNING, on), Color32::TRANSPARENT);
        } else {
            accent_fill(p, r, LEAF.nw as f32, on);
        }
    }
    let off_edge = white(BORDER_HEAVY + (BORDER_HOT - BORDER_HEAVY) * hot);
    let on_edge = col(if warn { WARNING } else { ACCENT }, 1.0);
    p.rect_stroke(r, LEAF, Stroke::new(1.0, off_edge.lerp_to_gamma(on_edge, on)), StrokeKind::Inside);
    let knob = 14.0f32.min(r.height() - 6.0);
    let m = (r.height() - knob) * 0.5;
    let x = r.left() + m + (r.width() - 2.0 * m - knob) * on;
    let kr = Rect::from_min_size(pos2(x, r.center().y - knob * 0.5), vec2(knob, knob));
    p.rect_filled(kr, CornerRadius::same(7), col(mix(MUTED, INK_ON_PRIMARY, on), 1.0));
}

// ---- icons ------------------------------------------------------------------------------------------------------

/// An icon: a glyph of Segoe Fluent Icons (or Segoe MDL2 Assets), else a few lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Page(Icon),
    ChevronDown,
    Check,
    Minimise,
    Maximise,
    Restore,
    Close,
    Undo,
    FolderOpen,
    Info,
    Warning,
}

impl Glyph {
    fn code(self) -> char {
        match self {
            Glyph::Page(i) => match i {
                Icon::Play => '\u{E768}',
                Icon::Star => '\u{E734}',
                Icon::Cog => '\u{E713}',
                Icon::Monitor => '\u{E7F4}',
                Icon::Gauge => '\u{EC4A}',
                Icon::Sun => '\u{E706}',
                Icon::Grid => '\u{E80A}',
                Icon::Page => '\u{E8A5}',
                Icon::Sync => '\u{E895}',
                Icon::Puzzle => '\u{EA86}',
                Icon::Info => '\u{E946}',
                Icon::Disk => '\u{E74E}',
                Icon::Folder => '\u{E8B7}',
                Icon::Gamepad => '\u{E7FC}',
                Icon::Keyboard => '\u{E765}',
                Icon::Bolt => '\u{E945}',
                Icon::Chip => '\u{E950}',
                Icon::Picture => '\u{E8B9}',
                Icon::Sliders => '\u{E9E9}',
                Icon::People => '\u{E716}',
            },
            Glyph::ChevronDown => '\u{E70D}',
            Glyph::Check => '\u{E73E}',
            Glyph::Minimise => '\u{E921}',
            Glyph::Maximise => '\u{E922}',
            Glyph::Restore => '\u{E923}',
            Glyph::Close => '\u{E8BB}',
            Glyph::Undo => '\u{E7A7}',
            Glyph::FolderOpen => '\u{E838}',
            Glyph::Info => '\u{E946}',
            Glyph::Warning => '\u{E7BA}',
        }
    }
}

/// `g` centred on `c`, `size` px (`icon-2xs` 14, `icon-xs` 16, `icon-sm` 18). `font_icons`: the icon face loaded.
pub fn glyph(p: &Painter, g: Glyph, c: Pos2, size: f32, color: Color32, font_icons: bool) {
    if font_icons {
        let gal = p.layout_no_wrap(g.code().to_string(), FontId::new(size, FontFamily::Name(ICONS.into())), color);
        let s = gal.size();
        p.galley(pos2((c.x - s.x * 0.5).round(), (c.y - s.y * 0.5).round()), gal, color);
        return;
    }
    let st = Stroke::new(1.4, color);
    let h = size * 0.5;
    match g {
        Glyph::Page(i) => drawn_icon(p, i, c.x, c.y, size, color),
        Glyph::ChevronDown => {
            p.add(Shape::line(vec![pos2(c.x - h * 0.6, c.y - h * 0.25), pos2(c.x, c.y + h * 0.35), pos2(c.x + h * 0.6, c.y - h * 0.25)], st));
        }
        Glyph::Check => {
            p.add(Shape::line(vec![pos2(c.x - h * 0.7, c.y), pos2(c.x - h * 0.2, c.y + h * 0.5), pos2(c.x + h * 0.75, c.y - h * 0.5)], st));
        }
        Glyph::Minimise => {
            p.line_segment([pos2(c.x - h * 0.6, c.y), pos2(c.x + h * 0.6, c.y)], Stroke::new(1.0, color));
        }
        Glyph::Maximise => {
            let d = h * 0.55;
            p.rect_stroke(Rect::from_center_size(c, vec2(2.0 * d, 2.0 * d)), CornerRadius::ZERO, Stroke::new(1.0, color), StrokeKind::Inside);
        }
        Glyph::Restore => {
            let d = h * 0.45;
            p.rect_stroke(Rect::from_center_size(c + vec2(-1.5, 1.5), vec2(2.0 * d, 2.0 * d)), CornerRadius::ZERO, Stroke::new(1.0, color), StrokeKind::Inside);
            p.line_segment([pos2(c.x - d + 1.5, c.y - d - 1.5), pos2(c.x + d + 1.5, c.y - d - 1.5)], Stroke::new(1.0, color));
            p.line_segment([pos2(c.x + d + 1.5, c.y - d - 1.5), pos2(c.x + d + 1.5, c.y + d - 1.5)], Stroke::new(1.0, color));
        }
        Glyph::Close => {
            let d = h * 0.55;
            p.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], Stroke::new(1.0, color));
            p.line_segment([pos2(c.x - d, c.y + d), pos2(c.x + d, c.y - d)], Stroke::new(1.0, color));
        }
        Glyph::Undo => {
            let pts: Vec<Pos2> = (0..=12).map(|k| {
                let a = std::f32::consts::PI * (1.1 + 1.3 * k as f32 / 12.0);
                pos2(c.x + a.cos() * h * 0.6, c.y + a.sin() * h * 0.6)
            }).collect();
            p.add(Shape::line(pts, st));
        }
        Glyph::FolderOpen => drawn_icon(p, Icon::Folder, c.x, c.y, size, color),
        Glyph::Info | Glyph::Warning => {
            p.circle_stroke(c, h * 0.8, st);
            p.line_segment([pos2(c.x, c.y - h * 0.1), pos2(c.x, c.y + h * 0.4)], st);
            p.circle_filled(pos2(c.x, c.y - h * 0.4), 1.0, color);
        }
    }
}

/// A page's icon in lines, when no icon face is there.
fn drawn_icon(p: &Painter, which: Icon, cx: f32, cy: f32, s: f32, c: Color32) {
    let st = Stroke::new(1.3, c);
    let h = s * 0.5;
    let at = |x: f32, y: f32| pos2(cx + x * h, cy + y * h);
    use std::f32::consts::PI;
    match which {
        Icon::Monitor => {
            p.rect_stroke(Rect::from_min_max(at(-1.0, -0.8), at(1.0, 0.45)), CornerRadius::ZERO, st, StrokeKind::Middle);
            p.line_segment([at(-0.5, 0.85), at(0.5, 0.85)], st);
        }
        Icon::Gamepad => {
            p.rect_stroke(Rect::from_min_max(at(-1.0, -0.5), at(1.0, 0.55)), CornerRadius::ZERO, st, StrokeKind::Middle);
        }
        Icon::Gauge => {
            let pts = vec![at(0.0, -1.0), at(0.22, -0.22), at(1.0, 0.0), at(0.22, 0.22), at(0.0, 1.0), at(-0.22, 0.22), at(-1.0, 0.0), at(-0.22, -0.22)];
            p.add(Shape::closed_line(pts, st));
        }
        Icon::Sun => {
            p.circle_stroke(pos2(cx, cy), h * 0.42, st);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                p.line_segment([pos2(cx + a.cos() * h * 0.66, cy + a.sin() * h * 0.66), pos2(cx + a.cos() * h, cy + a.sin() * h)], st);
            }
        }
        Icon::Sync | Icon::Info | Icon::Cog => {
            p.circle_stroke(pos2(cx, cy), h * 0.8, st);
        }
        Icon::Play => {
            p.add(Shape::closed_line(vec![at(-0.55, -0.8), at(0.8, 0.0), at(-0.55, 0.8)], st));
        }
        Icon::Star => {
            let pts: Vec<Pos2> = (0..10).map(|i| {
                let r = if i % 2 == 0 { 1.0 } else { 0.43 };
                let a = -PI * 0.5 + PI / 5.0 * i as f32;
                pos2(cx + a.cos() * r * h, cy + a.sin() * r * h)
            }).collect();
            p.add(Shape::closed_line(pts, st));
        }
        Icon::Folder => {
            p.add(Shape::closed_line(vec![at(-1.0, -0.72), at(-0.3, -0.72), at(-0.1, -0.48), at(1.0, -0.48), at(1.0, 0.78), at(-1.0, 0.78)], st));
        }
        Icon::Grid | Icon::Page | Icon::Puzzle | Icon::Disk => {
            p.rect_stroke(Rect::from_min_max(at(-0.7, -0.8), at(0.7, 0.8)), CornerRadius::ZERO, st, StrokeKind::Middle);
        }
        Icon::Keyboard => {
            p.rect_stroke(Rect::from_min_max(at(-1.0, -0.62), at(1.0, 0.62)), CornerRadius::ZERO, st, StrokeKind::Middle);
        }
        Icon::Picture => {
            p.rect_stroke(Rect::from_min_max(at(-1.0, -0.75), at(1.0, 0.75)), CornerRadius::ZERO, st, StrokeKind::Middle);
            p.add(Shape::line(vec![at(-1.0, 0.5), at(-0.35, -0.15), at(0.1, 0.3), at(0.45, 0.0), at(1.0, 0.5)], st));
        }
        Icon::Chip => {
            p.rect_stroke(Rect::from_min_max(at(-0.6, -0.6), at(0.6, 0.6)), CornerRadius::ZERO, st, StrokeKind::Middle);
            for x in [-0.3, 0.3] {
                for (a, b) in [(-1.0, -0.6), (0.6, 1.0)] {
                    p.line_segment([at(x, a), at(x, b)], st);
                    p.line_segment([at(a, x), at(b, x)], st);
                }
            }
        }
        Icon::People => {
            for (x, y, r) in [(-0.35, -0.4, 0.36), (0.55, -0.25, 0.27)] {
                p.circle_stroke(at(x, y), r * h, st);
            }
            p.add(Shape::line(vec![at(-1.0, 0.8), at(-0.85, 0.3), at(0.15, 0.3), at(0.3, 0.8)], st));
            p.add(Shape::line(vec![at(0.4, 0.3), at(0.9, 0.3), at(1.0, 0.8)], st));
        }
        Icon::Bolt => {
            p.add(Shape::closed_line(vec![at(0.25, -1.0), at(-0.65, 0.15), at(-0.05, 0.15), at(-0.25, 1.0), at(0.65, -0.2), at(0.05, -0.2)], st));
        }
        Icon::Sliders => {
            for (y, x) in [(-0.6, 0.35), (0.0, -0.4), (0.6, 0.1)] {
                p.line_segment([at(-1.0, y), at(1.0, y)], st);
                p.circle_filled(at(x, y), h * 0.2, c);
            }
        }
    }
}

/// A solid play triangle (the primary button's), its middle at `c`, `s` high.
pub fn play_mark(p: &Painter, c: Pos2, s: f32, color: Color32) {
    let h = s * 0.5;
    p.add(Shape::convex_polygon(vec![pos2(c.x - h * 0.7, c.y - h), pos2(c.x + h * 0.95, c.y), pos2(c.x - h * 0.7, c.y + h)], color, Stroke::NONE));
}

/// A picture compiled in, made a texture once.
fn picture(p: &Painter, name: &'static str, image: impl FnOnce() -> egui::ColorImage) -> egui::TextureId {
    let id = Id::unique(name);
    let there = p.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id));
    there
        .unwrap_or_else(|| {
            let options = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
            let made = p.ctx().load_texture(name, image(), options);
            p.ctx().data_mut(|d| d.insert_temp(id, made.clone()));
            made
        })
        .id()
}

/// The app's mark (also the window's icon).
pub fn app_mark(p: &Painter, r: Rect) {
    let mark = picture(p, "rum-mark", || egui::ColorImage::from_rgba_unmultiplied([MARK_SIZE; 2], MARK));
    p.image(mark, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
}

/// The marks of `LINKS`' pages, side by side in their order (art/links.py draws them).
static LINKS: &[u8] = include_bytes!("../assets/links.rgba");
const LINK_SIZE: usize = 96;

pub fn link_mark(p: &Painter, r: Rect, n: usize, tint: Color32) {
    mark_of(p, r, n, tint, "rum-links", |rgba| rgba.to_vec());
}

/// The same in one colour, for the rum of the window's foot.
pub fn link_mark_plain(p: &Painter, r: Rect, n: usize, tint: Color32) {
    mark_of(p, r, n, tint, "rum-links-plain", |rgba| rgba.chunks_exact(4).flat_map(|c| [255, 255, 255, c[3]]).collect());
}

fn mark_of(p: &Painter, r: Rect, n: usize, tint: Color32, name: &'static str, texels: fn(&[u8]) -> Vec<u8>) {
    let many = LINKS.len() / (4 * LINK_SIZE * LINK_SIZE);
    let all = picture(p, name, || egui::ColorImage::from_rgba_unmultiplied([LINK_SIZE * many, LINK_SIZE], &texels(LINKS)));
    let wide = 1.0 / many as f32;
    p.image(all, r, Rect::from_min_max(pos2(n as f32 * wide, 0.0), pos2((n + 1) as f32 * wide, 1.0)), tint);
}

/// Rum in a glass: how high it stands (a share of the height, from the top), how high its waves are, and how far they have run.
#[derive(Clone, Copy)]
pub struct Rum {
    pub level: f32,
    pub waves: f32,
    pub run: f32,
}

impl Rum {
    /// At rest, as in the logo.
    pub const STILL: Rum = Rum { level: 0.52, waves: 0.025, run: 0.0 };
}

/// How wide the name is when it is `h` high.
pub fn word_width(h: f32) -> f32 {
    h * WORD_SIZE[0] as f32 / WORD_SIZE[1] as f32
}

/// The name, `h` high with its left at `x`: letters of cream paper, with `rum` in them.
pub fn wordmark(p: &Painter, x: f32, mid: f32, h: f32, rum: Rum) {
    let word = picture(p, "rum-word", || egui::ColorImage::from_rgba_unmultiplied(WORD_SIZE, &WORD.iter().flat_map(|&a| [255, 255, 255, a]).collect::<Vec<u8>>()));
    let r = Rect::from_min_size(pos2(x, mid - h * 0.5), vec2(word_width(h), h));
    p.image(word, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), col(INK, 1.0));
    const COLUMNS: u32 = 96;
    let mut m = Mesh::with_texture(word);
    let mut at = |u: f32, v: f32, c: Rgb| {
        let v = v.clamp(0.0, 1.0);
        m.vertices.push(egui::epaint::Vertex { pos: pos2(r.left() + r.width() * u, r.top() + r.height() * v), uv: pos2(u, v), color: col(c, 1.0) });
    };
    // (Its top edge bright where the light catches it, then the rum, darker the deeper.)
    for k in 0..=COLUMNS {
        let u = k as f32 / COLUMNS as f32;
        let a = u * std::f32::consts::TAU * 4.4 + rum.run;
        let top = rum.level + rum.waves * (a.sin() + 0.45 * (a * 1.9 - rum.run * 0.6 + 1.0).sin());
        for (v, c) in [(top, [255, 236, 190]), (top + 0.035, [255, 236, 190]), (top + 0.036, mix(ACCENT_INK, [184, 84, 22], top)), (1.0, [184, 84, 22])] {
            at(u, v, c);
        }
    }
    for k in 0..COLUMNS {
        for row in 0..3 {
            let a = k * 4 + row;
            m.add_triangle(a, a + 1, a + 4);
            m.add_triangle(a + 1, a + 5, a + 4);
        }
    }
    p.add(Shape::mesh(m));
}

/// How much of a banner `h` high its rum (left) and its cask (right) take.
pub fn banner_ends(h: f32) -> [f32; 2] {
    let whole = h * BANNER_SIZE[0] as f32 / BANNER_SIZE[1] as f32;
    BANNER_ENDS.map(|part| part * whole)
}

/// A page's banner, as wide as `r`: a card of glass, rum behind a wavy edge at its left, the head of a cask at its right.
pub fn banner(p: &Painter, r: Rect) {
    let art = picture(p, "rum-banner", || egui::ColorImage::from_rgba_unmultiplied(BANNER_SIZE, BANNER));
    p.rect_filled(r, CornerRadius::same(CUT_BANNER as u8), col([20, 10, 6], in_rum(r)));
    p.rect_filled(r, CornerRadius::same(CUT_BANNER as u8), col(CARD, 0.62));
    let [left, right] = banner_ends(r.height());
    let [l, e] = BANNER_ENDS;
    // (The rounded corners cut the picture; between its ends it is clear.)
    let round = CUT_BANNER as u8;
    let ends = [
        (r.left(), r.left() + left, 0.0, l, CornerRadius { nw: round, sw: round, ne: 0, se: 0 }),
        (r.right() - right, r.right(), 1.0 - e, 1.0, CornerRadius { nw: 0, sw: 0, ne: round, se: round }),
    ];
    for (x0, x1, u0, u1, corners) in ends {
        let mut shape = egui::epaint::RectShape::filled(Rect::from_min_max(pos2(x0, r.top()), pos2(x1, r.bottom())), corners, Color32::WHITE);
        shape = shape.with_texture(art, Rect::from_min_max(pos2(u0, 0.0), pos2(u1, 1.0)));
        p.add(shape);
    }
    p.rect_stroke(r, CornerRadius::same(round), Stroke::new(1.0, white(BORDER)), StrokeKind::Inside);
}

const ICE: Rgb = [222, 240, 246];

/// A piece of ice in the rum: `r` turned by `tilt` (radians), `hot` 0 to 1 under the pointer.
pub fn ice(p: &Painter, r: Rect, tilt: f32, hot: f32) {
    let (sin, cos) = tilt.sin_cos();
    let turned = |v: Vec2| r.center() + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
    // A block with round corners, `less` smaller on every side.
    let block = |less: f32, round: f32| {
        let half = r.size() * 0.5 - Vec2::splat(less);
        let corners = [(1.0, 1.0, 0.0), (-1.0, 1.0, 1.0), (-1.0, -1.0, 2.0), (1.0, -1.0, 3.0)];
        corners.into_iter().flat_map(|(sx, sy, n)| (0..=4).map(move |k| (sx, sy, (n + k as f32 / 4.0) * std::f32::consts::FRAC_PI_2)))
            .map(|(sx, sy, a)| turned(vec2(sx * (half.x - round) + round * a.cos(), sy * (half.y - round) + round * a.sin())))
            .collect::<Vec<_>>()
    };
    p.add(Shape::convex_polygon(block(0.0, 7.0), col(ICE, 0.24 + 0.14 * hot), Stroke::new(1.2, col(ICE, 0.62 + 0.30 * hot))));
    p.add(Shape::convex_polygon(block(4.0, 5.0), col([70, 30, 8], 0.34), Stroke::new(1.0, col(ICE, 0.16))));
    // (Light on its upper left edge.)
    let half = r.size() * 0.5;
    p.line_segment([turned(vec2(8.0 - half.x, 2.4 - half.y)), turned(vec2((18.0 - half.x).min(half.x - 8.0), 2.4 - half.y))], Stroke::new(1.6, white(0.85)));
    p.line_segment([turned(vec2(2.4 - half.x, 8.0 - half.y)), turned(vec2(2.4 - half.x, 13.0 - half.y))], Stroke::new(1.6, white(0.60)));
}

/// Words and marks on the rum: cream.
pub const ON_RUM: Rgb = [255, 240, 214];

/// A pour, in seconds: how long it lasts with its rings and bubbles, how long the stream falls, and when it stops.
pub const POUR: f32 = 1.9;
pub const FALLS: f32 = 0.16;
const ENDS: f32 = 0.85;

/// The window as a glass over `glass`, with rum from `top` down: its surface seen a little from above, the rum under it, darker the deeper,
/// and the thick glass it stands in. `slosh` (0 at rest) makes its waves higher, and `run` moves them. `poured`: the seconds since rum
/// was poured in from above, until [`POUR`].
pub fn glass_of_rum(p: &Painter, glass: Rect, top: f32, slosh: f32, run: f32, poured: Option<f32>) {
    RUM.with(|r| r.set(top));
    let r = Rect::from_min_max(pos2(glass.left(), top), glass.max);
    const STEP: f32 = 3.0;
    let steps = (r.width() / STEP).ceil().max(1.0) as u32;
    let x = |k: u32| r.left() + r.width() * k as f32 / steps as f32;
    // (The stream comes down under the bottle, at the left; rings run out from where it lands.)
    let at = glass.left() + 24.0;
    let falls = poured.map_or(0.0, |t| (t / FALLS).clamp(0.0, 1.0).powi(2));
    let landed = poured.map_or(0.0, |t| (t - FALLS).max(0.0));
    let rings = |x: f32| {
        let d = (x - at).abs();
        let here = ((landed * 900.0 - d) / 80.0).clamp(0.0, 1.0) * ((POUR - FALLS - landed) / 0.7).clamp(0.0, 1.0);
        -9.0 * here * (-d / 330.0).exp() * (d / 24.0 - landed * 13.0).cos()
    };
    let front = |x: f32| r.top() + 5.0 + if landed > 0.0 { rings(x) } else { 0.0 } + (2.0 + 6.0 * slosh) * (x / 46.0 - run).sin() + (1.0 + 2.0 * slosh) * (x / 23.0 + 1.0 + run * 0.7).sin();
    // (The far side of the surface: higher, its waves the same but flatter, so that the two never meet.)
    let back = |x: f32| r.top() - 4.0 + (front(x + 30.0) - r.top() - 5.0) * 0.45;
    let mut m = Mesh::default();
    for k in 0..=steps {
        let x = x(k);
        let (b, f) = (back(x), front(x));
        let deep = r.bottom() - f;
        for (y, c, a) in [(b, [226, 142, 52], 0.80), (f, [255, 186, 92], 0.92), (f, [142, 70, 18], 1.0), (f + (deep * 0.45).min(150.0), [86, 40, 13], 1.0), (r.bottom(), [44, 20, 8], 1.0)] {
            m.colored_vertex(pos2(x, y), col(c, a));
        }
    }
    for k in 0..steps {
        for row in [0, 2, 3] {
            let a = k * 5 + row;
            m.add_triangle(a, a + 1, a + 5);
            m.add_triangle(a + 1, a + 6, a + 5);
        }
    }
    p.add(Shape::mesh(m));
    // The light on the near edge, and fainter on the far one.
    let line = |y: &dyn Fn(f32) -> f32| (0..=steps).map(|k| pos2(x(k), y(x(k)))).collect::<Vec<_>>();
    p.add(Shape::line(line(&back), Stroke::new(1.5, col([255, 206, 132], 1.0))));
    p.add(Shape::line(line(&front), Stroke::new(2.0, col([255, 236, 190], 0.95))));
    if let Some(t) = poured {
        // Bubbles, up from the bottom and gone at the surface.
        for k in 0..26 {
            let k = k as f32;
            let up = (landed - 0.25 * (k * 0.377).fract()) / (0.65 + 0.45 * (k * 0.271).fract());
            if (0.0..1.0).contains(&up) {
                let x = r.left() + r.width() * (k * 0.618).fract() + 5.0 * (up * 9.0 + k).sin();
                let y = r.bottom() - 8.0 - (r.bottom() - 8.0 - front(x)) * up;
                let a = (up * std::f32::consts::PI).sin();
                p.circle(pos2(x, y), 1.5 + 2.5 * (k * 0.713).fract(), white(0.10 * a), Stroke::new(1.0, col([255, 220, 160], 0.75 * a)));
            }
        }
        // The stream: down to the surface, and at its end its tail after it.
        let tail = ((t - ENDS) / FALLS).clamp(0.0, 1.0).powi(2);
        let (y0, y1) = (glass.top() + (front(at) - glass.top()) * tail, glass.top() + (front(at) + 3.0 - glass.top()) * falls);
        if y1 > y0 + 1.0 {
            let side = |s: f32| (0..=60).map(move |k| k as f32 / 60.0).map(move |f| { let y = y0 + (y1 - y0) * f; pos2(at + s * (4.5 - 1.5 * f + 0.7 * (y / 26.0 - t * 22.0).sin()), y) }).collect::<Vec<_>>();
            let (a, b) = (side(-1.0), side(1.0));
            let mut m = Mesh::default();
            for (q, w) in a.iter().zip(&b) {
                m.colored_vertex(*q, col([206, 112, 32], 0.96));
                m.colored_vertex(q.lerp(*w, 0.4), col([255, 206, 122], 1.0));
                m.colored_vertex(*w, col([186, 92, 24], 0.96));
            }
            for k in 0..60u32 {
                for side in 0..2 {
                    let i = k * 3 + side;
                    m.add_triangle(i, i + 1, i + 3);
                    m.add_triangle(i + 1, i + 4, i + 3);
                }
            }
            p.add(Shape::mesh(m));
        }
        // Drops thrown up where it lands.
        for k in 0..7 {
            let k = k as f32;
            let s = landed - 0.07 * k;
            if s > 0.0 && s < 0.42 {
                let y = front(at) - 95.0 * s + 300.0 * s * s;
                p.circle_filled(pos2(at + (k * 0.618).fract() * 90.0 * s - 8.0 * s, y.min(front(at))), 1.6 + (k * 0.37).fract(), col([255, 206, 122], 1.0 - s / 0.42));
            }
        }
    }
    // The glass: its thick foot, and the light down both walls.
    let foot = Rect::from_min_max(pos2(r.left(), r.bottom() - 6.0), r.max);
    p.rect_filled(foot, CornerRadius::ZERO, white(0.10));
    p.line_segment([foot.left_top(), foot.right_top()], Stroke::new(1.0, white(0.28)));
    for (x, a) in [(r.left() + 5.0, 0.30), (r.left() + 9.0, 0.10), (r.right() - 5.0, 0.22)] {
        p.line_segment([pos2(x, glass.top() + 10.0), pos2(x, r.bottom() - 11.0)], Stroke::new(2.0, white(a)));
    }
}

thread_local! {
    /// Where the rum begins in the window, from its top.
    static RUM: std::cell::Cell<f32> = const { std::cell::Cell::new(f32::INFINITY) };
}

/// How dark a pane over `r` is made so that its words stand out: more in the rum, and most where the rum's bright surface is behind it.
fn in_rum(r: Rect) -> f32 {
    let top = RUM.with(std::cell::Cell::get);
    let (above, below) = (top - 12.0 - r.bottom(), r.top() - top - 14.0);
    let near = 1.0 - above.max(below).max(0.0) / 20.0;
    (0.94 * near).max(if below > 0.0 { 0.66 } else { 0.0 })
}

/// A word's colour at the height `y`: the sea's greens and the rum's own gold do not show on rum, there they are cream.
pub fn readable(y: f32, c: Color32) -> Color32 {
    let t = RUM.with(|r| ((y - r.get()) / 12.0).clamp(0.0, 1.0));
    if t == 0.0 || c.a() == 0 {
        return c;
    }
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let of = [(MUTED, [244, 228, 202]), (FAINT, [230, 208, 174]), (ACCENT, [255, 212, 134]), (ACCENT_INK, [255, 228, 172]), (WARNING, [255, 190, 160])];
    let near = |k: Rgb| [(k[0], r), (k[1], g), (k[2], b)].into_iter().all(|(x, y)| x.abs_diff(y) <= 3);
    of.into_iter().find(|(from, _)| near(*from)).map_or(c, |(from, to)| col(mix(from, to, t), f32::from(a) / 255.0))
}

/// Red, green, blue, alpha; the share of its width the two ends take.
static BANNER: &[u8] = include_bytes!("../assets/banner.rgba");
const BANNER_SIZE: [usize; 2] = [626, 167];
const BANNER_ENDS: [f32; 2] = [272.0 / 626.0, 136.0 / 626.0];
/// The name: how much of each texel its letters cover.
static WORD: &[u8] = include_bytes!("../assets/word.a8");
const WORD_SIZE: [usize; 2] = [801, 240];
/// The bottle, texel for texel (red, green, blue, alpha).
static MARK: &[u8] = include_bytes!("../assets/mark-128.rgba");
const MARK_SIZE: usize = 128;

/// The window's icon: the app's mark.
pub fn window_icon() -> egui::IconData {
    egui::IconData { rgba: MARK.to_vec(), width: MARK_SIZE as u32, height: MARK_SIZE as u32 }
}

/// The keyboard's place (Kelvaroq's focus ring): a gold line 2 points wide, 2 to 4 points outside `r`, at `a` of
/// its strength.
pub fn focus_ring(p: &Painter, r: Rect, a: f32) {
    if a > 0.0 {
        p.rect_stroke(r.expand(4.0), LEAF, Stroke::new(2.0, col(ACCENT, a)), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_are_darkest_on_the_rums_surface() {
        RUM.with(|r| r.set(500.0));
        let pane = |y: f32| in_rum(Rect::from_min_size(pos2(0.0, y), vec2(100.0, 50.0)));
        assert_eq!((pane(100.0), pane(470.0), pane(700.0)), (0.0, 0.94, 0.66));
        assert_eq!((readable(100.0, col(FAINT, 1.0)), readable(600.0, col(FAINT, 1.0))), (col(FAINT, 1.0), col([230, 208, 174], 1.0)));
        RUM.with(|r| r.set(f32::INFINITY));
        assert_eq!(pane(470.0), 0.0);
    }

    #[test]
    fn the_pointers_light_fades_to_nothing() {
        assert_eq!((lit_at(0.0), lit_at(LIGHT), lit_at(LIGHT * 2.0)), (1.0, 0.0, 0.0));
        assert!(lit_at(40.0) > lit_at(80.0));
    }
}
