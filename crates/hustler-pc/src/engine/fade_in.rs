//! Houses, walls and props that finish loading in sight come softly, not at once.
//!
//! The engine can do that by itself: a thing that was just loaded begins at no opacity if the bit of its level is set in a word, and gains 51 of 255 a
//! frame. But the word is made nought every frame. Here it keeps the bits of what is near and of the props, and the step is 17: 15 frames. The coarse
//! model behind it stays until then. The levels between (1 to 4) stay out of it: coarse roads and walls would lie over what takes their place.
//!
//! From LarpSandwich Native (MochaMishu) by way of Tequila v1.0.0 (recompdev, `fade_in.rs`, 6c821b9a); GPL-3.0-or-later. Only with `LARP_FADE_IN=1`.

const NEAR: u8 = 1 << 0;
const PROPS: u8 = 1 << 5;

/// `mov dword ptr [the word], 0`, once a frame.
const WORD: usize = 0x3E5_7175;
const WORD_HAS: [u8; 10] = [0xC7, 0x05, 0xB1, 0x01, 0xFA, 0x05, 0, 0, 0, 0];
const WORD_GETS: [u8; 10] = [0xC7, 0x05, 0xB1, 0x01, 0xFA, 0x05, NEAR | PROPS, 0, 0, 0];
/// `add ecx, 51`: the opacity's step.
const STEP: usize = 0x262_865B;
const STEP_HAS: [u8; 3] = [0x83, 0xC1, 51];
const STEP_GETS: [u8; 3] = [0x83, 0xC1, 17];

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("LARP_FADE_IN").is_ok_and(|v| v.trim() == "1") {
        // SAFETY: by contract.
        unsafe { put_in(base) }?;
        tracing::info!("the engine: houses, walls and props that load in sight come in 15 frames (LARP_FADE_IN)");
    }
    Ok(())
}

/// # Safety
/// See [`super::install`].
unsafe fn put_in(base: usize) -> Result<(), String> {
    // (Both or neither.)
    // SAFETY: by contract these bytes are mapped.
    if unsafe { std::slice::from_raw_parts((base + STEP) as *const u8, 3) } != STEP_HAS {
        return Err(format!("the engine: +{STEP:#x} is not the step of what comes into sight"));
    }
    // SAFETY: by contract; only the numbers in two whole instructions change.
    unsafe {
        super::change(base, WORD, &WORD_HAS, &WORD_GETS, "what comes softly into sight")?;
        super::change(base, STEP, &STEP_HAS, &STEP_GETS, "how softly it comes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_numbers_change_and_both_or_neither() {
        assert_eq!(WORD + 10 + u32::from_le_bytes(WORD_HAS[2..6].try_into().unwrap()) as usize, 0x9DF_7330);
        assert_eq!((&WORD_HAS[..6], &STEP_HAS[..2]), (&WORD_GETS[..6], &STEP_GETS[..2]));
        assert_eq!((u32::from(STEP_HAS[2]) * 5, u32::from(STEP_GETS[2]) * 15), (255, 255));
        let mut image = vec![0u8; WORD + 10];
        image[WORD..].copy_from_slice(&WORD_HAS);
        let base = image.as_mut_ptr() as usize;
        // SAFETY: memory of our own with both places in it.
        unsafe {
            assert!(put_in(base).is_err());
            assert_eq!(image[WORD..], WORD_HAS, "the other one is not changed alone");
            image[STEP..STEP + 3].copy_from_slice(&STEP_HAS);
            put_in(base).unwrap();
        }
        assert_eq!((&image[WORD..], &image[STEP..STEP + 3]), (&WORD_GETS[..], &STEP_GETS[..]));
    }

    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_has_both() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        for (rva, bytes) in [(WORD, &WORD_HAS[..]), (STEP, &STEP_HAS[..])] {
            let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(rva as u32))).unwrap();
            assert!(file[s.file_offset as usize + rva - s.rva as usize..].starts_with(bytes), "+{rva:#x}");
        }
    }
}
