//! Textures as fine as the screen shows them, also when DLSS draws a smaller picture.
//!
//! The engine asks for a texture's levels by its distance, against thresholds that grow with the pixels it *draws*. It has a term that takes the
//! upscaler back out, but every quality of its streaming sets a switch that holds this term at 1. So under DLSS each level is let go at a distance
//! shorter by the scale, while the samplers ask for a finer one that is not there: signs, pictures and lettering go soft a few steps away. Here the
//! squared distance is multiplied by the scale squared: the levels are those the same screen gets without an upscaler, never finer ones.
//!
//! (Cause and change: davemathews12, larp-more-better pull request 887, `cardmem.rs` `stream_distance`; GPL-3.0-or-later.)
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const AUTO: u32 = 0;
const ON: u32 = 1;
static CHOICE: AtomicU32 = AtomicU32::new(AUTO);
/// The part of the output's width that is drawn, an f32's bits.
static DRAWN: AtomicU32 = AtomicU32::new(1f32.to_bits());

/// The least memory of a card that gets it unasked: one of 12 GB says somewhat less.
const LARGE: u64 = 11 << 30;
/// The smallest part an upscaler takes.
const LEAST: f32 = 1.0 / 3.0;

/// The player's word for it: 0 by the card, 1 on, 2 off.
pub fn output_textures(choice: u32) {
    CHOICE.store(choice, Relaxed);
}

/// The engine draws so many pixels of so many in a row from here on.
pub(super) fn draws(width: i32, of: i32) {
    let part = if width > 0 && of > 0 { width as f32 / of as f32 } else { 1.0 };
    if DRAWN.swap(part.to_bits(), Relaxed) != part.to_bits() {
        tracing::info!("textures for the screen's size: {part:.3} of the width is drawn; squared distances count {:.3} times", factor());
    }
}

fn factor_for(choice: u32, card: impl FnOnce() -> u64, part: f32) -> f32 {
    if part > 0.0 && part < 1.0 && (choice == ON || choice == AUTO && card() >= LARGE) { part.max(LEAST).powi(2) } else { 1.0 }
}

/// What a squared distance is multiplied by before the engine's thresholds see it.
pub(super) fn factor() -> f32 {
    factor_for(CHOICE.load(Relaxed), crate::render::card_memory, f32::from_bits(DRAWN.load(Relaxed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFF: u32 = 2;

    #[test]
    fn only_a_smaller_picture_changes_anything() {
        let on = |choice, gib: u64, part| factor_for(choice, || gib << 30, part);
        for part in [1.0, 1.5, 0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!([on(AUTO, 24, part), on(ON, 24, part), on(OFF, 24, part)], [1.0; 3], "{part}");
        }
        assert_eq!([on(AUTO, 8, 0.5), on(AUTO, 0, 0.5), on(AUTO, 11, 0.5), on(ON, 8, 0.5), on(OFF, 24, 0.5)], [1.0, 1.0, 0.25, 0.25, 1.0]);
        assert_eq!(on(ON, 8, 0.01), LEAST * LEAST);
    }

    #[test]
    fn the_levels_are_those_of_the_same_screen_without_an_upscaler() {
        let level = |d2: f32, pixels: f32| [1.0, 4.0, 16.0].iter().position(|t| t * pixels > d2).unwrap_or(3);
        for part in [0.5f32, 0.58, 2.0 / 3.0, 0.77, 0.9] {
            let factor = factor_for(ON, || 0, part);
            let mut were_coarser = 0;
            for step in 0..200 {
                let d2 = (step as f32 * 0.025 + 0.013).powi(2);
                assert_eq!(level(d2 * factor, part * part), level(d2, 1.0), "{part} {d2}");
                were_coarser += u32::from(level(d2, part * part) > level(d2, 1.0));
            }
            assert!(were_coarser > 0, "{part}");
        }
    }

    /// Where the engine leaves its own term out: `cmp byte [switch], 0; je; vmovss xmm0, [1.0]; jmp`, and what sets the switch.
    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_leaves_its_own_term_out() {
        const TERM: usize = 0xB1_8F83;
        const SETS: usize = 0x21F_9697;
        const SWITCH: usize = 0x712_87F0;
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let at = |rva: usize| {
            let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(rva as u32))).unwrap();
            &file[s.file_offset as usize + rva - s.rva as usize..][..24]
        };
        // (An instruction names a place by how far it is behind its end.)
        let names = |rva: usize, field: usize, end: usize| rva + end + i32::from_le_bytes(at(rva)[field..field + 4].try_into().unwrap()) as usize;
        let term = at(TERM);
        assert_eq!((&term[..2], term[6], &term[7..9], &term[9..13]), (&[0x80, 0x3D][..], 0, &[0x74, 0x0A][..], &[0xC5, 0xFA, 0x10, 0x05][..]));
        assert_eq!(names(TERM, 2, 7), SWITCH);
        assert_eq!(at(names(TERM, 13, 17))[..4], 1f32.to_le_bytes());
        assert_eq!((&at(SETS)[..2], names(SETS, 2, 6)), (&[0x88, 0x05][..], SWITCH));
    }
}
