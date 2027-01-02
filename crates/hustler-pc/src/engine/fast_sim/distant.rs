//! Poses of far vehicles, and the materials of far things, take turns: 30 times a second from 60 metres on, 15 from 120 on, farther away with a narrow view.
use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use super::seen::Seen;
use super::{Call, Code, REAL_STEP, TURN, base, camera, distance_squared, function, global, known, owner, place, read, view, zoom};

const AWAY: f32 = 60.0;
pub(super) const FAR_AWAY: f32 = 120.0;
const HERTZ: [f32; 2] = [30.0, 15.0];
/// In frames.
const LONGEST: f32 = 6.0;
/// The views of a frame, a bit for each.
const VIEWS: [usize; 6] = [0x8FD_C4E0, 0x8FD_C4E8, 0x98E_6410, 0x98E_6418, 0x98E_6420, 0x98E_6428];

const POSE: usize = 0x4EC_8C90;
const MATERIALS: usize = 0x4E6_6D30;
const MATERIAL: usize = 0x4E6_6E10;
/// The kind of material state that is read farthest.
const LIT: usize = 0x650_0C90;

static VEHICLES: Recent<{ 1 << 11 }> = Recent::new();
static MODELS: Recent<{ 1 << 15 }> = Recent::new();

/// When each had its last turn: a mark of whose it is, and the frame's number in the low byte. Two with the same place take it from one another and are
/// updated more often than they need.
struct Recent<const N: usize>([AtomicU32; N]);

struct Slot<'a> {
    held: &'a AtomicU32,
    tag: u32,
    seed: u8,
}

impl Slot<'_> {
    fn turn(&self) -> Option<u8> {
        let held = self.held.load(Relaxed);
        ((held ^ self.tag) >> 8 == 0).then_some(held as u8)
    }
}

impl<const N: usize> Recent<N> {
    const fn new() -> Self {
        assert!(N.is_power_of_two() && N <= 1 << 16);
        Self([const { AtomicU32::new(0) }; N])
    }

    fn slot(&self, at: *const u8, salt: usize) -> Slot<'_> {
        let mixed = ((at.addr() ^ salt.rotate_left(24)) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mixed = (mixed ^ mixed >> 32).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        Slot { held: &self.0[at.addr() >> 7 & (N - 1)], tag: ((mixed >> 32) as u32 | 1 << 31) & !0xFF, seed: (mixed >> 24) as u8 }
    }
}

struct Turn {
    now: u8,
    beyond: [f32; 2],
    periods: [u8; 2],
}

impl Turn {
    /// None: everything at the full rate.
    fn of(now: u8, step: f32, view: f32) -> Option<Self> {
        if !(0.002..=0.1).contains(&step) || !(1.0..179.0).contains(&view) {
            return None;
        }
        Some(Self {
            now,
            beyond: [AWAY, FAR_AWAY].map(|apart| apart * zoom(view)),
            periods: HERTZ.map(|hertz| (1.0 / (hertz * step)).round().clamp(1.0, LONGEST) as u8),
        })
    }

    /// # Safety
    /// The program at [`base`] runs.
    unsafe fn begin() -> Option<Self> {
        // SAFETY: by contract.
        unsafe { Self::of(global::<u32>(TURN) as u8, global(REAL_STEP), view()) }
    }

    fn period(&self, apart: f32) -> u8 {
        if apart > self.beyond[1] {
            self.periods[1]
        } else if apart > self.beyond[0] {
            self.periods[0]
        } else {
            1
        }
    }

    fn waits(&self, slot: &Slot<'_>, apart: f32) -> bool {
        let period = self.period(apart);
        period > 1 && slot.turn().is_some_and(|turn| self.now.wrapping_sub(turn) < period)
    }

