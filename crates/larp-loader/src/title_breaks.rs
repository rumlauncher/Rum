//! Two places of the Series X 1.0.2.1 title that stop the game (`int3`) although it can go on. `LARP_TITLE_BREAKS=0` leaves them.
//! Both are ported from `paales/Darner` (trustno1-coder, GPL-3.0-or-later), the first by way of Vodka Continued 1.1.3 (Sanjxz).
//!
//! 1. `94172d25ee`: a thread asks a frame pool (`+0x31ee0`) for memory before the title's own set-up has written the pool's word. The wait for
//!    that word was what the title left out.
//! 2. `973d06ffa8`: after three or more slow frames that none of its jobs explains, the title's watch over standing frames breaks for a debugger,
//!    and jumps to its normal return.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::EXCEPTION_BREAKPOINT;
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

use crate::parachute_guard::{TITLE_HASH, read};

/// The break of "no room", and the read of a pool's word: `lea rax, [states]; mov r14, [rax + r12 * 8]`.
const POOL_BREAK: (usize, [u8; 5]) = (0x31f50, [0xcc, 0x48, 0x89, 0xe9, 0xe8]);
const POOL_READ: (usize, [u8; 11]) = (0x31ee0, [0x48, 0x8d, 0x05, 0x59, 0xc4, 0x77, 0x07, 0x4e, 0x8b, 0x34, 0xe0]);
/// Where the function goes on with the word in `r14`, behind the test of its flag; and the six pools' words.
const POOL_GOES_ON: usize = 0x31ef4;
const POOL_STATES: usize = 0x77a_e340;
const POOLS: u64 = 6;
const POOL_WAIT: Duration = Duration::from_secs(10);
/// `int3; jmp short`.
const SLOW_FRAMES: (usize, [u8; 2]) = (0x227_9daa, [0xcc, 0xeb]);

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);

/// Call before the title's code runs, with its original hash and mapped base.
pub fn enable_title_breaks(hash: &str, base: usize) -> bool {
    let on = hash == TITLE_HASH && at(base, POOL_BREAK) && at(base, POOL_READ) && at(base, SLOW_FRAMES);
    TITLE_BASE.store(if on { base } else { 0 }, Ordering::Relaxed);
    on
}

fn at<const N: usize>(base: usize, (offset, code): (usize, [u8; N])) -> bool {
    base != 0 && base.checked_add(offset).and_then(read) == Some(code)
}

pub(crate) fn recover(fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let base = TITLE_BASE.load(Ordering::Relaxed);
    base != 0 && fault.ExceptionCode == EXCEPTION_BREAKPOINT && recover_for(base, fault.ExceptionAddress as usize, ctx, POOL_WAIT)
}

