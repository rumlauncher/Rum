//! What a panel says and where: words, boxes and columns, measured in the height of its text. Nothing of texels or of Windows.

/// Red, green, blue.
pub(super) type Colour = [u8; 3];

pub(super) const GROUND: Colour = [0x06, 0x14, 0x17];
pub(super) const HEAD: Colour = [0x0a, 0x24, 0x27];
pub(super) const CHOSEN: Colour = [0x4a, 0x2c, 0x0c];
pub(super) const LINE: Colour = [0x1a, 0x40, 0x43];
pub(super) const EDGE: Colour = [0x8a, 0x58, 0x1c];
pub(super) const TEXT: Colour = [0xfa, 0xf2, 0xe2];
pub(super) const QUIET: Colour = [0xc2, 0xc8, 0xb8];
pub(super) const ACCENT: Colour = [0xf0, 0xa0, 0x30];
pub(super) const VALUE: Colour = [0xff, 0xcd, 0x76];
pub(super) const GOOD: Colour = [0x7e, 0xda, 0xb0];
pub(super) const WARN: Colour = [0xff, 0x92, 0x68];
pub(super) const BAD: Colour = [0xff, 0x60, 0x6c];
/// What something lies on that belongs together, and how the rum looks: from deep to bright.
pub(super) const CARD: Colour = [0x10, 0x2c, 0x2f];
pub(super) const RUM: [Colour; 2] = [[0xd6, 0x70, 0x22], VALUE];

/// Texels of the drawing this was made after, in the height of a panel's text.
pub(super) const fn px(n: f32) -> f32 {
    n / 16.9
}

/// How wide the logo is, for its height.
pub(super) const LOGO: f32 = 336.0 / 96.0;

/// Where words stand in the room they have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Side {
    Left,
    Middle,
    Right,
}

/// How words look.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct How {
    pub(super) colour: Colour,
    /// How much larger than the panel's text.
    pub(super) em: f32,
    pub(super) bold: bool,
    pub(super) side: Side,
    /// They go on in the next line. (Otherwise they are one line in the middle of their room, cut off where it ends.)
    pub(super) wrap: bool,
}

impl How {
    pub(super) const fn of(colour: Colour) -> How {
        How { colour, em: 1.0, bold: false, side: Side::Left, wrap: false }
    }

    pub(super) const fn em(self, em: f32) -> How {
        How { em, ..self }
    }

    pub(super) const fn bold(self) -> How {
        How { bold: true, ..self }
    }

    pub(super) const fn at(self, side: Side) -> How {
        How { side, ..self }
    }

    pub(super) const fn wrap(self) -> How {
        How { wrap: true, ..self }
    }
}

#[derive(Clone, Debug)]
pub(super) enum Mark {
    /// Its colour goes from the first at the left to the second at the right; its corners are as round as this.
    Box { at: [f32; 2], size: [f32; 2], colour: [Colour; 2], round: f32 },
    Words { at: [f32; 2], size: [f32; 2], text: String, how: How },
    /// Numbers from the left to the right as one line, as high as they are large: one of `top` is at the upper edge. Each of `lines` is a thin
    /// line across. `filled`: what lies below it is coloured too.
    Graph { at: [f32; 2], size: [f32; 2], numbers: Vec<f32>, top: f32, lines: Vec<f32>, filled: bool },
    /// How much there is of something, as a ring open at the bottom, as high and as wide as this.
    Ring { at: [f32; 2], high: f32, part: f32, colour: [Colour; 2] },
    /// The bottle and the name, as high as this.
    Logo { at: [f32; 2], high: f32 },
    /// A cup, as high and as wide as this.
    Trophy { at: [f32; 2], high: f32 },
}

/// How much a panel's ground covers of the picture under it. (As much as Vodka Continued's.)
pub(super) const COVERS: f32 = 0.8;

/// The colours a panel's ground can have, each in its corners: upper left, upper right, lower left, lower right. The first is a panel's own; the others are
/// Fidelity's, a little lighter in one corner.
pub(super) const GROUNDS: [[Colour; 4]; 11] = [
    [GROUND; 4],
    [[0, 0, 0], [22, 22, 26], [0, 0, 0], [8, 8, 10]],
    [[90, 46, 99], [146, 77, 138], [69, 36, 86], [91, 37, 101]],
    [[38, 40, 44], [62, 65, 70], [30, 32, 35], [44, 46, 50]],
    [[14, 24, 58], [32, 52, 104], [10, 18, 44], [18, 30, 70]],
    [[8, 50, 60], [18, 88, 100], [6, 38, 46], [10, 58, 68]],
    [[16, 52, 30], [34, 90, 52], [12, 40, 22], [20, 58, 34]],
    [[76, 14, 30], [124, 30, 52], [58, 10, 22], [86, 18, 34]],
    [[52, 26, 96], [90, 52, 150], [40, 18, 76], [60, 30, 106]],
    [[64, 40, 22], [104, 70, 42], [50, 30, 16], [72, 46, 26]],
    [[10, 12, 30], [26, 30, 64], [6, 8, 22], [14, 16, 38]],
];

/// A panel. (Boxes and columns lie in the order they were put there; words lie over all of them.)
#[derive(Clone, Debug, Default)]
pub(super) struct Page {
    pub(super) size: [f32; 2],
    /// How much its ground covers. (Words and what is not of the ground's colour cover as ever.)
    pub(super) covers: f32,
    pub(super) ground: [Colour; 4],
    pub(super) marks: Vec<Mark>,
}

impl Page {
    pub(super) fn wide(width: f32) -> Page {
        Page { size: [width, 0.0], covers: COVERS, ground: [GROUND; 4], marks: Vec::new() }
    }

    /// Room as high as this below what there is: where it begins.
    pub(super) fn more(&mut self, height: f32) -> f32 {
        let y = self.size[1];
        self.size[1] += height;
        y
    }

    pub(super) fn fill(&mut self, at: [f32; 2], size: [f32; 2], colour: Colour) {
        self.round(at, size, [colour; 2], 0.0);
    }

    /// ... with round corners, and from one colour to another.
    pub(super) fn round(&mut self, at: [f32; 2], size: [f32; 2], colour: [Colour; 2], round: f32) {
        self.marks.push(Mark::Box { at, size, colour, round });
    }

    /// How much there is of something, as a part of a bar.
    pub(super) fn bar(&mut self, at: [f32; 2], size: [f32; 2], part: f32, colour: [Colour; 2]) {
        self.round(at, size, [LINE; 2], size[1] / 2.0);
        // (A bar shorter than it is high would be no bar.)
        let long = size[0] * part.clamp(0.0, 1.0);
        if long > 0.0 {
            self.round(at, [long.max(size[1]), size[1]], colour, size[1] / 2.0);
        }
    }

    pub(super) fn words(&mut self, at: [f32; 2], size: [f32; 2], text: impl Into<String>, how: How) {
        self.marks.push(Mark::Words { at, size, text: text.into(), how });
    }

    pub(super) fn trophy(&mut self, at: [f32; 2], high: f32) {
        self.marks.push(Mark::Trophy { at, high });
    }

    /// A thin line across, `margin` from both sides.
    pub(super) fn rule(&mut self, margin: f32) {
        let y = self.more(0.06);
        self.fill([margin, y], [self.size[0] - 2.0 * margin, 0.06], LINE);
    }

    /// All words on it, for tests.
    #[cfg(test)]
    pub(super) fn text(&self) -> Vec<&str> {
        let words = |m| if let &Mark::Words { ref text, .. } = m { Some(text.as_str()) } else { None };
        self.marks.iter().filter_map(words).collect()
    }
}
