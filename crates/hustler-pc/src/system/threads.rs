//! The game's threads and the process they run in (docs/PC_SYSTEM.md, "Threads").
//!
//! The engine lays its threads out for the console: each on one of fourteen processors, some of them far above the rest. Windows knows better
//! where they run on a PC, so its wishes for places are not passed on. What its arithmetic counts on is kept: numbers next to nothing are nothing.
use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Media::timeBeginPeriod;
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows_sys::Win32::System::SystemInformation::GROUP_AFFINITY;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};

use super::imports::Ours;

pub(super) fn imports() -> Vec<Ours> {
    const THREADS: &str = "api-ms-win-core-processthreads-l1-1-0.dll";
    vec![
        (THREADS, "CreateThread", create as *const () as usize),
        (THREADS, "SetThreadPriority", priority as *const () as usize),
        ("api-ms-win-core-processthreads-l1-1-2.dll", "SetProcessPriorityBoost", boost as *const () as usize),
        ("api-ms-win-core-processtopology-l1-1-0.dll", "SetThreadGroupAffinity", place as *const () as usize),
    ]
}

/// What the process asks of Windows for as long as the game runs. On its first thread, before there is a window.
pub(super) fn process() {
    // SAFETY: plain settings of this process and this thread.
    unsafe {
        // It counts in the screen's own pixels.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // The engine paces itself with waits of a few milliseconds, which take up to sixteen unless one asks. And it is not slowed down when its
        // window is behind another. (Each by itself: older versions of Windows know only the first.)
        for what in [PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION] {
            let never = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: what, StateMask: 0 };
            let bytes = size_of_val(&never) as u32;
            SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, (&raw const never).cast(), bytes);
        }
        timeBeginPeriod(1);
        // It goes before other programs, as Fidelity's launcher starts the game; `LARP_PRIORITY` says `normal`, `above` or `high`.
        let class = match std::env::var("LARP_PRIORITY").unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            _ if crate::render::only_compiles().is_some() => NORMAL_PRIORITY_CLASS,
            "normal" => NORMAL_PRIORITY_CLASS,
            "above" => ABOVE_NORMAL_PRIORITY_CLASS,
            _ => HIGH_PRIORITY_CLASS,
        };
        SetPriorityClass(GetCurrentProcess(), class);
        // The screen stays on. (Somebody with a gamepad touches neither keys nor mouse.)
        SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
    }
    near_nothing_is_nothing();
}

/// On this thread numbers too small to be written in the usual way count as zero, as in every thread of the game's on the console.
fn near_nothing_is_nothing() {
    const RESULTS: u32 = 0x8000;
    const OPERANDS: u32 = 0x0040;
    let mut control = 0u32;
    // SAFETY: the thread's own control word for such arithmetic.
    unsafe {
        std::arch::asm!("stmxcsr [{}]", in(reg) &raw mut control, options(nostack));
        control |= RESULTS | OPERANDS;
        std::arch::asm!("ldmxcsr [{}]", in(reg) &raw const control, options(nostack));
    }
}

struct Begins {
    routine: LPTHREAD_START_ROUTINE,
    own: *mut c_void,
}

unsafe extern "system" fn begins(at: *mut c_void) -> u32 {
    // SAFETY: made by `create` for this thread alone.
    let Begins { routine, own } = *unsafe { Box::from_raw(at.cast::<Begins>()) };
    near_nothing_is_nothing();
    // SAFETY: the engine's routine, with what it wants to have there.
    routine.map_or(0, |routine| unsafe { routine(own) })
}

unsafe extern "system" fn create(
    security: *const SECURITY_ATTRIBUTES,
    stack: usize,
    routine: LPTHREAD_START_ROUTINE,
    own: *mut c_void,
    flags: u32,
    number: *mut u32,
) -> HANDLE {
    let at = Box::into_raw(Box::new(Begins { routine, own }));
    // SAFETY: as the engine asked, with ours in front.
    unsafe {
        let thread = CreateThread(security, stack, Some(begins), at.cast(), flags, number);
        if thread.is_null() {
            drop(Box::from_raw(at));
        } else if keys_up() {
            let which = GetThreadId(thread);
            if is_key(super::base(), routine.map_or(0, |r| r as usize), own as usize) {
                keys().insert(which);
                SetThreadPriority(thread, THREAD_PRIORITY_ABOVE_NORMAL);
                tracing::info!("threads: a key one ({which}) stands one step up (LARP_KEY_THREADS_UP=1)");
            } else {
                // (A number that was another thread's before is no longer that one's.)
                keys().remove(&which);
            }
        }
        thread
    }
}

/// With `LARP_KEY_THREADS_UP=1`: the threads that draw, record and turn the world stand one step above normal at least, so that another program that is
/// busy for a moment does not keep a frame waiting. Not by itself: not measured yet. (From Darner 701f55a3, GPL-3.0-or-later.)
fn keys_up() -> bool {
    static UP: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_KEY_THREADS_UP").is_ok_and(|v| v.trim() == "1"));
    *UP
}

/// The key threads' numbers.
fn keys() -> MutexGuard<'static, HashSet<u32>> {
    static KEYS: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Mutex::default);
    KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a thread that begins at `routine` with `own` is one of them: the engine begins all of its threads at one place, with a block whose first word