fn recover_for(base: usize, address: usize, ctx: &mut CONTEXT, most: Duration) -> bool {
    static TOLD: AtomicU32 = AtomicU32::new(0);
    let told = || TOLD.fetch_add(1, Ordering::Relaxed) < 16;
    if address == base + SLOW_FRAMES.0 && at(base, SLOW_FRAMES) {
        ctx.Rip = address as u64 + 1;
        if told() {
            tracing::warn!("the title stopped over slow frames, as for a debugger: it goes on");
        }
        return true;
    }
    // (A word that was read as written is a pool with no room: the title's own matter.)
    if address != base + POOL_BREAK.0 || ctx.R14 != 0 || ctx.R12 >= POOLS || !at(base, POOL_BREAK) || !at(base, POOL_READ) {
        return false;
    }
    let (word, began) = (base + POOL_STATES + ctx.R12 as usize * 8, Instant::now());
    let state = loop {
        match read(word).map(u64::from_le_bytes) {
            Some(0) if began.elapsed() < most => std::thread::sleep(Duration::from_millis(1)),
            Some(0) | None => {
                tracing::warn!(pool = ctx.R12, "the title asked a frame pool that was never set up: its stop stands");
                return false;
            }
            Some(state) => break state,
        }
    };
    if told() {
        let waited_ms = began.elapsed().as_millis() as u64;
        tracing::warn!(pool = ctx.R12, waited_ms, "the title asked a frame pool before it was set up: waited, and it goes on");
    }
    (ctx.R14, ctx.Rip) = (state, (base + POOL_GOES_ON) as u64);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title's image as far as these places go, for reads alone; its pages are there only where something is written.
    struct Image(usize);
    impl Image {
        fn new() -> Image {
            use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};
            // SAFETY: a fresh region of our own, of the image's size, whose pages cost nothing until they are touched.
            let base = unsafe { VirtualAlloc(std::ptr::null(), POOL_STATES + 0x1000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
            assert_ne!(base, 0);
            let image = Image(base);
            image.write(POOL_BREAK.0, &POOL_BREAK.1);
            image.write(POOL_READ.0, &POOL_READ.1);
            image.write(SLOW_FRAMES.0, &SLOW_FRAMES.1);
            image
        }
        fn write(&self, offset: usize, bytes: &[u8]) {
            // SAFETY: inside the region.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (self.0 + offset) as *mut u8, bytes.len()) };
        }
    }
    impl Drop for Image {
        fn drop(&mut self) {
            use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFree};
            // SAFETY: the region of `new`, whole.
            unsafe { VirtualFree(self.0 as *mut _, 0, MEM_RELEASE) };
        }
    }

    fn context(pool: u64, word: u64) -> CONTEXT {
        // SAFETY: plain numbers.
        let mut ctx: CONTEXT = unsafe { std::mem::zeroed() };
        (ctx.R12, ctx.R14, ctx.Rip) = (pool, word, 7);
        ctx
    }

    #[test]
    fn a_pool_asked_too_early_waits_for_its_word() {
        let image = Image::new();
        let (base, short) = (image.0, Duration::from_millis(5));
        let asked = base + POOL_BREAK.0;
        // Never set up; with no room; no pool; elsewhere: the stop stands.
        for (pool, word, address) in [(1, 0, asked), (1, 9, asked), (6, 0, asked), (1, 0, asked + 1)] {
            let mut ctx = context(pool, word);
            assert!(!recover_for(base, address, &mut ctx, short));
            assert_eq!((ctx.R14, ctx.Rip), (word, 7));
        }
        let mut ctx = context(1, 0);
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(20));
                image.write(POOL_STATES + 8, &0x4000_0000_0000_0001u64.to_le_bytes());
            });
            assert!(recover_for(base, asked, &mut ctx, Duration::from_secs(5)));
        });
        assert_eq!((ctx.R14, ctx.Rip), (0x4000_0000_0000_0001, (base + POOL_GOES_ON) as u64));
        // The place it goes on at is behind the read and the test, in the same function; and the word read is the one waited for.
        assert_eq!(POOL_GOES_ON, POOL_READ.0 + POOL_READ.1.len() + 9);
        assert_eq!(POOL_STATES, POOL_READ.0 + 7 + i32::from_le_bytes(POOL_READ.1[3..7].try_into().unwrap()) as usize);
    }

    #[test]
    fn the_stop_over_slow_frames_is_passed_and_only_in_that_image() {
        let image = Image::new();
        let (base, mut ctx) = (image.0, context(0, 0));
        assert!(recover_for(base, base + SLOW_FRAMES.0, &mut ctx, Duration::ZERO));
        assert_eq!(ctx.Rip, (base + SLOW_FRAMES.0 + 1) as u64);
        assert!(!enable_title_breaks("other image", base) && !enable_title_breaks(TITLE_HASH, 0));
        image.write(SLOW_FRAMES.0, &[0x90]);
        assert!(!recover_for(base, base + SLOW_FRAMES.0, &mut ctx, Duration::ZERO) && !enable_title_breaks(TITLE_HASH, base));
    }
}
