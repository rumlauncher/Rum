//! A page as texels. Windows draws the words (GDI, in the letters of its own windows); the rest is done here.
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;

use super::page::{ACCENT, Colour, EDGE, GOOD, How, LINE, Mark, Page, Side, VALUE};

/// How round its corners are, in the height of its text.
const ROUND: f32 = 0.75;

/// The bottle and the name (red, green, blue, alpha), made of the launcher's.
static LOGO_TEXELS: &[u8] = include_bytes!("../../assets/logo.rgba");
const LOGO_SIZE: [usize; 2] = [336, 96];
/// The cup of a notice, the same way (`tools/trophy.py` draws it).
static TROPHY_TEXELS: &[u8] = include_bytes!("../../assets/trophy.rgba");
const TROPHY_SIZE: [usize; 2] = [96, 96];

/// Texels with room for words of Windows'.
pub(super) struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    texels: *mut u32,
    size: [usize; 2],
    /// The letters used so far: their height, whether they are bold.
    fonts: Vec<(i32, bool, HFONT)>,
    /// Whose letters they are.
    letters: &'static str,
}

impl Canvas {
    pub(super) fn new(size: [usize; 2]) -> Result<Canvas, String> {
        // SAFETY: plain creations; whatever one of them made goes with the canvas.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut canvas = Canvas { dc, bitmap: null_mut(), before: null_mut(), texels: null_mut(), size, fonts: Vec::new(), letters: super::words::letters() };
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size[0] as i32,
                // (Upside down for Windows: the first row is the top one.)
                biHeight: -(size[1] as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut at = null_mut();
            canvas.bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut at, null_mut(), 0);
            if dc.is_null() || canvas.bitmap.is_null() || at.is_null() {
                return Err(format!("Windows has no room for a panel of {}x{}", size[0], size[1]));
            }
            canvas.texels = at.cast();
            canvas.before = SelectObject(dc, canvas.bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            Ok(canvas)
        }
    }

    /// What Windows calls it.
    pub(super) fn dc(&self) -> HDC {
        self.dc
    }

