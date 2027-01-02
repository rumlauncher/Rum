//! Textures far away get coarser while the card's memory is short, and finer again when there is room.
//!
//! Only with a limit (`LARP_CARD_BUDGET_MB`): it is seen. The engine streams for a console's memory and never looks at the card's. When the process has
//! more than Windows gives it, some of it lies beside the card. So once a frame what is in use is compared with the limit, and [`super::small`] takes levels off its choice.
//! What is near keeps its detail: at most one level goes there, as with "1 level down". The engine drops and loads the levels by its own jobs.
//!
//! Where a place has twice as much in it as others (the flat, with the city around it), coarser textures are not enough: there are 12,000 more of them, and
//! 500 MiB more of shapes. So when they have done what they can and there is still more in use than Windows gives, objects are drawn less far, too
//! ([`far`]), in two steps. The engine divides by that number in every frame, so nothing is made anew for it. At the same time the pool everything comes
//! out of gets smaller (`system/cap.rs`), and that is what holds: a MiB less in it is a MiB less on the card.
//!
//! What Windows says it gives is more than there is while another program (OBS) has some of the card: in a stream it said 6.4 GB, and from 5.8 on it put
//! ours away into ordinary memory, up to 600 MiB, without a word ([`crate::render::strayed`]). So what fits is learned from that ([`Fits`]).
//!
//! (The steps, their waiting times and the idea are VODKA's streaming pressure, `crates/larp-gpu/src/cardmem.rs`, after LarpCity's pull request 5691;
//! GPL-3.0-or-later. Theirs takes two levels off the nearest textures, too, and goes by what the pool refuses as well.)
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

/// Levels taken off at each step, for textures the engine wants at 0 (coarse and far) to 3 (fine and near).
const DROPS: [[u32; 4]; 5] = [[0, 0, 0, 0], [1, 1, 0, 0], [2, 1, 1, 0], [3, 2, 1, 1], [3, 2, 2, 1]];
/// The share of their distance objects are drawn to at the steps after those.
const FAR: [f32; 2] = [0.8, 0.65];
const COARSEST: u32 = DROPS.len() as u32 - 1;
const LAST: u32 = COARSEST + FAR.len() as u32;
/// The step for what Windows gives and what does not fit all the same. (Nothing is drawn less far for it.)
const FITTING: u32 = 3;
/// So many frames in a row it has to be short before the next step.
const RAISE: u32 = 8;
/// So many there has to be room before the last step is taken back; twice as many each time that was too early.
const LOWER: u32 = 150;
const MOST_BOUNCES: u32 = 3;
/// A step taken back was too early if it is needed again within so many frames.
const BOUNCE: u32 = 600;
/// So many frames above the target are more than a moment.
const SUSTAINED: u32 = 300;

#[derive(Debug, PartialEq, Eq)]
struct Pressure {
    step: u32,
    /// Frames in a row: above the target, waiting for the next step, with room.
    above: u32,
    hot: u32,
    calm: u32,
    bounces: u32,
    /// Frames since a step was taken back.
    since: u32,
}

/// What is left free of what Windows gives.
fn target(given: u64) -> u64 {
    given.saturating_sub((given / 16).max(512 << 20))
}

/// Windows' counter moves by this much without anything having been put away.
const NOISE: u64 = 32 << 20;
/// Less than this outside is as good as nothing: then what fits is tried a little higher at each reading (one in three seconds).
const NOTHING: u64 = 96 << 20;
const TRY: u64 = 4 << 20;
/// What fits falls by no more at a reading, and to no less than this below what Windows says.
const FALL: u64 = 128 << 20;
const DEEPEST: u64 = 640 << 20;
/// What is left free of what fits.
const SPARE: u64 = 64 << 20;

/// How much less than Windows says fits on the card.
#[derive(Default)]
struct Fits {
    less: u64,
    outside: u64,
}