    /// It has its turn now. `listed`: how far the list has it, by which it is asked the next time.
    fn ran(&self, slot: &Slot<'_>, listed: f32, apart: f32) {
        let [longest, period] = [listed, apart].map(|apart| self.period(apart));
        if longest == 1 {
            return;
        }
        if period == 1 {
            if slot.turn().is_some() {
                slot.held.store(0, Relaxed);
            }
            return;
        }
        let known = slot.turn().is_some_and(|turn| self.now.wrapping_sub(turn) < 2 * longest);
        let early = longest.saturating_sub(period) + if known { 0 } else { slot.seed % period };
        slot.held.store(slot.tag | u32::from(self.now.wrapping_sub(early)), Relaxed);
    }
}

unsafe extern "system" fn pose(part: *mut u8) {
    // SAFETY: called as the engine's own.
    unsafe {
        let entity = owner(part);
        if !entity.is_null() && let Some(turn) = Turn::begin() {
            let slot = VEHICLES.slot(part, read(entity, 0x28));
            let apart = distance_squared(entity, camera()).sqrt();
            if turn.waits(&slot, apart) {
                return;
            }
            turn.ran(&slot, apart, apart);
        }
        function::<unsafe extern "system" fn(*mut u8)>(POSE)(part);
    }
}

fn fetch(at: *const u8) {
    // SAFETY: a hint for the cache, whatever is there.
    unsafe { _mm_prefetch::<_MM_HINT_T0>(at.cast()) };
}

/// What the materials of these will read (each a model and its thing), all at once and before it is needed.
///
/// # Safety
/// They are the engine's.
unsafe fn warm(models: &[(*const u8, *const u8)]) {
    const STATES: usize = 128;
    let mut states = [(ptr::null::<u8>(), ptr::null::<u8>()); STATES];
    // SAFETY: by contract: how many states a model has, which of them are used, and where they are.
    unsafe {
        let used = |model: *const u8| read::<u32>(model, 0x10) >> 22 & ((1 << read::<u32>(model, 4).min(9)) - 1);
        models.iter().for_each(|&(model, _)| fetch(model));
        models.iter().filter(|(model, _)| used(*model) != 0).for_each(|&(model, _)| fetch(read(model, 8)));
        let mut left = 0;
        for &(model, entity) in models {
            let mut used = used(model);
            while used != 0 && left < STATES {
                let state: *const u8 = read(read::<*const u8>(model, 8), used.trailing_zeros() as usize * 8);
                used &= used - 1;
                if !state.is_null() {
                    fetch(state);
                    states[left] = (entity, state);
                    left += 1;
                }
            }
        }
        for &(entity, state) in &states[..left] {
            if read::<usize>(state, 0) == base() + LIT {
                fetch(state.wrapping_add(0x54));
                fetch(state.wrapping_add(0x70));
                fetch(read::<*const u8>(entity, 0x20).wrapping_add(0x5C));
            }
        }
    }
}

/// # Safety
/// At most 64 of the engine's list.
unsafe fn update(turn: &Turn, seen: &[Seen], views: u64) {
    let mut due = [(ptr::null::<u8>(), 0.0f32, false); 64];
    let mut count = 0;
    for seen in seen.iter().filter(|seen| seen.shown(views)) {
        let Some(entity) = seen.entity() else { continue };
        let asked = seen.asked();
        if turn.waits(&MODELS.slot(entity, usize::from(asked)), seen.distance) {
            continue;
        }
        fetch(entity);
        fetch(entity.wrapping_add(0x40));
        due[count] = (entity, seen.distance, asked);
        count += 1;
    }
    let mut models = [(ptr::null::<u8>(), ptr::null::<u8>()); 64];
    let mut left = 0;
    // SAFETY: by contract.
    unsafe {
        let camera = camera();
        for &(entity, listed, asked) in &due[..count] {
            let slot = MODELS.slot(entity, usize::from(asked));
            let model: *const u8 = read(entity, 0x28);
            if model.is_null() || !asked && read::<u8>(entity, 0x33) & 1 == 0 {
                turn.ran(&slot, listed, listed);
                continue;
            }
            turn.ran(&slot, listed, distance_squared(entity, camera).sqrt());
            models[left] = (model.add(0x18), entity);
            left += 1;
        }
        let material: unsafe extern "system" fn(*const u8, *const u8) = function(MATERIAL);
        warm(&models[..left]);
        for &(model, entity) in &models[..left] {
            material(model, entity);
        }
    }
}

