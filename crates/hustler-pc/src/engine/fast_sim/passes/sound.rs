//! The sound is brought up to date in turns. It gets a clock of its own, so that a step of it is as long as all the frames since the last one: the
//! places in the engine's sound that read the game's clocks read that one instead. While a mission's sound begins or plays, it comes in every frame.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::{AcqRel, Acquire, Relaxed, Release}};

use super::super::{Call, Code, FRAME, GAME_STEP, TURN as GAME_TURN, base, function, global, known, place};
use super::Turn;

static PACE: Turn = Turn::new(1);

const GAME_CLOCK: usize = 0xABB_EF40;
const GAME_MILLISECONDS: usize = 0xABB_EF50;
const GAME_RATE: usize = 0xABB_EF54;
const UNPAUSED_STEP: usize = 0xA94_3794;

// Three lists of the sounds missions ask for.
const SOUNDS: usize = 0xAA4_E820;
const SOUND_SIZE: usize = 0xA0;
const SOUND_COUNT: usize = 100;
const SOUND_NAME: usize = 0x10;
const SOUND_ASKED: usize = 0x89;
const SOUND_ASKED_AT: usize = 0x90;
/// Milliseconds.
const SOUND_STARTS_WITHIN: u32 = 1000;
const SET_SOUNDS: usize = 0xAA5_2808;
const SET_SOUND_SIZE: usize = 0x80;
const SET_SOUND_COUNT: usize = 16;
const SET_SOUND_VOICE: usize = 0x28;
const SET_SOUND_ASKED: usize = 0x79;
const SET_SOUND_STOPPED: usize = 0x7B;
const ITEMS: usize = 0xAA5_3888;
const ITEM_SIZE: usize = 0x60;
const ITEM_COUNT: usize = 32;
const ITEM_ASKED: std::ops::RangeInclusive<usize> = 0x31..=0x36;
const ITEM_ACTIVE: usize = 0x38;
const ITEM_ASSET: usize = 0x18;
const ASSET_KIND: usize = 0x28;
/// It makes no sound of its own.
const ASSET_MIX: u32 = 6;

const START: usize = 0x274_1FE0;
const DIRECT: usize = 0x242_FBF0;
const STATE: usize = 0x53E_BEA0;
const PLAYING: usize = 0x586_25C0;
/// What says that a part of the pass is done.
const SIGNALS: [usize; 3] = [0x54_7B00, 0x274_2050, 0x67_EC50];

/// The sound's clock, near the program: numbers as the game's own have them.
#[repr(C)]
#[derive(Default)]
struct Clock {
    step: AtomicU32,
    milliseconds: AtomicU32,
    rate: AtomicU32,
    unpaused: AtomicU32,
    turn: AtomicU32,
    /// How much longer the step was than the frame's (seconds), until [`state`] has added it.
    missed: AtomicU32,
}

const STEP: usize = std::mem::offset_of!(Clock, step);
const MILLISECONDS: usize = std::mem::offset_of!(Clock, milliseconds);
const RATE: usize = std::mem::offset_of!(Clock, rate);
const UNPAUSED: usize = std::mem::offset_of!(Clock, unpaused);
const TURN: usize = std::mem::offset_of!(Clock, turn);

static CLOCK: AtomicUsize = AtomicUsize::new(0);
/// The engine's sound reads it.
static READ: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(true);
/// What went by since the last turn: the step, the unpaused step, milliseconds.
static OWED: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];

/// # Safety
/// [`install`] has made it.
unsafe fn clock() -> &'static Clock {
    // SAFETY: by contract; it stays.
    unsafe { &*(CLOCK.load(Relaxed) as *const Clock) }
}

fn owe(step: f32, unpaused: f32, milliseconds: u32) {
    let add = |owed: &AtomicU32, more: f32| owed.store((f32::from_bits(owed.load(Relaxed)) + more).to_bits(), Relaxed);
    add(&OWED[0], step);
    add(&OWED[1], unpaused);
    OWED[2].fetch_add(milliseconds, Relaxed);
}