impl Fits {
    /// Windows' counter was read: so much of ours lies outside, of what is in use and what Windows gives.
    fn read(&mut self, used: u64, given: u64, outside: u64) {
        if outside >= NOTHING && outside > self.outside + NOISE {
            // (More was just put away: what stayed is what fits.)
            let less = given.saturating_sub(used.saturating_sub(outside)).min(DEEPEST);
            self.less = self.less.max(less.min(self.less + FALL));
        } else if outside < NOTHING {
            self.less = self.less.saturating_sub(TRY);
        }
        self.outside = outside;
    }
}

impl Pressure {
    const NEW: Pressure = Pressure { step: 0, above: 0, hot: 0, calm: 0, bounces: 0, since: u32::MAX };

    /// A frame with so many bytes in use of those given, of which so many fit; the new step if it is another.
    fn frame(&mut self, used: u64, given: u64, fits: u64) -> Option<u32> {
        if given == 0 {
            return None;
        }
        self.since = self.since.saturating_add(1);
        if self.since == BOUNCE {
            self.bounces = self.bounces.saturating_sub(1);
        }
        let above = used > target(given).min(fits.saturating_sub(SPARE));
        self.above = if above { self.above.saturating_add(1) } else { 0 };
        let wanted = match () {
            () if used > given && self.step >= COARSEST => LAST,
            () if used > given => COARSEST,
            () if self.above >= SUSTAINED || used > fits => FITTING,
            () if above => 2,
            () => 0,
        };
        if self.step < wanted {
            self.calm = 0;
            self.hot += 1;
            // (What coarser textures give back takes the engine some seconds.)
            if self.hot < if self.step < COARSEST { RAISE } else { SUSTAINED } {
                return None;
            }
            self.hot = 0;
            if self.since < BOUNCE {
                self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
            }
            self.since = u32::MAX;
            self.step += 1;
            return Some(self.step);
        }
        self.hot = 0;
        self.calm = if above || self.step == 0 { 0 } else { self.calm + 1 };
        if self.calm < LOWER << self.bounces {
            return None;
        }
        self.calm = 0;
        self.since = 0;
        self.step -= 1;
        Some(self.step)
    }
}

static PRESSURE: Mutex<Pressure> = Mutex::new(Pressure::NEW);
static STEP: AtomicU32 = AtomicU32::new(0);

/// The player's limit in MiB (`LARP_CARD_BUDGET_MB`), in bytes. None, nought or no number: there is none, and every texture stays as the engine chooses.
/// (Shadder v11 keeps its memory down on a card of 8 GB this way, with VODKA's `--card-budget`.)
fn limit(said: Option<&str>) -> Option<u64> {
    said.and_then(|text| text.trim().parse::<u64>().ok()).filter(|&mib| mib != 0).map(|mib| mib.saturating_mul(1 << 20))
}

/// A frame ended with so many bytes of the card's in use, of so many Windows gives.
pub fn frame([used, given]: [u64; 2]) {
    static LIMIT: OnceLock<Option<u64>> = OnceLock::new();
    let Some(limit) = *LIMIT.get_or_init(|| limit(std::env::var("LARP_CARD_BUDGET_MB").ok().as_deref())) else { return };
    // (The pool goes by what Windows gives. By a lower limit of the player's it lost 1.9 GB with room on the card, and textures came and went.)
    let less = fits_less(used, given);
    let room = given as i64 - used as i64;
    let fits = given.saturating_sub(less);
    let given = given.min(limit);
    let step = PRESSURE.lock().unwrap_or_else(PoisonError::into_inner).frame(used, given, fits.min(given));
    let over = over(used, fits, crate::render::strayed::reading().1, STEP.load(Relaxed));
    crate::system::card_has_left(room, STEP.load(Relaxed) >= COARSEST, over);
    if let Some(step) = step {
        STEP.store(step, Relaxed);
        tracing::info!("streaming pressure: step {step} of {LAST} (0: as the engine chooses; from {} on objects are drawn less far); {} of {} MiB on the card, {} wanted", COARSEST + 1, used >> 20, given >> 20, target(given) >> 20);
    }
}

