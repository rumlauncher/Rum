//! What held a long frame up (`docs/PC_RENDER.md`, "Long frames").
//!
//! A player feels the few long frames, not the many usual ones. Whatever of ours may hold one up notes how long it did, each kind in a sum of its own
//! ([`On`]). When the window shows a frame that took much longer than those before it, the log says how much of each kind there was since the last.
//! Together that can be more than the frame took, for many threads work on one; and what the engine itself was slow with is not in it: a long frame
//! with next to nothing noted is the engine's (or Windows').
use std::fmt::Write as _;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;

use crate::panels::Spent;
use crate::streamline::abi;

/// What can hold a frame up.
#[derive(Clone, Copy)]
pub(crate) enum On {
    /// A draw waits for its graphics program.
    Programs,
    /// Work the engine does only once waits for a texture of the files.
    Textures,
    /// A texture of the files gets its memory on the card.
    Making,
    /// Memory is shown to the card.
    Mapping,
    /// Heaps that had not been made ahead. (Part of [`On::Mapping`].)
    Heaps,
    /// The engine's buffers are followed.
    Buffers,
    /// A context gets a page for the frame's data.
    Pages,
    /// Lists go to the card.
    Lists,
    /// A thread of the engine's sleeps until the card is so far.
    Card,
    /// The picture goes to the window.
    Screen,
    /// The engine gets memory from Windows, or gives it back.
    Memory,
    /// The driver takes its time with a draw or a dispatch (known only while its calls are timed).
    Driver,
    /// A texture that lay beside the card comes back at once.
    Back,
}

const NAMES: [&str; 13] = [
    "waiting for graphics programs",
    "waiting for textures",
    "making textures",
    "mapping memory",
    "making memory for that",
    "buffers",
    "pages",
    "handing lists over",
    "asleep until the card was so far",
    "handing the picture over",
    "memory from Windows",
    "long calls of the driver",
    "bringing textures back",
];
/// How many of the longest are told of at a time.
const TOLD: usize = 4;
/// Less than this of anything is not worth a word.
const LITTLE: Duration = Duration::from_micros(300);

/// How long (nanoseconds), and how often, of each kind since the start.
static SPENT: [[AtomicU64; 2]; NAMES.len()] = [const { [const { AtomicU64::new(0) }; 2] }; NAMES.len()];

/// A frame may have been held up for so long.
pub(crate) fn spent(on: On, time: Duration) {
    let [all, times] = &SPENT[on as usize];
    all.fetch_add(time.as_nanos() as u64, Relaxed);
    times.fetch_add(1, Relaxed);
}

/// Whether the calls into the driver are timed.
static TIMED: AtomicBool = AtomicBool::new(false);
/// A call of the driver's that takes this long is one to tell of. (Usually it is a microsecond.)
const HELD: Duration = Duration::from_millis(1);
/// So many are told of one by one.
const MOST: u64 = 500;

/// From now on the calls into the driver are timed.
pub(super) fn time_calls() {
    TIMED.store(true, Relaxed);
}

/// A call into the driver begins: when, if anybody wants to know.
#[inline]
pub(super) fn begins() -> Option<Instant> {
    TIMED.load(Relaxed).then(Instant::now)
}

/// It is over. `says`: what it was, if it took long.
#[inline]
pub(super) fn is_over(began: Option<Instant>, says: impl FnOnce() -> String) {
    let Some(took) = began.map(|b| b.elapsed()).filter(|&t| t >= HELD) else { return };
    spent(On::Driver, took);
    if SPENT[On::Driver as usize][1].load(Relaxed) <= MOST {
        tracing::info!("PC renderer: the driver took {:.1} ms {}", ms(took), says());
    }
}

/// The two parts of a frame the engine itself works at, by their places at Reflex's markers (`streamline/abi.rs`): where each begins, one further it ends.
const PARTS: [(u32, &str); 2] = [(abi::SIMULATION_START, "update"), (abi::RENDER_SUBMIT_START, "drawing")];
/// When each began, in nanoseconds since [`START`] (0: it is over), and how long the longest since the last picture took.
static AT: [[AtomicU64; 2]; 2] = [const { [const { AtomicU64::new(0) }; 2] }; 2];
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// A frame is at this place of its way.
pub(crate) fn at(place: u32) {
    for (&(begins, _), [began, longest]) in PARTS.iter().zip(&AT) {
        let now = || (START.elapsed().as_nanos() as u64).max(1);
        if place == begins {
            began.store(now(), Relaxed);
        } else if place == begins + 1 {
            let since = began.swap(0, Relaxed);
            if since != 0 {
                longest.fetch_max(now().saturating_sub(since), Relaxed);
            }
        }
    }
}