/// `now`, `rate`: the frame's own.
fn pay(clock: &Clock, now: f32, rate: f32) {
    let [step, unpaused, milliseconds] = std::array::from_fn(|i| OWED[i].swap(0, Relaxed));
    let whole = f32::from_bits(step);
    let rate = if whole > 0.0 { 1.0 / whole } else { rate };
    clock.step.store(step, Relaxed);
    clock.milliseconds.store(milliseconds, Relaxed);
    clock.rate.store(rate.to_bits(), Relaxed);
    clock.unpaused.store(unpaused, Relaxed);
    clock.turn.fetch_add(1, Relaxed);
    clock.missed.store((whole - now).max(0.0).to_bits(), Release);
}

/// # Safety
/// The program at [`base`] runs.
unsafe fn a_frame_went_by() {
    // SAFETY: by contract.
    unsafe { owe(global(GAME_STEP), global(UNPAUSED_STEP), global(GAME_MILLISECONDS)) };
}

/// # Safety
/// The program at [`base`] runs.
unsafe fn catch_up() {
    // SAFETY: by contract.
    unsafe { pay(clock(), global(GAME_STEP), global(GAME_RATE)) };
}

/// Whether a mission's sound begins, plays or ends.
///
/// # Safety
/// The program at [`base`] runs.
unsafe fn mission_sounds() -> bool {
    // SAFETY: by contract.
    unsafe {
        let now: u32 = global(GAME_CLOCK);
        let set = |at| global::<u8>(at) == 1;
        let playing: unsafe extern "system" fn(*const u8) -> u8 = function(PLAYING);
        let banked = |n: usize| {
            let sound = SOUNDS + n * SOUND_SIZE;
            let asked_at: u32 = global(sound + SOUND_ASKED_AT);
            global::<u32>(sound + SOUND_NAME) != 0
                && (set(sound + SOUND_ASKED)
                    || asked_at != 0 && now.wrapping_sub(asked_at) < SOUND_STARTS_WITHIN
                    || playing((base() + sound) as *const u8) != 0)
        };
        let of_a_set = |n: usize| {
            let sound = SET_SOUNDS + n * SET_SOUND_SIZE;
            global::<usize>(sound + SET_SOUND_VOICE) != 0 || set(sound + SET_SOUND_ASKED) || set(sound + SET_SOUND_STOPPED)
        };
        let item = |n: usize| {
            let item = ITEMS + n * ITEM_SIZE;
            let sounds = || {
                let asset: *const u8 = global(item + ITEM_ASSET);
                !asset.is_null() && asset.add(ASSET_KIND).cast::<u32>().read_volatile() != ASSET_MIX
            };
            ITEM_ASKED.into_iter().any(|asked| set(item + asked)) || set(item + ITEM_ACTIVE) && sounds()
        };
        (0..SOUND_COUNT).any(banked) || (0..SET_SOUND_COUNT).any(of_a_set) || (0..ITEM_COUNT).any(item)
    }
}

unsafe extern "system" fn start() {
    // SAFETY: called as the engine's own.
    unsafe {
        a_frame_went_by();
        let runs = PACE.due() | (global::<f32>(GAME_STEP) <= 0.0) || !READ.load(Relaxed) || mission_sounds();
        RUNNING.store(runs, Release);
        if runs {
            catch_up();
            function::<unsafe extern "system" fn()>(START)();
        }
    }
}

unsafe extern "system" fn direct(whole: u32) {
    // SAFETY: called as the engine's own.
    unsafe {
        a_frame_went_by();
        catch_up();
        function::<unsafe extern "system" fn(u32)>(DIRECT)(whole);
    }
}

unsafe extern "system" fn signal<const S: usize>(pass: *mut u8) {
    if RUNNING.load(Acquire) {
        // SAFETY: called as the engine's own.
        unsafe { function::<unsafe extern "system" fn(*mut u8)>(SIGNALS[S])(pass) };
    }
}

unsafe extern "system" fn state(machine: *mut f32) {
    // SAFETY: called as the engine's own; both are times it adds a frame's step to.
    unsafe {
        let missed = f32::from_bits(clock().missed.swap(0, AcqRel));
        for time in [machine.add(2), machine.add(3)] {
            time.write_unaligned(time.read_unaligned() + missed);
        }
        function::<unsafe extern "system" fn(*mut f32)>(STATE)(machine);
    }
}