/// How much more is in use than fits, while some of it does lie outside and the textures' steps for that are taken. (On December 31, 2026, a card beside OBS
/// had 6.4 GB in use of 6.6, and 70 to 420 MiB of them lay in ordinary memory for 24 minutes: what Windows gives was never passed, so nobody made room.)
fn over(used: u64, fits: u64, outside: u64, step: u32) -> u64 {
    if step >= FITTING && outside >= NOTHING { used.saturating_sub(fits) } else { 0 }
}

/// How much less than Windows says fits, by the last reading of its counter. (`LARP_CARD_FITS=0`: what it says is believed.)
fn fits_less(used: u64, given: u64) -> u64 {
    static FITS: Mutex<(Fits, u32, u64)> = Mutex::new((Fits { less: 0, outside: 0 }, 0, 0));
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var("LARP_CARD_FITS").map_or(true, |v| v.trim() != "0")) {
        return 0;
    }
    let mut held = FITS.lock().unwrap_or_else(PoisonError::into_inner);
    let (fits, seen, told) = &mut *held;
    let (reading, outside) = crate::render::strayed::reading();
    if reading != *seen {
        *seen = reading;
        fits.read(used, given, outside);
        if fits.less.abs_diff(*told) >= FALL {
            *told = fits.less;
            tracing::info!("streaming pressure: {} MiB fit on the card, where Windows says {} ({} MiB in use, {} put away)", (given - fits.less.min(given)) >> 20, given >> 20, used >> 20, outside >> 20);
        }
    }
    fits.less
}

/// So many levels go off a texture the engine wants at `level`.
pub(super) fn drop_of(level: u32) -> u32 {
    DROPS[STEP.load(Relaxed).min(COARSEST) as usize][level.min(3) as usize]
}

/// The share of their distance objects are drawn to now.
pub(crate) fn far() -> f32 {
    far_at(STEP.load(Relaxed))
}