/// What Windows counts of the processors, and how often memory that a thread wanted was not at hand.
#[derive(Clone, Copy)]
struct Pc {
    spent: Spent,
    faults: u32,
}

impl Pc {
    fn now() -> Option<Pc> {
        let mut memory = PROCESS_MEMORY_COUNTERS::default();
        // SAFETY: a plain question about this process, with room for the answer.
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, size_of_val(&memory) as u32) }.ok().ok()?;
        Some(Pc { spent: Spent::now()?, faults: memory.PageFaultCount })
    }

    /// Milliseconds on all processors together with the game and with other programs since `before`, and the faults.
    fn since(self, before: Pc) -> [f64; 3] {
        let of = |now: u64, before: u64| now.saturating_sub(before) as f64 / 10_000.0;
        let game = of(self.spent.game, before.spent.game);
        let others = of(self.spent.all, before.spent.all) - of(self.spent.idle, before.spent.idle) - game;
        [game, others.max(0.0), self.faults.wrapping_sub(before.faults).into()]
    }
}

type Sums = [[u64; 2]; NAMES.len()];

/// A frame that took long.
struct Long {
    number: u64,
    took: Duration,
    /// When it was over, by the clock the log goes by.
    over: SystemTime,
    of: Sums,
    /// The longest update and the longest drawing meanwhile.
    parts: [Duration; 2],
    pc: Option<[f64; 3]>,
}

/// The long frames of some seconds.
#[derive(Default)]
pub(super) struct Slow {
    before: Sums,
    pc: Option<Pc>,
    longest: Vec<Long>,
}

/// From when on a frame is one a player feels, when one usually takes `usual`.
pub(super) fn late(usual: Duration) -> Duration {
    (usual * 3 / 2).max(usual + Duration::from_millis(6))
}

/// Whether one that took so long is (nobody knows, if nobody knows what is usual: nought).
fn is_long(took: Duration, usual: Duration) -> bool {
    !usual.is_zero() && took > late(usual)
}

impl Slow {
    /// A frame is over.
    pub(super) fn frame(&mut self, number: u64, took: Duration, usual: Duration) {
        let now = SPENT.each_ref().map(|s| s.each_ref().map(|n| n.load(Relaxed)));
        let mut of = now;
        for (new, old) in of.iter_mut().flatten().zip(self.before.iter().flatten()) {
            *new -= old;
        }
        self.before = now;
        let parts = AT.each_ref().map(|[_, longest]| Duration::from_nanos(longest.swap(0, Relaxed)));
        let pc_now = Pc::now();
        let pc = pc_now.zip(self.pc).map(|(now, before)| now.since(before));
        self.pc = pc_now;
        if !is_long(took, usual) {
            return;
        }
        let at = self.longest.partition_point(|l| l.took >= took);
        if at < TOLD {
            self.longest.insert(at, Long { number, took, over: SystemTime::now(), of, parts, pc });
            self.longest.truncate(TOLD);
        }
    }

    /// The longest since the last call, one a line.
    pub(super) fn told(&mut self) -> Vec<String> {
        std::mem::take(&mut self.longest).iter().map(Long::to_string).collect()
    }
}