    /// Its texels, once Windows has drawn what it was asked for.
    pub(super) fn texels(&mut self) -> &mut [u32] {
        // SAFETY: the bitmap's own memory, four bytes a texel; nobody else has it.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.texels, self.size[0] * self.size[1])
        }
    }

    /// Fills what of a box lies on the canvas; from one corner to the other.
    fn fill(&mut self, from: [f32; 2], to: [f32; 2], colour: Colour) {
        let size = self.size;
        let span = |i: usize| {
            let n = size[i];
            let [a, b] = [from[i], to[i]].map(|v| v.round().clamp(0.0, n as f32) as usize);
            // (However thin it is, it is seen.)
            (a.min(n.saturating_sub(1)), if b > a { b } else { (a + 1).min(n) })
        };
        let ((left, right), (top, bottom)) = (span(0), span(1));
        for row in self.texels().chunks_exact_mut(size[0]).take(bottom).skip(top) {
            row[left..right].fill(texel(colour));
        }
    }

    /// The same with round corners, and from one colour to another.
    fn fill_round(&mut self, from: [f32; 2], to: [f32; 2], colour: [Colour; 2], round: f32) {
        let ([width, height], size) = (self.size, [to[0] - from[0], to[1] - from[1]]);
        let round = round.min(size[0].min(size[1]) / 2.0);
        let texels = self.texels();
        for y in from[1].max(0.0) as usize..(to[1].ceil().max(0.0) as usize).min(height) {
            for x in from[0].max(0.0) as usize..(to[0].ceil().max(0.0) as usize).min(width) {
                let at = [x as f32 + 0.5 - from[0], y as f32 + 0.5 - from[1]];
                let t = &mut texels[y * width + x];
                *t = mixed(*t, between(colour, at[0] / size[0]), (inside(at, size, round) + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    /// Numbers as a line from one corner to the other, and what is below it.
    fn graph(&mut self, from: [f32; 2], to: [f32; 2], numbers: &[f32], top: f32, filled: bool) {
        let Some(last) = numbers.len().checked_sub(1).filter(|&last| last > 0) else { return };
        let ([width, height], [wide, high]) = (self.size, [to[0] - from[0], to[1] - from[1]]);
        let thick = (high / 60.0).clamp(0.8, 3.0);
        let row = |x: f32| {
            let at = ((x - from[0]) / wide).clamp(0.0, 1.0) * last as f32;
            let i = (at as usize).min(last - 1);
            let n = numbers[i] + (numbers[i + 1] - numbers[i]) * (at - i as f32);
            to[1] - (n / top).clamp(0.0, 1.0) * high
        };
        let texels = self.texels();
        for x in from[0].max(0.0) as usize..(to[0].max(0.0) as usize).min(width) {
            let (a, b) = (row(x as f32), row(x as f32 + 1.0));
            let (upper, lower) = (a.min(b) - thick, a.max(b) + thick);
            for y in from[1].max(0.0) as usize..(to[1].max(0.0) as usize).min(height) {
                let t = &mut texels[y * width + x];
                let (above, below) = (y as f32, y as f32 + 1.0);
                if filled && below > lower {
                    *t = mixed(*t, ACCENT, 0.42 - 0.27 * (above - from[1]) / high);
                }
                *t = mixed(*t, if filled { VALUE } else { ACCENT }, (below.min(lower) - above.max(upper)).clamp(0.0, 1.0));
            }
        }
    }

    /// Three quarters of a ring, from the lower left over the top to the lower right, and as much of it in colour as there is.
    fn ring(&mut self, from: [f32; 2], high: f32, part: f32, colour: [Colour; 2]) {
        const WHOLE: f32 = 1.5 * std::f32::consts::PI;
        let [width, height] = self.size;
        let (thick, middle) = (high * 0.055, high / 2.0);
        let round = middle - thick;
        let (left, top) = (from[0].max(0.0) as usize, from[1].max(0.0) as usize);
        // How far a place is from an arc of this length, whose ends are round.
        let far = |x: f32, y: f32, long: f32| {
            let angle = ((-x).atan2(y) - WHOLE / 6.0).rem_euclid(std::f32::consts::TAU);
            let end = |angle: f32| (x + round * (angle + WHOLE / 6.0).sin()).hypot(y - round * (angle + WHOLE / 6.0).cos());
            if angle <= long { (x.hypot(y) - round).abs() } else { end(0.0).min(end(long)) }
        };
        let texels = self.texels();
        for y in top..((from[1] + high).ceil().max(0.0) as usize).min(height) {
            for x in left..((from[0] + high).ceil().max(0.0) as usize).min(width) {
                let (dx, dy) = (x as f32 + 0.5 - from[0] - middle, y as f32 + 0.5 - from[1] - middle);
                let covers = |long| (thick + 0.5 - far(dx, dy, long)).clamp(0.0, 1.0);
                let t = &mut texels[y * width + x];
                *t = mixed(*t, LINE, covers(WHOLE));
                if part > 0.0 {
                    *t = mixed(*t, between(colour, (dx + middle) / high), covers(WHOLE * part.min(1.0)));
                }
            }
        }
    }

    /// A drawing with its upper left corner here, as high as this.
    fn drawing(&mut self, (of, drawn): (&[u8], [usize; 2]), from: [f32; 2], high: f32) {
        let [width, height] = self.size;
        let step = drawn[1] as f32 / high;
        let texels = self.texels();
        for y in 0..high as usize {
            for x in 0..(drawn[0] as f32 / step) as usize {
                let at = [from[0] as usize + x, from[1] as usize + y];
                if at[0] >= width || at[1] >= height {
                    continue;
                }
                // (All of the texels one of ours stands for, by how much each of them covers.)
                let span = |n: usize, most: usize| {
                    let first = ((n as f32 * step) as usize).min(most - 1);
                    first..(((n + 1) as f32 * step).ceil() as usize).clamp(first + 1, most)
                };
                let (mut sum, mut covers, mut n) = ([0.0; 3], 0.0, 0.0);
                for sy in span(y, drawn[1]) {
                    for sx in span(x, drawn[0]) {
                        let from = &of[4 * (sy * drawn[0] + sx)..][..4];
                        let alpha = f32::from(from[3]) / 255.0;
                        (0..3).for_each(|i| sum[i] += f32::from(from[i]) * alpha);
                        (covers, n) = (covers + alpha, n + 1.0);
                    }
                }
                if covers > 0.0 {
                    let t = &mut texels[at[1] * width + at[0]];
                    *t = mixed(*t, sum.map(|c| (c / covers).round() as u8), covers / n);
                }
            }
        }
    }

    fn font(&mut self, height: i32, bold: bool) -> HFONT {
        if let Some(&(.., font)) = self.fonts.iter().find(|f| (f.0, f.1) == (height, bold)) {
            return font;
        }
        let name: Vec<u16> = self.letters.encode_utf16().chain([0]).collect();
        let weight = if bold { FW_SEMIBOLD } else { FW_NORMAL } as i32;
        // SAFETY: a plain creation; the name ends with a nought.
        let font = unsafe {
            let (set, precision, clip) = (DEFAULT_CHARSET as u32, OUT_TT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32);
            CreateFontW(-height, 0, 0, 0, weight, 0, 0, 0, set, precision, clip, ANTIALIASED_QUALITY as u32, u32::from(DEFAULT_PITCH), name.as_ptr())
        };
        self.fonts.push((height, bold, font));
        font
    }

    fn words(&mut self, from: [f32; 2], to: [f32; 2], text: &str, height: f32, how: &How) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // (Windows reads the first letter even if it is told that there is none, and an empty Vec points nowhere.)
        if wide.is_empty() {
            return;
        }
        let font = self.font((height.round() as i32).max(1), how.bold);
        let mut room = RECT { left: from[0].round() as i32, top: from[1].round() as i32, right: to[0].round() as i32, bottom: to[1].round() as i32 };
        let side = match how.side {
            Side::Left => DT_LEFT,
            Side::Middle => DT_CENTER,
            Side::Right => DT_RIGHT,
        };
        // (A line that ends right at the side may lack its last letter if it is cut there: what is too long gets its dots all the same.)
        let lines = if how.wrap { DT_WORDBREAK | DT_EDITCONTROL } else { DT_SINGLELINE | DT_VCENTER | DT_NOCLIP };
        let [r, g, b] = how.colour.map(u32::from);
        // SAFETY: the canvas's own; the text is as long as is said.
        unsafe {
            let before = SelectObject(self.dc, font);
            SetTextColor(self.dc, r | g << 8 | b << 16);
            DrawTextW(self.dc, wide.as_ptr(), wide.len() as i32, &mut room, side | lines | DT_NOPREFIX | DT_END_ELLIPSIS);
            SelectObject(self.dc, before);
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: what it made, once; nothing of it is chosen any more when it goes.
        unsafe {
            if !self.before.is_null() {
                SelectObject(self.dc, self.before);
            }
            self.fonts.iter().for_each(|&(.., font)| _ = DeleteObject(font));
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
    }
}

fn texel([r, g, b]: Colour) -> u32 {
    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
}

/// The colour as far between two as this.
fn between([a, b]: [Colour; 2], part: f32) -> Colour {
    [0, 1, 2].map(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * part.clamp(0.0, 1.0)).round() as u8)
}

/// A texel with a colour laid over it that covers it so much.
fn mixed(t: u32, colour: Colour, covers: f32) -> u32 {
    if covers <= 0.0 { t } else { texel(between([[t >> 16, t >> 8, t].map(|c| c as u8), colour], covers)) }
}

/// The page with text `em` texels high: its size, and its texels as [`super::Pane`] has them.
pub(super) fn paint(page: &Page, em: f32) -> Result<([u32; 2], Vec<u32>), String> {
    let size = page.size.map(|n| (n * em).ceil().clamp(1.0, 8192.0) as usize);
    let mut canvas = Canvas::new(size)?;
    let ground = ground(page.ground, size);
    canvas.texels().copy_from_slice(&ground);
    let px = |at: [f32; 2]| at.map(|n| n * em);
    let far = |at: [f32; 2], size: [f32; 2]| [(at[0] + size[0]) * em, (at[1] + size[1]) * em];
    for mark in &page.marks {
        match *mark {
            Mark::Box { at, size, colour: [colour, _], round: 0.0 } => canvas.fill(px(at), far(at, size), colour),
            Mark::Box { at, size, colour, round } => canvas.fill_round(px(at), far(at, size), colour, round * em),
            Mark::Graph { at, size, ref numbers, top, ref lines, filled } => {
                let ([left, up], [right, down]) = (px(at), far(at, size));
                for &n in lines {
                    let y = down - (n / top).clamp(0.0, 1.0) * (down - up);
                    canvas.fill_round([left, y.round()], [right, y.round() + 1.0], [between([super::page::HEAD, GOOD], 0.4); 2], 0.0);
                }
                canvas.graph([left, up], [right, down], numbers, top, filled);
            }
            Mark::Ring { at, high, part, colour } => canvas.ring(px(at), high * em, part, colour),
            Mark::Logo { at, high } => canvas.drawing((LOGO_TEXELS, LOGO_SIZE), px(at), (high * em).round()),
            Mark::Trophy { at, high } => canvas.drawing((TROPHY_TEXELS, TROPHY_SIZE), px(at), (high * em).round()),
            Mark::Words { .. } => {}
        }
    }
    for mark in &page.marks {
        if let Mark::Words { at, size, text, how } = mark {
            canvas.words(px(*at), far(*at, *size), text, em * how.em, how);
        }
    }
    let [width, height] = size;
    let round = (ROUND * em).min(width.min(height) as f32 / 2.0);
    let mut texels = canvas.texels().to_vec();
    for (i, (t, &ground)) in texels.iter_mut().zip(&ground).enumerate() {
        *t = laid(*t, inside([i % width, i / width].map(|n| n as f32 + 0.5), size.map(|n| n as f32), round), covering(*t, ground, page.covers));
    }
    Ok((size.map(|n| n as u32), texels))
}

/// The ground, texel for texel: the colours between those of its corners.
fn ground(corners: [Colour; 4], [width, height]: [usize; 2]) -> Vec<u32> {
    if corners == [corners[0]; 4] {
        return vec![texel(corners[0]); width * height];
    }
    let [upper_left, upper_right, lower_left, lower_right] = corners.map(|colour| colour.map(f32::from));
    let part = |i: usize, of: usize| i as f32 / (of.max(2) - 1) as f32;
    let between = |a: [f32; 3], b: [f32; 3], part: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * part);
    let row = |y: usize| {
        let [left, right] = [(upper_left, lower_left), (upper_right, lower_right)].map(|(a, b)| between(a, b, part(y, height)));
        (0..width).map(move |x| texel(between(left, right, part(x, width)).map(|c| c.round() as u8)))
    };
    (0..height).flat_map(row).collect()
}

/// How much a texel covers: the ground as much as the panel says, and whatever is on it more, the less it looks like the ground.
fn covering(t: u32, ground: u32, covers: f32) -> f32 {
    /// What is so far from it is none of it.
    const APART: f32 = 96.0;
    let far = [0, 8, 16].map(|shift| (t >> shift & 255).abs_diff(ground >> shift & 255)).into_iter().max().unwrap_or(0);
    covers + (1.0 - covers) * (far as f32 / APART).min(1.0)
}

/// How far inside the edge of a box of this size a place lies (below nought: outside), where its corners are as round as this.
fn inside(at: [f32; 2], size: [f32; 2], round: f32) -> f32 {
    let [x, y] = [0, 1].map(|i| at[i].min(size[i] - at[i]));
    if x < round && y < round { round - (round - x).hypot(round - y) } else { x.min(y) }
}

/// A texel of the panel as it lies over the picture: a thin line along the edge, nothing outside.
fn laid(t: u32, inside: f32, covers: f32) -> u32 {
    let there = (inside + 0.5).clamp(0.0, 1.0);
    let line = (1.5 - inside).clamp(0.0, 1.0);
    let covers = covers * there;
    let part = |shift: u32, edge: u8| {
        let c = (t >> shift & 255) as f32;
        ((c + (f32::from(edge) - c) * line) * covers).round() as u32
    };
    let [r, g, b] = EDGE;
    ((covers * 255.0).round() as u32) << 24 | part(16, r) << 16 | part(8, g) << 8 | part(0, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::page::{self, GROUND, GROUNDS, HEAD, TEXT};

    #[test]
    fn what_is_on_a_ground_that_lets_the_game_through_does_not() {
        let mut page = Page::wide(20.0);
        page.more(6.0);
        page.fill([4.0, 2.0], [4.0, 2.0], ACCENT);
        for (covers, ground) in [(0.0, GROUNDS[0]), (0.47, GROUNDS[2])] {
            let ([width, height], texels) = paint(&Page { covers, ground, ..page.clone() }, 10.0).unwrap();
            let at = |x: u32, y: u32| texels[(y * width + x) as usize];
            assert_eq!((at(60, 30), at(150, 30) >> 24), (laid(texel(ACCENT), 50.0, 1.0), (covers * 255.0).round() as u32));
            // (Its corners are of the four colours; there the panel is round, so a little inside.)
            let lighter = |a: u32, b: u32| [0, 8, 16].iter().all(|shift| (a >> shift & 255) > (b >> shift & 255));
            assert_eq!(lighter(at(width - 8, 8), at(8, height - 8)), covers > 0.0);
        }
        let of = ground(GROUNDS[2], [40, 20]);
        assert_eq!([0, 39, 19 * 40, 20 * 40 - 1].map(|i| of[i]), GROUNDS[2].map(texel));
        assert_eq!((of.len(), ground(GROUNDS[0], [3, 1])), (800, vec![texel(GROUND); 3]));
    }

    #[test]
    fn a_page_becomes_texels_that_lie_over_a_picture() {
        let mut page = Page::wide(20.0);
        page.more(10.0);
        page.fill([1.0, 1.0], [4.0, 2.0], ACCENT);
        page.words([6.0, 1.0], [12.0, 2.0], "Settings", How::of(TEXT).em(1.5).bold());
        page.words([6.0, 5.0], [12.0, 1.0], "in the middle", How::of(TEXT).at(Side::Middle));
        page.marks.push(Mark::Graph { at: [1.0, 5.0], size: [4.0, 4.0], numbers: vec![0.0, 40.0], top: 40.0, lines: vec![], filled: true });
        let ([w, h], texels) = paint(&page, 10.0).unwrap();
        assert_eq!(([w, h], texels.len()), ([200, 100], 20_000));
        let at = |x: usize, y: usize| texels[y * 200 + x];
        let over = |c: Colour| laid(texel(c), 50.0, covering(texel(c), texel(GROUND), page.covers));
        let whole = (page.covers * 255.0).round() as u32;
        assert_eq!(laid(texel([255; 3]), 50.0, page.covers), whole * 0x0101_0101, "the colours are multiplied by how much it covers");
        assert_eq!((at(100, 2), at(30, 20), at(9, 20), at(50, 20)), (over(GROUND), over(ACCENT), over(GROUND), over(GROUND)));
        // The line goes from the lower left corner to the upper right one, and what is below it is coloured.
        let column = |x: usize| (50..90).filter(|&y| at(x, y) != over(GROUND)).count();
        for (x, high) in [(15, 5), (30, 20), (45, 35)] {
            assert!(column(x).abs_diff(high) <= 2, "{x}: {}", column(x));
        }
        assert_eq!(at(30, 69), over(VALUE));
        // The corner is round, with nothing outside and a line along the edge.
        assert_eq!((at(0, 0), at(199, 99)), (0, 0));
        assert_eq!(at(100, 0) >> 24, whole);
        assert_ne!(at(100, 0), at(100, 2));
        // Words are drawn where they are to be, and nowhere else.
        let drawn = |xs: std::ops::Range<usize>, ys: std::ops::Range<usize>| ys.flat_map(|y| xs.clone().map(move |x| (x, y))).filter(|&(x, y)| at(x, y) != over(GROUND)).count();
        assert!(drawn(60..180, 10..30) > 100);
        assert_eq!(drawn(60..180, 32..48), 0);
        let (left, right) = (drawn(60..80, 50..60), drawn(160..180, 50..60));
        assert!(drawn(80..160, 50..60) > 50 && left == 0 && right == 0, "{left} {right}");
    }

    #[test]
    fn a_round_box_has_no_corners_and_goes_from_one_colour_to_another() {
        let mut page = Page::wide(20.0);
        page.more(10.0);
        page.round([2.0, 2.0], [16.0, 6.0], [HEAD, TEXT], 2.0);
        page.marks.push(Mark::Logo { at: [2.0, 2.0], high: 3.0 });
        let ([w, _], texels) = paint(&page, 10.0).unwrap();
        let at = |x: usize, y: usize| texels[y * w as usize + x];
        assert_eq!((at(20, 79), at(179, 20)), (laid(texel(GROUND), 50.0, page.covers), laid(texel(GROUND), 50.0, page.covers)));
        assert!(at(22, 70) & 255 < at(100, 70) & 255 && at(100, 70) & 255 < at(177, 60) & 255);
        // The logo is there: more colours than the box has.
        let colours: std::collections::HashSet<_> = (22..50).flat_map(|y| (22..120).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
        assert!(colours.len() > 300, "{}", colours.len());
        assert_eq!([LOGO_TEXELS.len(), TROPHY_TEXELS.len()], [LOGO_SIZE, TROPHY_SIZE].map(|[w, h]| w * h * 4));
    }

    #[test]
    fn a_ring_is_open_below_and_coloured_as_far_as_there_is() {
        let painted = |part| {
            let mut page = Page::wide(12.0);
            page.more(12.0);
            page.marks.push(Mark::Ring { at: [1.0, 1.0], high: 10.0, part, colour: [ACCENT; 2] });
            paint(&page, 10.0).unwrap().1
        };
        let over = |c: Colour| laid(texel(c), 50.0, covering(texel(c), texel(GROUND), page::COVERS));
        // At the left, above, at the right, below and in the middle.
        let at = |texels: &[u32]| [(15, 60), (60, 15), (104, 60), (60, 104), (60, 60)].map(|(x, y)| texels[y * 120 + x]);
        let [none, line, colour] = [GROUND, LINE, ACCENT].map(over);
        assert_eq!(at(&painted(0.0)), [line, line, line, none, none]);
        assert_eq!(at(&painted(0.4)), [colour, line, line, none, none]);
        assert_eq!(at(&painted(0.6)), [colour, colour, line, none, none]);
        assert_eq!(at(&painted(7.0)), [colour, colour, colour, none, none]);
    }

    /// The menu has such texts. Windows read at address 2 for them, and the game was over.
    #[test]
    fn a_text_of_no_letters_draws_nothing() {
        let with = |how: Option<How>| {
            let mut page = Page::wide(12.0);
            page.more(4.0);
            how.into_iter().for_each(|how| page.words([1.0, 1.0], [10.0, 2.0], "", how));
            paint(&page, 10.0).unwrap().1
        };
        for how in [How::of(TEXT), How::of(TEXT).wrap()] {
            assert_eq!(with(Some(how)), with(None));
        }
    }

    #[test]
    fn a_long_text_goes_on_in_the_next_line_or_is_cut_off() {
        let text = "a text that is far longer than the room there is for it on this panel";
        let rows = |how: How| {
            let mut page = Page::wide(12.0);
            page.more(8.0);
            page.words([1.0, 1.0], [10.0, 6.0], text, how);
            let ([w, _], texels) = paint(&page, 20.0).unwrap();
            let ground = laid(texel(GROUND), 50.0, page.covers);
            let ink: Vec<_> = texels.chunks(w as usize).map(|row| row[10..row.len() - 10].iter().any(|&t| t != ground)).collect();
            // (The edge above and below is a row of its own.)
            let from = 4;
            ink[from..ink.len() - 4].windows(2).filter(|w| !w[0] && w[1]).count()
        };
        assert_eq!(rows(How::of(TEXT)), 1);
        assert!(rows(How::of(TEXT).wrap()) >= 3);
    }
}