/// A clock of the game's, ours for it, and the displacements in the engine's sound that name it (each at the end of its instruction).
type Reads = (usize, usize, &'static [u32]);
const READS: [Reads; 6] = [
    (
        GAME_STEP,
        STEP,
        &[
            0x21_9C01, 0x31_D5F4, 0x35_8EFC, 0x35_AE8A, 0x36_22DE, 0x5D_B73C, 0x60_5E25, 0x60_61BC, 0x60_6356, 0x60_6804, 0x63_6943, 0x63_6995, 0x63_69E7,
            0x63_6A39, 0x63_6AC5, 0x63_6AF9, 0x63_6B31, 0x63_6B69, 0x6B_A2EE, 0x9A_DE5A, 0xAC_6206, 0xAC_62B5, 0xAC_6447, 0xB4_3ACD, 0xBF_10A5, 0xD8_7ED1,
            0xE4_460E, 0xE4_4673, 0xE4_47B6, 0xF2_5DDA, 0x105_030E, 0x105_0475, 0x115_896F, 0x11D_3E5E, 0x243_4D81, 0x243_54B0, 0x243_54F5, 0x243_7336,
            0x243_7574, 0x43E_0085, 0x43E_034A, 0x487_7378, 0x4F1_A564, 0x4F1_A62D, 0x4F1_A71C, 0x51D_4694, 0x524_BD33, 0x524_BD7A, 0x527_BB33, 0x52C_BB7F,
            0x55A_BFB9, 0x55A_BFE8, 0x55A_C02D,
        ],
    ),
    (
        GAME_MILLISECONDS,
        MILLISECONDS,
        &[
            0x35_BC6D, 0x4C_B588, 0x6B_A0F4, 0xAC_6040, 0xAD_936D, 0xAD_940D, 0xAD_94AE, 0xAD_94DB, 0x11D_3FEF, 0x52C_BBB1, 0x546_AE39, 0x54C_28C0,
        ],
    ),
    (GAME_RATE, RATE, &[0x63_5D1C, 0xB4_2A61, 0x212_1E86, 0x506_ACE4]),
    (UNPAUSED_STEP, UNPAUSED, &[0xAD_85B5]),
    (GAME_TURN, TURN, &[0x31_8345, 0xC9_D225, 0x486_F4E5, 0x51D_4889]),
    (FRAME, TURN, &[0x540_4812, 0x540_4D41]),
];
/// The same with four more bytes of the instruction behind it.
const HALF_MINUTE: (usize, usize) = (FRAME, 0x484_EE86);

/// What has to stand at each of those places for our clock; none: one of them is another.
///
/// # Safety
/// The program is mapped at [`base`].
unsafe fn own_clock(clock: usize) -> Option<Vec<(usize, [u8; 4], [u8; 4])>> {
    let aim = |read: usize, after: usize, from: usize, to: usize| {
        let at = base() + read;
        // SAFETY: by contract.
        let now = unsafe { (at as *const [u8; 4]).read_unaligned() };
        let end = at + 4 + after;
        let to = i32::try_from(to as i64 - end as i64).ok()?;
        (end.wrapping_add_signed(i32::from_le_bytes(now) as isize) == base() + from).then(|| (at, now, to.to_le_bytes()))
    };
    let mut all: Vec<_> = READS
        .iter()
        .flat_map(|&(from, field, reads)| reads.iter().map(move |&read| aim(read as usize, 0, from, clock + field)))
        .collect::<Option<_>>()?;
    all.push(aim(HALF_MINUTE.1, 4, HALF_MINUTE.0, clock + TURN)?);
    Some(all)
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "sound";
    let code = [
        Code(0x6E_3BA0, 0x6E_3BE5, "3e88149c85a432fbc8502ac45d8898474478d048441d83455a1e107824fb29f0"),
        Code(START, 0x274_2007, "2286b0773bf046cc9c48c7400df54994f1a9e4c16c44e35506ab7a9f1c263143"),
        Code(0x274_2010, 0x274_2036, "4cf4408479dcbf1068ff160fed4b4c1b9a9457665377ce97f7bf0f5cc20b93d0"),
        Code(0x47_BAC0, 0x47_BAEC, "4cb17cc004adb9590e5b9b4a8a1599ba4affff910ef4795992e5d1571a9e1a81"),
        Code(SIGNALS[0], 0x54_7B15, "d168197ca1cb38dbff9f9baefd865dc656f8e7edc436d67b407a94a9c5d3f92b"),
        Code(SIGNALS[2], 0x67_EC7A, "77a3b919e67859f7f7e125b4039c44004d18b16588467d2c93b425f3142a2a7f"),
        Code(SIGNALS[1], 0x274_2066, "5bfca02b5fdb3be3c7195b7a06cfedd86f767e8e216ad4b0ca863efb7dbbac15"),
        Code(PLAYING, 0x586_261F, "2c2cc43569bfd7187213a2761cf171309e3ade9ee091b1bad35d250381a41e4a"),
    ];
    let calls = [
        Call { at: 0x21D_0444, to: START, with: start as *const () as usize },
        Call { at: 0x1D2_9081, to: DIRECT, with: direct as *const () as usize },
        Call { at: 0xB4_3DDC, to: STATE, with: state as *const () as usize },
        Call { at: 0x54_7AEB, to: SIGNALS[0], with: signal::<0> as *const () as usize },
        Call { at: 0x3D7_70EB, to: SIGNALS[1], with: signal::<1> as *const () as usize },
        Call { at: 0x67_EC3B, to: SIGNALS[2], with: signal::<2> as *const () as usize },
    ];
    let own = |why: &str| tracing::warn!("faster simulation: {WHAT} stays the engine's own: {why}");
    // SAFETY: the caller's.
    unsafe {
        if !known(WHAT, &code) {
            all.push((WHAT, false));
            return Ok(());
        }
        let clock = match larp_loader::near_data(base(), size_of::<Clock>()) {
            Ok(clock) => clock,
            Err(why) => {
                own(&why.to_string());
                all.push((WHAT, false));
                return Ok(());
            }
        };
        (clock as *mut Clock).write(Clock::default());
        let Some(reads) = own_clock(clock) else {
            own("it reads the time at other places");
            all.push((WHAT, false));
            return Ok(());
        };
        CLOCK.store(clock, Relaxed);
        if !place(WHAT, &calls)? {
            all.push((WHAT, false));
            return Ok(());
        }
        // (Without all of these it comes in every frame, as it always did.)
        for (n, (at, was, new)) in reads.iter().enumerate() {
            let Err(why) = larp_loader::patch(*at, was, new) else { continue };
            for (at, was, new) in &reads[..n] {
                larp_loader::patch(*at, new, was).map_err(|e| format!("the engine: faster simulation, the sound's clock at {at:#x} is half changed: {e}"))?;
            }
            own(&why.to_string());
            all.push((WHAT, false));
            return Ok(());
        }
    }
    READ.store(true, Relaxed);
    all.push((WHAT, true));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_of_the_sound_is_as_long_as_all_it_missed() {
        let clock = Clock::default();
        let float = |of: &AtomicU32| f32::from_bits(of.load(Relaxed));
        // Four frames of 120 FPS while the game runs at half its speed.
        (0..4).for_each(|_| owe(1.0 / 240.0, 1.0 / 120.0, 4));
        pay(&clock, 1.0 / 240.0, 240.0);
        assert!((float(&clock.step) - 1.0 / 60.0).abs() < 1e-6 && (float(&clock.unpaused) - 1.0 / 30.0).abs() < 1e-6);
        assert!((float(&clock.rate) - 60.0).abs() < 1e-3 && (float(&clock.missed) - 3.0 / 240.0).abs() < 1e-6);
        assert_eq!((clock.milliseconds.load(Relaxed), clock.turn.load(Relaxed)), (16, 1));
        // A pause: no step, and the rate stays the game's.
        owe(0.0, 0.01, 0);
        pay(&clock, 0.0, 77.0);
        assert_eq!((float(&clock.step), float(&clock.rate), float(&clock.missed), clock.turn.load(Relaxed)), (0.0, 77.0, 0.0, 2));
    }
}
