//! The frame rate the game tells its scripts.
//!
//! One of the commands a script has answers how many frames a second the game runs for. On a console that is 30, 40 or 60. Without a limit the engine
//! asks for 1,000, and that is what the scripts heard: one that turns seconds into frames by this number waits many times too long. Without a limit they
//! hear 60 now, the fastest of the game's own modes. A limit that is set is told as it is, and the rate itself stays as it was asked for.
//!
//! From Coroq (`title_opt/clock.rs`, dd078818) by way of Suspect (DKSus17, `script_rate.rs`); GPL-3.0-or-later. `LARP_SCRIPT_RATE=0`: the game's own answer.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

/// The command: it calls [`RATE`] and writes the answer, made 64 bits wide, where the script wants it.
const ASK: usize = 0x3E8_7E6E;
const ASK_HAS: [u8; 14] = [0xE8, 0x5D, 0x77, 0x02, 0x00, 0x48, 0x8B, 0x4E, 0x08, 0x48, 0x98, 0x48, 0x89, 0x01];
/// The function that answers the rate the game runs for.
const RATE: usize = 0x3EA_F5D0;
const FASTEST_MODE: i32 = 60;
/// The highest limit there is to set.
const HIGHEST_LIMIT: i32 = 300;

static OWN: AtomicUsize = AtomicUsize::new(0);

const fn told(asked: i32) -> i32 {
    if asked > HIGHEST_LIMIT { FASTEST_MODE } else { asked }
}

extern "system" fn rate() -> i32 {
    static SAID: AtomicBool = AtomicBool::new(false);
    // SAFETY: the function the compared call went to: no arguments, a number back.
    let asked = unsafe { std::mem::transmute::<usize, extern "system" fn() -> i32>(OWN.load(Relaxed))() };
    if !SAID.swap(true, Relaxed) {
        tracing::info!("the engine: a script asked for the frame rate and was told {}; the game runs for {asked}", told(asked));
    }
    told(asked)
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("LARP_SCRIPT_RATE").is_ok_and(|v| v.trim() == "0") {
        tracing::info!("the engine: scripts are told the rate as it was asked for (LARP_SCRIPT_RATE=0)");
        return Ok(());
    }
    // SAFETY: by contract these bytes are mapped.
    if unsafe { ((base + ASK) as *const [u8; ASK_HAS.len()]).read_unaligned() } != ASK_HAS {
        return Err(format!("the engine: +{ASK:#x} is not where a script asks for the frame rate"));
    }
    OWN.store(base + RATE, Relaxed);
    let call = ASK_HAS[..5].try_into().expect("five bytes");
    // SAFETY: a direct call of the engine's function, compared above; ours takes and answers the same.
    unsafe { larp_loader::call_site(base + ASK, call, rate as *const () as usize) }.map_err(|e| format!("the engine: the scripts' frame rate at +{ASK:#x}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_call_is_that_of_the_function() {
        let distance = i32::from_le_bytes(ASK_HAS[1..5].try_into().unwrap());
        assert_eq!((ASK + 5).wrapping_add_signed(distance as isize), RATE);
    }

    /// What this, [`super::super::object_room`], [`super::super::steady_areas`] and [`super::super::spare_jobs`] change is in the program as they expect it.
    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_is_the_one_this_goes_by() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let has = |rva: usize, bytes: &[u8]| {
            let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(rva as u32))).unwrap();
            assert!(file[s.file_offset as usize + rva - s.rva as usize..].starts_with(bytes), "+{rva:#x}");
        };
        has(ASK, &ASK_HAS);
        has(0x05BB_10E0, &[0xE8, 0x5B, 0xDE, 0x51, 0xFF]);
        has(0x05DC_1020, &[0xE8, 0x1B, 0xDF, 0x30, 0xFF]);
        has(0x275_FFE0, &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38]);
        has(0x5_4982, &[0x4C, 0x89, 0x74, 0x24, 0x28]);
        has(0x5_4A45, &[0x48, 0x89, 0xD9, 0x48, 0x89, 0xF2, 0x41, 0x89, 0xE8]);
        has(0x256_FD63, &[0x48, 0x8B, 0x0D, 0x86, 0xAB, 0x0D, 0x05]);
        has(0x256_FDF5, &[0x48, 0x8B, 0x4C, 0x24, 0x28, 0x48, 0x85, 0xC9]);
        has(0x276_0050, &[0x56, 0x48, 0x81, 0xEC, 0xD0, 0x07, 0x00, 0x00]);
    }

    #[test]
    fn scripts_hear_the_limit_and_without_one_the_fastest_mode() {
        assert_eq!([0, 30, 40, 60, 61, 120, 300, 301, 1000].map(told), [0, 30, 40, 60, 61, 120, 300, 60, 60]);
    }
}
