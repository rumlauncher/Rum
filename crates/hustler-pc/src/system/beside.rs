//! What other programs hold of the card's memory.
//!
//! Windows gives a game nearly the whole card as long as little of it is in use, and takes off what the other programs hold only when it fills: with a
//! stream running beside the game that is some minutes into the world, when the textures lie there already. So the game's first aim leaves them their part.
//!
//! (Found and measured by Kosko4578, Yotikz `206b4a4c`, `neighbours.rs` and `pager.rs`; GPL-3.0-or-later.) `LARP_BESIDE_OTHERS=0`: nobody looks.
use windows_sys::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};

/// The desktop and what is always open hold so much at the most. That needs no room made for it: Windows gave the whole of what it said beside them.
const USUAL: u64 = 1280 << 20;

/// What Windows is going to give of the `given` it says now, with so much held by `others`: never less than half.
pub(super) fn given_beside(given: u64, others: u64) -> u64 {
    given.saturating_sub(others.saturating_sub(USUAL)).max(given / 2)
}

/// The bytes of the card's own memory that programs other than this one hold. None: nobody says.
pub(super) fn others() -> Option<u64> {
    if std::env::var("LARP_BESIDE_OTHERS").is_ok_and(|v| v.trim() == "0") {
        return None;
    }
    let ([high, low], [own, _]) = (crate::render::card_number()?, crate::render::card_memory_used()?);
    whole(high, low).map(|all| all.saturating_sub(own))
}

/// What all programs together hold of the card with this number.
fn whole(high: u32, low: u32) -> Option<u64> {
    let card = format!("luid_0x{high:08x}_0x{low:08x}_");
    let all = read(windows_sys::core::w!("\\GPU Adapter Memory(*)\\Dedicated Usage"));
    all.into_iter().filter(|(name, _)| name.to_ascii_lowercase().starts_with(&card)).map(|(_, bytes)| bytes).reduce(|a, b| a + b)
}

/// The names under a counter of Windows' and their figures; none where it cannot be read.
fn read(counter: windows_sys::core::PCWSTR) -> Vec<(String, u64)> {
    let mut found = Vec::new();
    // SAFETY: a query of ours, closed once. The items and the names they point to lie in `room`, which is as large as the call said and aligned for them.
    unsafe {
        let mut query = std::ptr::null_mut();
        if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
            return found;
        }
        let mut of = std::ptr::null_mut();
        let (mut size, mut count) = (0, 0);
        if PdhAddEnglishCounterW(query, counter, 0, &mut of) == 0
            && PdhCollectQueryData(query) == 0
            && PdhGetFormattedCounterArrayW(of, PDH_FMT_LARGE, &mut size, &mut count, std::ptr::null_mut()) == PDH_MORE_DATA
        {
            let mut room = vec![0u64; (size as usize).div_ceil(8)];
            let items = room.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(of, PDH_FMT_LARGE, &mut size, &mut count, items) == 0 {
                for item in std::slice::from_raw_parts(items, count as usize) {
                    let len = (0..).take_while(|&i| *item.szName.add(i) != 0).count();
                    // (0 and 1: the figure is there, and new.)
                    if item.FmtValue.CStatus <= 1 {
                        let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
                        found.push((name, item.FmtValue.Anonymous.largeValue.max(0) as u64));
                    }
                }
            }
        }
        PdhCloseQuery(query);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_others_hold_past_the_usual_comes_off() {
        const MB: u64 = 1 << 20;
        let given = |others: u64| given_beside(7127 * MB, others * MB) / MB;
        assert_eq!([0, 900, 1280].map(given), [7127; 3], "a usual desktop changes nothing");
        assert_eq!(given(1880), 6527);
        assert_eq!(given(8000), 3563, "half at least");
    }

    /// This PC's counters: a card's name is found, and the look takes no time to speak of.
    #[test]
    #[ignore = "looks at this PC's card"]
    fn windows_says_what_this_pcs_card_holds() {
        let began = std::time::Instant::now();
        let all = read(windows_sys::core::w!("\\GPU Adapter Memory(*)\\Dedicated Usage"));
        println!("{all:?} in {:.0?}", began.elapsed());
        let (name, bytes) = all.iter().max_by_key(|a| a.1).expect("a card");
        let part = |i: usize| u32::from_str_radix(name.split('_').nth(i).unwrap().trim_start_matches("0x"), 16).unwrap();
        assert!(*bytes > 0 && whole(part(1), part(2)).is_some_and(|all| all > 0));
        assert_eq!(whole(u32::MAX, u32::MAX), None);
    }
}
