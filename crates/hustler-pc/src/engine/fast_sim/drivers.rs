//! What moves vehicles and other things along: far ones take their turn. Whoever is left out in a frame keeps its times, so its next step is as long as
//! all it missed.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use super::{Call, Code, distance_squared, function, global, known, owner, periods, place, player, pool, read, scaled, step};

/// Metres, and with the thing's own size (at the most [`LARGEST`]) added.
const EVERY: f32 = 15.0;
const CLOSE: f32 = 25.0;
const LARGEST: f32 = 40.0;
const STOPPED: f32 = 0.25;
/// Seen within so many milliseconds.
const LOOKED: u32 = 500;
const MOST: usize = 512;
const FORCED: u32 = 0x8;
const SLICEABLE: u32 = 0x4;
const SLICED: u32 = 0x10;
const LEAVING: u32 = 0x7FFE;
/// Its times.
const KEPT: [usize; 4] = [0x6C, 0x74, 0x84, 0x88];

const DRIVERS: usize = 0xA21_B6A0;
const GAME_CLOCK: usize = 0xABB_EF40;
const PASS: usize = 0x103_2AF0;

#[derive(Clone, Copy)]
struct Held {
    driver: *mut u8,
    kept: [u32; 4],
}

static COUNTED: AtomicU32 = AtomicU32::new(0);

/// One in so many frames. `apart`: the square of the distance to the player.
pub(super) fn one_in(every: [u8; 2], apart: f32, size: f32, looked: bool, moves: bool, sliceable: bool) -> u32 {
    let size = size.clamp(0.0, LARGEST);
    let within = |metres: f32| apart < (metres + size) * (metres + size);
    if within(EVERY) {
        1
    } else if looked && within(CLOSE) {
        u32::from(every[0].div_ceil(2))
    } else {
        u32::from(every[usize::from(sliceable && !(looked && moves))])
    }
}

/// # Safety
/// `driver` and `player` are the engine's.
unsafe fn period(driver: *const u8, player: *const u8, every: [u8; 2], now: u32) -> u32 {
    // SAFETY: by contract.
    unsafe {
        let looked = read::<u8>(driver, 0x62) != 0 || now.wrapping_sub(read(driver, 0x8C)) < LOOKED;
        let (moves, sliceable) = (read::<f32>(driver, 0x64) >= STOPPED, read::<u32>(driver, 0x28) & SLICEABLE != 0);
        one_in(every, distance_squared(owner(driver), player), read(driver, 0x4C), looked, moves, sliceable)
    }
}

/// In the place of the pass that says who is updated in this frame and by how much.
unsafe extern "system" fn choose() {
    let frame = COUNTED.fetch_add(1, Relaxed);
    let mut held = [const { std::mem::MaybeUninit::<Held>::uninit() }; MOST];
    let mut count = 0;
    // SAFETY: called as the engine's own; the first `count` of `held` are written.
    unsafe {
        let (player, now, step) = (player(), global::<u32>(GAME_CLOCK), step());
        if !player.is_null() && step > 0.0 {
            let every = periods(step);
            let step = scaled(step);
            pool::each(DRIVERS, |slot, driver| {
                let entity = owner(driver);
                if entity.is_null()
                    || read::<u32>(entity, 0xA4) & 0xFFFE == LEAVING
                    || read::<u8>(driver, 0x63) != 0
                    || read::<u32>(driver, 0x28) & SLICED != 0
                    || read::<u32>(driver, 0x10) & FORCED != 0
                    || count == MOST
                {
                    return;
                }
                let period = period(driver, player, every, now);
                let waited = read::<f32>(driver, 0x68);
                if frame.wrapping_add(slot) % period == 0 || waited >= (period as f32 + 1.25) * step {
                    return;
                }
                held[count].write(Held { driver, kept: KEPT.map(|offset| read(driver, offset)) });
                count += 1;
            });
        }
        function::<unsafe extern "system" fn()>(PASS)();
        for held in &held[..count] {
            let Held { driver, kept } = held.assume_init_read();
            driver.add(0x60).write(0);
            for (offset, value) in KEPT.into_iter().zip(kept) {
                driver.add(offset).cast::<u32>().write_unaligned(value);
            }
        }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "far traffic";
    let code = [
        Code(PASS, 0x103_2B03, "49139f588122c974ea2e30610924be2eddc4bc8a4b7e97ec6b9928b0d50ca035"),
        Code(0x103_2B10, 0x103_3245, "72c3218feb0a63736e4b2cf6a6cf618062c4679a5afade03222a3158b3783e9e"),
        Code(0x2E2_A700, 0x2E2_AA04, "ae99f5a0d8ff01bc376210b5eabc078e4902a55f8c05a9ecb95c5f7d4ac1b55a"),
        Code(0x55C_5EF0, 0x55C_5F1E, "75fdd6784e99c87a54d6d4169dce7ca6234814a0f11f73ff868dab777f5d54e6"),
        Code(0x55C_5F20, 0x55C_5F2F, "721f61815ce6b97abee1bcf0654797a1feec16ac721f95b778c61d3a4214e91b"),
    ];
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &[Call { at: 0x2E2_7BE4, to: PASS, with: choose as *const () as usize }])? }));
    Ok(())
}
