//! The sums of the exposure wait until their histogram is empty.
//!
//! The engine finds how bright the picture is to be from a histogram of it: one dispatch empties that, the next counts the pixels into it, and nothing says
//! that the second has to wait for the first. A card that runs both at once empties it behind the count. With nothing in it the exposure rises, and the
//! picture gets brighter until it is white.
//!
//! So there is a barrier in front of the count. It is Tequila's (`f8be5fa3e2`, GPL-3.0-or-later), after larp-more-better v0.6.1.
//!
//! `LARP_EXPOSURE_UAV_BARRIER=0` leaves it out, to compare.
use std::sync::OnceLock;

/// The program that counts how many pixels are how bright.
pub(super) const SUMS: u64 = 0x214c_ae4f_6e1e_f745;

/// Whether nobody has switched it off.
pub(super) fn wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| asked(std::env::var("LARP_EXPOSURE_UAV_BARRIER").ok().as_deref()))
}

fn asked(said: Option<&str>) -> bool {
    said.is_none_or(|v| v.trim() != "0")
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn only_nought_switches_it_off() {
        assert_eq!([None, Some(""), Some("1"), Some(" 0 ")].map(asked), [true, true, true, false]);
    }
}
