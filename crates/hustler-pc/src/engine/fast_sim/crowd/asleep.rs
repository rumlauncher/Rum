//! How long people whom nobody sees wait for their next update. They are spread over the frames.
//!
//! The engine has an upper limit for the time that anybody gets in one update (0.23 s). What goes by beyond that is lost to them, and a limit made longer
//! lets them take one step of nearly a second. So nobody waits longer than the engine's own limit, which stays as it is.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use super::{FIGHT_UNSEEN, Manager, SLOTS, read};

const NEAR: f32 = 25.0;
const SECONDS: f32 = 0.2;
/// So much of the engine's limit, at the most.
const OF_LONGEST: f32 = 0.9;
/// In frames.
const LONGEST: u32 = 100;
const AHEAD: usize = 128;

/// By number: who it is (high half), and the frame of their next update.
static WAKE: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
/// How many wake in each of the next frames.
static LOAD: [AtomicU32; AHEAD] = [const { AtomicU32::new(0) }; AHEAD];
static LAST: AtomicU32 = AtomicU32::new(0);

const _: () = assert!(LONGEST < AHEAD as u32);

fn load(frame: u32) -> &'static AtomicU32 {
    &LOAD[frame as usize % AHEAD]
}

/// The longest time (seconds) that the engine gives anybody in one update; none: it has no such limit, and nobody waits for longer than it says.
///
/// # Safety
/// `manager` is the engine's.
pub(super) unsafe fn begin(manager: *const Manager, frame: u32) -> Option<f32> {
    let last = LAST.swap(frame, Relaxed);
    for past in 0..frame.wrapping_sub(last).min(AHEAD as u32) {
        load(last.wrapping_add(past)).store(0, Relaxed);
    }
    // SAFETY: by contract.
    longest(unsafe { (*manager).slowest })
}

fn longest(hertz: f32) -> Option<f32> {
    (hertz > 0.0 && hertz <= 60.0).then(|| 1.0 / hertz)
}

/// Up to a quarter sooner than after `frames`, where the fewest others wake.
fn next(frame: u32, frames: u32) -> u32 {
    let wait = (frames - frames / 4..=frames)
        .min_by_key(|&wait| (load(frame.wrapping_add(wait)).load(Relaxed), frames - wait))
        .expect("there is at least one");
    load(frame.wrapping_add(wait)).fetch_add(1, Relaxed);
    wait
}

/// Whether somebody this far (squared) from the player waits; if not they are updated as often as the engine has it.
pub(super) fn rests(apart: f32, fights: impl FnOnce() -> bool) -> bool {
    let beyond = |metres: f32| apart > metres * metres;
    beyond(FIGHT_UNSEEN) || beyond(NEAR) && !fights()
}

fn frames(longest: f32, step: f32) -> u32 {
    (SECONDS.min(longest * OF_LONGEST) / step).clamp(1.0, LONGEST as f32) as u32
}

/// Another frame of waiting would take them over the engine's limit.
fn is_due(waited: f32, longest: f32, step: f32) -> bool {
    waited + step > longest
}

/// # Safety
/// `rate` is the engine's note for this one.
pub(super) unsafe fn keep(rate: *mut u8, id: u32, frame: u32, longest: f32, step: f32) {
    let frames = frames(longest, step);
    let slot = &WAKE[id as usize % SLOTS];
    let held = slot.load(Relaxed);
    // SAFETY: by contract.
    let waited: f32 = unsafe { read(rate, 0x10C) };
    let left = if is_due(waited, longest, step) {
        0
    } else if (held >> 32) as u32 == id {
        (held as u32).wrapping_sub(frame) as i32
    } else {
        // SAFETY: by contract.
        i32::from(unsafe { read::<u8>(rate, 0x116) })
    }
    .clamp(0, frames as i32) as u32;
    let wait = if left == 0 { next(frame, frames) } else { left };
    slot.store(u64::from(id) << 32 | u64::from(frame.wrapping_add(wait)), Relaxed);
    // SAFETY: by contract.
    unsafe { rate.add(0x116).write(left as u8) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine's own limit.
    const HERTZ: f32 = 4.32;

    #[test]
    fn who_is_not_seen_waits_unless_they_are_near_or_fight_close_by() {
        let of = |metres: f32, fights| rests(metres * metres, || fights);
        assert_eq!([25.0, 26.0, 121.0].map(|metres| of(metres, false)), [false, true, true]);
        assert_eq!([26.0, 50.0, 51.0, 500.0].map(|metres| of(metres, true)), [false, false, true, true]);
    }

    #[test]
    fn nobody_waits_longer_than_the_engine_s_own_limit() {
        assert_eq!([longest(0.0), longest(-1.0), longest(61.0), longest(f32::NAN)], [None; 4]);
        let longest = longest(HERTZ).unwrap();
        for (fps, wanted) in [(25.0f32, 5u32), (30.0, 6), (60.0, 12), (120.0, 24)] {
            let step = 1.0 / fps;
            assert!(frames(longest, step).abs_diff(wanted) <= 1, "{fps}");
            // However long they are told to wait, they get their update before any time is lost.
            let waited = (1..).map(|n| n as f32 * step).find(|&waited| is_due(waited, longest, step)).unwrap();
            assert!(waited <= longest && waited + step > longest, "{fps}");
        }
        assert_eq!((frames(longest, 0.001), frames(longest, 1.0)), (LONGEST, 1));
        assert!(matches!(frames(0.1, 0.01), 8 | 9), "a shorter limit counts too");
    }
}
