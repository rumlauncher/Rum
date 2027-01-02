//! Two whole passes of a frame that need no more than thirty a second: what is to be loaded, and the sound.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use super::{FRAME, global, periods, step};

mod loading;
mod sound;

/// The picture is black, as while the world loads.
const BLACKED: usize = 0x745_3ED0;

struct Turn {
    phase: u32,
    waited: AtomicU32,
    seen: AtomicU32,
}

impl Turn {
    const fn new(phase: u32) -> Self {
        Self { phase, waited: AtomicU32::new(0), seen: AtomicU32::new(0) }
    }

    fn comes(&self, frame: u32, step: f32, blacked: bool) -> bool {
        let waited = self.waited.load(Relaxed) + 1;
        let moved = self.seen.swap(frame, Relaxed) != frame;
        let due = blacked || step <= 0.0 || {
            let period = u32::from(periods(step)[0]);
            waited >= period || moved && frame.wrapping_add(self.phase) % period == 0
        };
        self.waited.store(if due { 0 } else { waited }, Relaxed);
        due
    }

    /// # Safety
    /// The program at [`super::base`] runs.
    unsafe fn due(&self) -> bool {
        // SAFETY: by contract.
        unsafe { self.comes(global(FRAME), step(), global::<u32>(BLACKED) != 0) }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    // SAFETY: the caller's.
    unsafe {
        loading::install(all);
        sound::install(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_comes_thirty_times_a_second_and_always_while_it_is_black() {
        for (fps, every) in [(25.0f32, 1), (30.0, 1), (60.0, 2), (120.0, 4)] {
            let turn = Turn::new(1);
            let count = |blacked, step| (100..340).filter(|&frame| turn.comes(frame, step, blacked)).count();
            assert!(count(false, 1.0 / fps).abs_diff(240 / every) <= 1, "{fps}");
            assert_eq!((count(true, 1.0 / fps), count(false, 0.0)), (240, 240));
        }
    }
}