fn far_at(step: u32) -> f32 {
    step.checked_sub(COARSEST + 1).map_or(1.0, |n| FAR[(n as usize).min(FAR.len() - 1)])
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIVEN: u64 = 6500 << 20;

    fn run(p: &mut Pressure, frames: u32, mib: u64) -> Vec<u32> {
        (0..frames).filter_map(|_| p.frame(mib << 20, GIVEN, GIVEN)).collect()
    }

    /// Readings of the stream on December 28, 2026, 00:00 to 00:14 (`play.log`): MiB in use, given by Windows, put away.
    const STREAM: [(u64, u64, u64); 14] = [
        (6400, 6941, 0), (6320, 6515, 192), (6300, 6521, 253), (6250, 6521, 285), (6200, 6521, 235), (6090, 6521, 93), (6090, 6521, 269),
        (5955, 6517, 221), (5908, 6359, 605), (5628, 6377, 285), (5541, 6359, 93), (5570, 6345, 63), (5864, 6362, 271), (5711, 6359, 63),
    ];

    #[test]
    fn what_fits_is_learned_from_what_windows_puts_away() {
        let mut fits = Fits::default();
        let seen: Vec<u64> = STREAM.iter().map(|&(used, given, outside)| { fits.read(used << 20, given << 20, outside << 20); fits.less >> 20 }).collect();
        assert_eq!(seen[..3], [0, 128, 256], "by and by, and only when more goes");
        assert_eq!(seen[3], 384 - 128, "no more went");
        assert!(seen.iter().all(|&less| less <= DEEPEST >> 20) && seen[13] >= 480, "{seen:?}");
        // The stream is over: it is tried again, slowly.
        for _ in 0..20 * 10 {
            fits.read(5700 << 20, 6940 << 20, 0);
        }
        assert_eq!(fits.less, 0);
    }

    #[test]
    fn textures_get_coarser_when_it_does_not_fit_and_objects_stay() {
        let mut p = Pressure::NEW;
        let mut go = |mib: u64, fits: u64, frames| (0..frames).filter_map(|_| p.frame(mib << 20, GIVEN, fits << 20)).collect::<Vec<_>>();
        assert_eq!(go(5900, 6500, 2000), []);
        assert_eq!(go(5900, 5800, 5000), [1, 2, FITTING], "Windows says there is room, and there is none");
        assert_eq!(go(5700, 5800, 2000), [2, 1, 0]);
    }

    #[test]
    fn far_textures_get_coarser_while_memory_is_short_and_finer_again() {
        let mut p = Pressure::NEW;
        assert_eq!(run(&mut p, 2000, 5900), [], "there is room");
        assert_eq!(run(&mut p, 7, 6100), [], "a moment is nothing");
        assert_eq!(run(&mut p, 1, 5900), []);
        assert_eq!(run(&mut p, 200, 6100), [1, 2], "above the target");
        assert_eq!(run(&mut p, 200, 6100), [3], "for long");
        assert_eq!(run(&mut p, 2000, 6100), [], "and no further");
        assert_eq!(run(&mut p, 20, 6600), [4], "more than Windows gives");
        assert_eq!(run(&mut p, 2000, 6100), [], "it stays until there is room");
        assert_eq!(run(&mut p, 299, 6600), [], "coarser textures get their time");
        assert_eq!(run(&mut p, 1, 6600), [5], "then objects are drawn less far");
        assert_eq!(run(&mut p, 2000, 6600), [6], "and no further");
        assert_eq!(run(&mut p, 2000, 6100), []);
        assert_eq!(run(&mut p, 300, 5900), [5, 4]);
        assert_eq!(run(&mut p, 600, 5900), [3, 2, 1, 0]);
        // Too early: it waits twice as long the next time.
        assert_eq!(run(&mut p, 20, 6100), [1, 2]);
        assert_eq!((run(&mut p, 299, 5900), run(&mut p, 1, 5900)), (vec![], vec![1]));
        // Nobody says what there is: everything stays.
        assert_eq!((p.frame(u64::MAX, 0, 0), p.step), (None, 1));
    }

    #[test]
    fn room_is_made_only_for_what_does_lie_outside() {
        let over = |used: u64, fits: u64, outside: u64, step| over(used << 20, fits << 20, outside << 20, step) >> 20;
        assert_eq!(over(6435, 6157, 390, FITTING), 278, "December 31, 2026, 02:03");
        assert_eq!(over(6435, 6157, 70, FITTING), 0, "what fits was learned too low");
        assert_eq!(over(6435, 6157, 390, 2), 0, "coarser textures come first");
        assert_eq!(over(6000, 6157, 390, FITTING), 0);
    }

    #[test]
    fn a_limit_is_a_number_of_mib() {
        assert_eq!([None, Some(""), Some("0"), Some("much")].map(limit), [None; 4]);
        assert_eq!(limit(Some(" 6000 ")), Some(6000 << 20));
    }

    #[test]
    fn objects_are_drawn_less_far_only_after_all_of_the_textures_steps() {
        assert_eq!([0, 4, 5, 6, 7].map(far_at), [1.0, 1.0, 0.8, 0.65, 0.65]);
    }

    #[test]
    fn what_is_near_loses_one_level_at_the_most() {
        assert!(DROPS.iter().all(|step| step[3] <= 1));
        assert!(DROPS.windows(2).all(|w| (0..4).all(|i| w[0][i] <= w[1][i])), "each step is coarser");
        // Of two textures the finer one never becomes the coarser.
        let left = |step: &[u32; 4]| [0, 1, 2, 3u32].map(|l| l.saturating_sub(step[l as usize]));
        assert!(DROPS.iter().all(|step| left(step).is_sorted()));
    }
}