#[repr(C)]
struct Span {
    first: *const Seen,
    count: u32,
}

unsafe extern "system" fn materials(span: *const Span) {
    // SAFETY: called as the engine's own.
    unsafe {
        let Span { first, count } = span.read();
        let Some(turn) = Turn::begin().filter(|_| count != 0) else {
            return function::<unsafe extern "system" fn(*const Span)>(MATERIALS)(span);
        };
        let views = VIEWS.iter().fold(0, |views, &at| views | global::<u64>(at));
        for seen in std::slice::from_raw_parts(first, count as usize).chunks(64) {
            update(&turn, seen, views);
        }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const POSES: &str = "poses of far vehicles";
    const STATES: &str = "materials of far things";
    let poses = [
        Code(0x4EC_8BD0, 0x4EC_8C35, "751b1726fe9d4a527a44c98a33255a21e217c51c00d36bd5f5acd27a2ae426cf"),
        Code(POSE, 0x4EC_8F30, "1c0e9ccdb477ad4e066d36b10b97b1b522f242aa1d540d9d4dd94eb892c6e6a1"),
    ];
    let states = [
        Code(MATERIALS, MATERIAL, "d10333e755f7481f3fc1099619024450273d06be67031e595871ba72de2f087c"),
        Code(MATERIAL, 0x4E6_6E8E, "04b6e59982e9ad2bf81bff494524717cfb14987a8b0683d98e60065c21bf68df"),
    ];
    // SAFETY: the caller's.
    unsafe {
        all.push((POSES, known(POSES, &poses) && place(POSES, &[Call { at: 0x4EC_8C0C, to: POSE, with: pose as *const () as usize }])?));
        all.push((STATES, known(STATES, &states) && place(STATES, &[Call { at: 0x3D7_7295, to: MATERIALS, with: materials as *const () as usize }])?));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_things_take_turns_and_near_ones_do_not() {
        for (fps, periods) in [(25.0f32, [1, 2]), (30.0, [1, 2]), (60.0, [2, 4]), (120.0, [4, 6])] {
            let turn = |now| Turn::of(now, 1.0 / fps, WIDE_VIEW).unwrap();
            assert_eq!(turn(0).periods, periods, "{fps}");
            let recent: Recent<2> = Recent::new();
            let things = [0x1000usize, 0x1080].map(|at| at as *const u8);
            for (apart, period) in [(20.0, 1), (61.0, periods[0]), (121.0, periods[1])] {
                let mut gap = [0u8; 2];
                for now in 0..=255u8 {
                    for (thing, gap) in things.iter().zip(&mut gap) {
                        let slot = recent.slot(*thing, 7);
                        if turn(now).waits(&slot, apart) {
                            *gap += 1;
                            assert!(*gap < period, "{fps} fps, {apart} m");
                        } else {
                            turn(now).ran(&slot, apart, apart);
                            assert!(now < period || *gap == period - 1, "{fps} fps, {apart} m, frame {now}");
                            *gap = 0;
                        }
                    }
                }
            }
        }
    }
    const WIDE_VIEW: f32 = 60.0;

    #[test]
    fn odd_steps_and_views_get_the_full_rate() {
        assert!(Turn::of(0, 0.0, 60.0).is_none() && Turn::of(0, 0.2, 60.0).is_none() && Turn::of(0, f32::NAN, 60.0).is_none());
        assert!(Turn::of(0, 0.02, 0.0).is_none() && Turn::of(0, 0.02, 180.0).is_none());
        // Through a scope four times as near: four times as far.
        let scope = Turn::of(0, 1.0 / 60.0, 12.5).unwrap();
        assert_eq!([239.0, 241.0, 481.0].map(|apart| scope.period(apart)), [1, 2, 4]);
    }
}
