//! People out of sight wait longer ([`asleep`]), and one who comes into sight again is brought up to date at once, twice in a row.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use super::{Call, Code, FIGHT_UNSEEN, FRAME, Item, List, Manager, PED, REAL_STEP, distance_squared, fighting, function, global, items, player, rate_of, read, step};

mod asleep;
mod unwatched;

const VIEWS: u8 = 0xF;
const DUE: u8 = 0x8;
const FORCED: u8 = 0x50;

/// Out of sight for more frames than this: nobody looks. In sight after more than that: they are back.
const HIDDEN: u32 = 8;
const RETURNED: u32 = 4;
const SLOTS: usize = 2048;

const SHARE: usize = 0x500_8010;
const DIRECTOR: usize = 0x4D9_FA40;

/// By number: who it is (high half), and the frame they were seen in last.
static SEEN: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
/// Who came back in the last frame.
static AGAIN: [AtomicU32; SLOTS] = [const { AtomicU32::new(0) }; SLOTS];

fn last_seen(id: u32) -> Option<u32> {
    let held = SEEN[id as usize % SLOTS].load(Relaxed);
    ((held >> 32) as u32 == id).then_some(held as u32)
}

/// # Safety
/// All of it is the engine's.
unsafe fn settle(manager: *const Manager, items: &[Item]) {
    // SAFETY: by contract.
    unsafe {
        let player = player();
        let frame: u32 = global(FRAME);
        let step = step().max(global::<f32>(REAL_STEP).clamp(0.002, 0.1));
        let longest = asleep::begin(manager, frame).filter(|_| !player.is_null());
        for item in items {
            let entity = item.entity;
            if entity.is_null() || read::<u8>(entity, 0x30) != PED {
                continue;
            }
            let id: u32 = read(entity, 0x9C);
            let slot = id as usize % SLOTS;
            let last = last_seen(id);
            let seen = item.seen & VIEWS != 0;
            if seen || last.is_none() {
                let at = if seen { frame } else { frame.wrapping_sub(HIDDEN + 1) };
                SEEN[slot].store(u64::from(id) << 32 | u64::from(at), Relaxed);
            }
            let returned = seen && last.is_none_or(|last| frame.wrapping_sub(last) > RETURNED);
            let again = seen && AGAIN[slot].swap(if returned { id } else { 0 }, Relaxed) == id;
            let resting = longest.filter(|_| !seen && last.is_some_and(|last| frame.wrapping_sub(last) > HIDDEN));
            if !(returned || again || resting.is_some()) {
                continue;
            }
            let director = function::<unsafe extern "system" fn(u32) -> *const u8>(DIRECTOR)(id);
            if director.is_null() {
                continue;
            }
            let rate = rate_of(director);
            if rate.is_null() || read::<u8>(rate, 0x119) & FORCED != 0 {
                continue;
            }
            if let Some(longest) = resting {
                if entity != player && asleep::rests(distance_squared(entity, player), || fighting(entity)) {
                    asleep::keep(rate, id, frame, longest, step);
                }
            } else if read::<u8>(rate, 0x116) != 0 && read::<u8>(rate, 0x11A) & DUE != 0 {
                rate.add(0x116).write(0);
            }
        }
    }
}

/// In the place of the function that says who waits how long, right after [`super::levels`].
unsafe extern "system" fn share(manager: *mut Manager, list: *const List) {
    // SAFETY: called as the engine's own.
    unsafe {
        let items = items(list);
        function::<unsafe extern "system" fn(*mut Manager, *const List)>(SHARE)(manager, list);
        settle(manager, items);
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "people out of sight";
    let code = [Code(SHARE, 0x500_85D6, "c2ea445ec77e39ffe1fe5dfb83bfc721b3942d25b0054e2e5423c5cc0110f390")];
    // SAFETY: the caller's.
    unsafe {
        let there = super::known(WHAT, &code) && super::place(WHAT, &[Call { at: 0x500_77BC, to: SHARE, with: share as *const () as usize }])?;
        all.push((WHAT, there));
        if there {
            unwatched::install(all)?;
        }
    }
    Ok(())
}