impl std::fmt::Display for Long {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let day = self.over.duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() % 86_400_000_000;
        let (s, us) = (day / 1_000_000, day % 1_000_000);
        write!(f, "frame {} took {:.1} ms and was over at {:02}:{:02}:{:02}.{us:06}", self.number, ms(self.took), s / 3600, s / 60 % 60, s % 60)?;
        let mut held: Vec<_> = self.of.iter().zip(NAMES).map(|(&[ns, n], name)| (Duration::from_nanos(ns), n, name)).filter(|h| h.0 >= LITTLE).collect();
        held.sort_by_key(|h| std::cmp::Reverse(h.0));
        if held.is_empty() {
            f.write_str("; nothing of ours held it up")?;
        } else {
            let mut all = String::new();
            for (time, n, name) in held {
                let _ = write!(all, ", {name} {:.1} ms ({n})", ms(time));
            }
            write!(f, "; meanwhile, all threads together: {}", &all[2..])?;
        }
        for (time, (_, name)) in self.parts.iter().zip(PARTS).filter(|(time, _)| !time.is_zero()) {
            write!(f, "; the longest {name} took {:.1} ms", ms(*time))?;
        }
        // (Windows counts in steps of some milliseconds.)
        let Some([game, others, faults]) = self.pc else { return Ok(()) };
        write!(f, "; the processors: about {game:.0} ms with the game, {others:.0} with other programs; {faults} page faults")
    }
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_call_into_the_driver_is_told_of_once_somebody_asks() {
        let sum = || SPENT[On::Driver as usize].each_ref().map(|n| n.load(Relaxed));
        // How long, and how often.
        let after = |took: Duration| {
            let (before, began) = (sum(), begins());
            std::thread::sleep(took);
            is_over(began, || "for a test".to_owned());
            let now = sum();
            (began.is_some(), [now[0] - before[0], now[1] - before[1]])
        };
        // (Nobody else in here asks for it.)
        assert_eq!(after(2 * HELD), (false, [0, 0]));
        time_calls();
        let (timed, [time, times]) = after(2 * HELD);
        assert!(timed && times >= 1 && time >= 2 * HELD.as_nanos() as u64);
    }

    #[test]
    fn a_long_frame_is_told_of_with_what_held_it_up() {
        let ms = Duration::from_millis;
        // (The sums are everybody's: other tests may add to them, so only what is told of the kinds used here is looked at.)
        let mut slow = Slow::default();
        slow.frame(1, ms(500), Duration::ZERO);
        assert!(slow.told().is_empty(), "nobody knows yet what is usual");
        spent(On::Programs, ms(7));
        slow.frame(2, ms(17), ms(16));
        assert!(slow.told().is_empty(), "a usual frame");
        // What was spent in the usual one is not the next one's.
        spent(On::Programs, ms(20));
        spent(On::Programs, ms(5));
        spent(On::Pages, Duration::from_micros(40));
        slow.frame(3, ms(48), ms(16));
        slow.frame(4, ms(70), ms(16));
        let told = slow.told();
        assert_eq!(told.len(), 2);
        assert!(told[0].starts_with("frame 4 took 70.0 ms and was over at "), "the longest comes first: {}", told[0]);
        assert!(!told[0].contains("graphics programs"), "{}", told[0]);
        assert!(told[1].contains("frame 3 took 48.0 ms") && told[1].contains("waiting for graphics programs 25.0 ms (2)"), "{}", told[1]);
        assert!(!told[1].contains("pages"), "too little for a word: {}", told[1]);
        assert!(slow.told().is_empty());
        // Only the longest few.
        (0..9).for_each(|i| slow.frame(10 + i, ms(40 + i), ms(16)));
        let told = slow.told();
        assert_eq!(told.len(), TOLD);
        assert!(told[0].starts_with("frame 18 ") && told[TOLD - 1].starts_with("frame 15 "));
    }

    #[test]
    fn a_long_frame_says_how_long_the_engine_was_at_it_and_what_the_processors_did() {
        let mut slow = Slow::default();
        slow.frame(1, Duration::from_millis(16), Duration::from_millis(16));
        at(abi::RENDER_SUBMIT_START);
        std::thread::sleep(Duration::from_millis(12));
        at(abi::RENDER_SUBMIT_END);
        // (An end without a beginning says nothing.)
        at(abi::RENDER_SUBMIT_END);
        slow.frame(2, Duration::from_millis(60), Duration::from_millis(16));
        let told = slow.told().remove(0);
        let drawing: f64 = told.split("the longest drawing took ").nth(1).and_then(|t| t.split(' ').next()).unwrap().parse().unwrap();
        assert!((12.0..60.0).contains(&drawing) && told.contains("ms with the game") && told.ends_with(" page faults"), "{told}");
        let spent = |game, idle, all| Spent { game, idle, all };
        let (before, now) = (Pc { spent: spent(0, 0, 0), faults: u32::MAX }, Pc { spent: spent(200_000, 500_000, 1_000_000), faults: 4 });
        assert_eq!(now.since(before), [20.0, 30.0, 5.0]);
    }

    #[test]
    fn a_frame_is_long_when_one_feels_it() {
        let ms = Duration::from_millis;
        assert!(!is_long(ms(30), ms(24)) && is_long(ms(40), ms(24)));
        // At many frames a second half as much again is still little.
        assert!(!is_long(ms(10), ms(5)) && is_long(ms(12), ms(5)));
        assert!(!is_long(ms(900), Duration::ZERO));
    }
}
