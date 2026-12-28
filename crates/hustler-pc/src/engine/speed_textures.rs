//! Textures stay sharp while the player drives fast.
//!
//! From 28 m/s (63 mph) in a road vehicle the engine asks for no finer textures of the ground and of small things than their coarsest, and of large ones
//! not the finest, until the car slows down. That spares the console's disk. Here a texture gets what its distance wants, or one level less.
//!
//! (After Kosko4578, Yotikz `hooks.rs` `band_at_speed` and `cardmem.rs` `speed_band`; GPL-3.0-or-later.)
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

/// The engine's rule: which band a texture is asked for (`cl`), by the one its distance chose, the one it has (`dl`) and its owner (`r8`).
/// `cmp cl, dl; ja +3; mov eax, ecx; ret`.
const RULE: usize = 0x4FC_AB50;
const RULE_HAS: [u8; 7] = [0x38, 0xD1, 0x77, 0x03, 0x89, 0xC8, 0xC3];
/// What it goes by: the speed and the least one (metres a second, f32), whether the player is in a road vehicle, and whether the camera looks elsewhere.
const SPEED: usize = 0x98D_7810;
const LEAST: usize = 0x98D_7830;
const DRIVES: usize = 0x98D_781D;
const ASIDE: usize = 0x98D_7820;
/// The owner's radius in it (f32); a small thing's is below seven metres.
const RADIUS: usize = 0xC8;
const SMALL: f32 = 7.0;
/// The finest band but one.
const LESS: u8 = 2;

const AUTO: u32 = 0;
const FULL: u32 = 1;
const ENGINES: u32 = 3;
static CHOICE: AtomicU32 = AtomicU32::new(AUTO);
static BASE: AtomicUsize = AtomicUsize::new(0);

/// The player's word for it: 0 by the card, 1 all of it, 2 one level less, 3 the engine's own rule.
pub fn speed_textures(choice: u32) {
    CHOICE.store(choice, Relaxed);
}

/// The band at `speed` of one that is to get finer. `card`: the card's bytes (0: nobody says).
fn band(new: u8, choice: u32, card: u64, [speed, least]: [f32; 2], engines: impl FnOnce() -> u8) -> u8 {
    let full = choice == FULL || choice == AUTO && card >= 10 << 30;
    match choice {
        ENGINES => engines(),
        // (Past twice that speed what has to be read is too much for the finest.)
        _ if full && speed < least * 2.0 => new,
        _ => new.min(LESS),
    }
}

extern "system" fn rule(new: u8, old: u8, owner: usize) -> u32 {
    if new <= old {
        return new.into();
    }
    let base = BASE.load(Relaxed);
    // SAFETY: the engine's variables, which its own function reads here too, and what owns the texture.
    let byte = |at: usize| unsafe { (at as *const u8).read_volatile() };
    // SAFETY: as above.
    let number = |at: usize| unsafe { (at as *const f32).read_volatile() };
    let (speed, least) = (number(base + SPEED), number(base + LEAST));
    if byte(base + DRIVES) != 1 || speed.is_nan() || speed < least {
        return new.into();
    }
    let engines = || match owner {
        0 => 0,
        o if number(o + RADIUS) < SMALL => 0,
        _ if byte(base + ASIDE) != 0 => 1,
        _ => new.min(LESS),
    };
    band(new, CHOICE.load(Relaxed), crate::render::card_memory(), [speed, least], engines).into()
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    BASE.store(base, Relaxed);
    // SAFETY: by contract; the function is longer than these bytes, nothing jumps back into them, and ours does all it did.
    unsafe { larp_loader::replace(base + RULE, &RULE_HAS, rule as *const () as usize) }.map_err(|e| format!("the engine: textures at speed at +{RULE:#x}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fast_car_does_not_make_everything_coarse() {
        let at = |choice, card: u64, speed| band(3, choice, card << 30, [speed, 28.0], || 0);
        assert_eq!([at(AUTO, 8, 30.0), at(AUTO, 16, 30.0), at(AUTO, 16, 60.0)], [2, 3, 2]);
        assert_eq!([at(FULL, 8, 30.0), at(FULL, 8, 56.0), at(2, 16, 30.0), at(ENGINES, 16, 30.0)], [3, 2, 2, 0]);
        assert_eq!(band(1, AUTO, 0, [30.0, 28.0], || 0), 1, "never finer than its distance wants");
    }

    /// The rule as a whole, over memory of the test's in the engine's places.
    #[test]
    fn the_rule_goes_by_the_engines_figures() {
        let mut there = vec![0u32; 16];
        let base = (there.as_mut_ptr() as usize).wrapping_sub(SPEED);
        let mut set = |at: usize, value: u32| there[(at - SPEED) / 4] = value;
        BASE.store(base, Relaxed);
        CHOICE.store(ENGINES, Relaxed);
        set(LEAST, 28f32.to_bits());
        set(SPEED, 40f32.to_bits());
        assert_eq!(rule(3, 1, 0), 3, "nobody drives");
        set(SPEED + 0xC, 1 << 8);
        assert_eq!([rule(3, 1, 0), rule(1, 3, 0)], [0, 1]);
        let owner = |radius: f32| {
            let mut o = vec![0f32; RADIUS / 4 + 1];
            o[RADIUS / 4] = radius;
            rule(3, 1, o.as_ptr() as usize)
        };
        assert_eq!([owner(6.9), owner(7.0)], [0, 2]);
        set(ASIDE, 1);
        assert_eq!(owner(9.0), 1);
        CHOICE.store(FULL, Relaxed);
        assert_eq!(rule(3, 1, 0), 3);
        set(SPEED, 20f32.to_bits());
        CHOICE.store(ENGINES, Relaxed);
        assert_eq!(rule(3, 1, 0), 3, "not fast");
        CHOICE.store(AUTO, Relaxed);
    }

    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_is_the_one_this_goes_by() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(RULE as u32))).unwrap();
        let code = &file[s.file_offset as usize + RULE - s.rva as usize..][..0x5B];
        assert!(code.starts_with(&RULE_HAS));
        // (An instruction names a place by how far it is behind its end.)
        let names = |at: usize, end: usize| RULE + end + i32::from_le_bytes(code[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!([names(0x9, 0xE), names(0x14, 0x18), names(0x1C, 0x20), names(0x41, 0x46)], [DRIVES, SPEED, LEAST, ASIDE]);
        assert_eq!(code[0x34..0x38], (RADIUS as u32).to_le_bytes());
    }
}