/// is what the thread is for.
///
/// # Safety
/// `base`: the program of this build, or 0; `own`: what it gives the thread.
unsafe fn is_key(base: usize, routine: usize, own: usize) -> bool {
    const BEGINS: usize = 0x221_5EA0;
    const DRAWS: usize = 0x23C_EFB0;
    const RECORDS: usize = 0x43C_4140;
    const UPDATES: usize = 0x259_2C40;
    // SAFETY: by contract; what begins there reads the same word.
    base != 0 && routine == base + BEGINS && own != 0 && [DRAWS, RECORDS, UPDATES].contains(&unsafe { (own as *const usize).read_unaligned() }.wrapping_sub(base))
}

/// How high a thread may stand where there are few processors: the engine's many threads far above the rest would leave the driver's none.
fn at_most(wish: i32, processors: usize) -> i32 {
    const FEW: usize = 12;
    if processors <= FEW && (THREAD_PRIORITY_ABOVE_NORMAL + 1..THREAD_PRIORITY_TIME_CRITICAL).contains(&wish) {
        THREAD_PRIORITY_ABOVE_NORMAL
    } else {
        wish
    }
}

/// With `LARP_LOADERS_FIRST=1`: the calling thread does little, but a frame may wait for it, so it goes before the engine's workers. They spin while they wait, and where there are
/// more of them than processors, whoever has the same rank stands aside until Windows takes one of them off: up to 90 ms. Not by
/// itself: on a processor with 16 threads no frame was faster, and two runs of three had some 200 MiB more on the card. (From tequila-3070, `native/crates/tequila-pc/src/engine/placement.rs`; GPL-3.0-or-later.)
pub(crate) fn waited_for() {
    if std::env::var("LARP_LOADERS_FIRST").map_or(true, |v| v.trim() != "1") {
        return;
    }
    // SAFETY: the calling thread's own.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
}

extern "system" fn priority(thread: HANDLE, wish: i32) -> i32 {
    static PROCESSORS: OnceLock<usize> = OnceLock::new();
    let processors = *PROCESSORS.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    // SAFETY: the engine's thread.
    unsafe {
        let key = keys_up() && keys().contains(&GetThreadId(thread));
        SetThreadPriority(thread, at_most(if key { wish.max(THREAD_PRIORITY_ABOVE_NORMAL) } else { wish }, processors))
    }
}

/// (Windows lifts a thread that was just woken a little. The console's games do without.)
extern "system" fn boost(_process: HANDLE, _off: i32) -> i32 {
    1
}

/// The thread stays where Windows puts it.
extern "system" fn place(thread: HANDLE, _wish: *const GROUP_AFFINITY, before: *mut GROUP_AFFINITY) -> i32 {
    // SAFETY: the engine's thread, and its room for the answer.
    if before.is_null() { 1 } else { unsafe { GetThreadGroupAffinity(thread, before) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control() -> u32 {
        let mut control = 0u32;
        // SAFETY: as above.
        unsafe { std::arch::asm!("stmxcsr [{}]", in(reg) &raw mut control, options(nostack)) };
        control & 0x8040
    }

    #[test]
    fn a_thread_of_the_games_begins_with_its_arithmetic() {
        unsafe extern "system" fn routine(own: *mut c_void) -> u32 {
            // SAFETY: the test's own number.
            unsafe { own.cast::<u32>().write(control()) };
            41
        }
        let mut seen = 0u32;
        // SAFETY: a thread that is waited for.
        unsafe {
            let thread = create(std::ptr::null(), 0, Some(routine), (&raw mut seen).cast(), 0, std::ptr::null_mut());
            assert!(!thread.is_null());
            WaitForSingleObject(thread, INFINITE);
            let mut code = 0;
            assert!(GetExitCodeThread(thread, &mut code) != 0 && code == 41);
        }
        assert_eq!((seen, control()), (0x8040, 0));
    }

    #[test]
    fn the_key_threads_are_known_by_what_they_are_for() {
        const BASE: usize = 0x1_4000_0000;
        let is = |begins: usize, what: usize| {
            let own = [BASE + what, 0];
            // SAFETY: a block of the test's.
            unsafe { is_key(BASE, BASE + begins, own.as_ptr() as usize) }
        };
        assert!([0x23C_EFB0, 0x43C_4140, 0x259_2C40].iter().all(|&what| is(0x221_5EA0, what)));
        assert!(!is(0x221_5EA0, 0x221_C1F0) && !is(0x1234, 0x23C_EFB0));
        // SAFETY: neither is read.
        assert!(unsafe { !is_key(BASE, BASE + 0x221_5EA0, 0) && !is_key(0, 0x221_5EA0, 0) });
    }

    #[test]
    fn few_processors_hold_priorities_down() {
        let all = [-15, -1, 0, 1, 2, 15];
        assert_eq!(all.map(|wish| at_most(wish, 8)), [-15, -1, 0, 1, 1, 15]);
        assert_eq!(all.map(|wish| at_most(wish, 16)), all);
    }

    #[test]
    fn places_are_asked_for_and_not_taken() {
        // SAFETY: this thread, and room for the answer.
        unsafe {
            let (mut now, mut before): (GROUP_AFFINITY, GROUP_AFFINITY) = (std::mem::zeroed(), std::mem::zeroed());
            let wish = GROUP_AFFINITY { Mask: 1, Group: 0, Reserved: [0; 3] };
            assert_eq!(place(GetCurrentThread(), &wish, &mut before), 1);
            assert!(GetThreadGroupAffinity(GetCurrentThread(), &mut now) != 0);
            assert!(before.Mask == now.Mask && now.Mask.count_ones() > 1);
        }
    }
}
