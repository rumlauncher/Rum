//! How far cars keep their detail: the engine has a scale of its own for them, which its object detail distance does not touch, and this answers with that
//! scale times the player's share. Nearer than a car's distances it is drawn from more and finer parts, each a draw of its own; a wreck's loose parts
//! are such parts too, so this is where a street full of wrecks takes its time.
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Release};

use larp_game::hooks::Hooks;

/// The least and the most of the engine's own distance.
pub const LEAST: f32 = 0.1;
pub const MOST: f32 = 1.5;

static SHARE: AtomicU32 = AtomicU32::new(1f32.to_bits());

/// The distance as a share of the engine's own (none: its own).
pub fn set(asked: Option<f32>) {
    let share = asked.filter(|s| s.is_finite()).map_or(1.0, |s| s.clamp(LEAST, MOST));
    SHARE.store(share.to_bits(), Release);
}

super::crowds::times! {
    distance, DISTANCE, SHARE;
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize, hooks: &'static Hooks) -> Result<(), String> {
    const WHAT: &str = "how far cars keep their detail";
    let f = super::known(hooks.car_detail_distance.as_ref(), WHAT)?;
    // SAFETY: by contract.
    unsafe { super::before(base, f, distance as *const () as usize, &DISTANCE, WHAT) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_is_the_one_this_goes_by() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let at = |rva: u32| {
            let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&rva)).unwrap();
            &file[s.file_offset as usize + (rva - s.rva) as usize..]
        };
        // The function begins as it is known to, and names the cars' own scale.
        let (function, scale) = (0x4E6_FB30u32, 0x908_F6E8u32);
        assert!(at(function).starts_with(&[0x56, 0x48, 0x83, 0xEC, 0x30, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x20]));
        let code = &at(function)[..0x100];
        assert!((0..code.len() - 4).any(|n| (function + n as u32 + 4).wrapping_add_signed(i32::from_le_bytes(code[n..n + 4].try_into().unwrap())) == scale));
    }

    #[test]
    fn the_engines_distance_is_multiplied_by_the_share() {
        extern "C" fn engines() -> f32 {
            0.8
        }
        DISTANCE.store(engines as *const () as usize, Release);
        // SAFETY: it calls the function above and answers with a float.
        let now = || unsafe { std::mem::transmute::<extern "C" fn(), extern "C" fn() -> f32>(distance)() };
        let is = |want: f32| assert!((now() - want).abs() < 1e-6, "{} is not {want}", now());
        is(0.8);
        set(Some(0.5));
        is(0.4);
        set(Some(0.0));
        is(0.8 * LEAST);
        set(Some(9.0));
        is(0.8 * MOST);
        set(Some(f32::NAN));
        is(0.8);
        set(Some(0.25));
        set(None);
        is(0.8);
    }
}
