//! Parked vehicles that stand still, and vehicles far out of sight: their updates (pose, wheels, hidden parts, detail, bounds, sound and more) take turns.
use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::{AcqRel, Acquire, Relaxed, Release}};

use super::{CAMERA, Call, Code, SECTOR, VIEWED, base, camera, distance_squared, function, global, known, owner, place, player, pool, read, view, zoom};

const DRIVERS: usize = 0xA21_B6A0;
const VEHICLES: usize = 0x99A_B2F0;
/// Metres from the player and from the camera, beyond the vehicle's own reach.
const DISTANCE: f32 = 25.0;
/// The longest reach of a vehicle.
const REACH: f32 = 40.0;
/// A camera that goes this far in one frame (metres) starts everything afresh.
const JUMP: f32 = 4.0;

const FORCED: u32 = 0x8;
const PARKED: u32 = 0x10;
const SLICED: u32 = 0x10;
const STILL: f32 = 1e-8;
const ASLEEP: u8 = 2;

/// Frames a vehicle has to stand still before it waits.
const SETTLED: u8 = 40;
/// One in so many frames.
const TURNS: u32 = 16;
const SEEN_TURNS: u32 = 4;
const AWAY_TURNS: u32 = 8;
const ROWS: usize = 1024;
const VEHICLE: u32 = 2;

const LOOK: usize = 0x103_2B10;
const PLAYS: usize = 0x4DA_4AE0;

// The updates.
const POSE: usize = 0;
const WHEELS: usize = 1;
const HIDDEN: usize = 2;
const DETAIL: usize = 3;
const BOUNDS: usize = 4;
const RATE: usize = 5;
const SOUND: usize = 6;
const OUTLINE: usize = 7;
const STAND: usize = 8;
const SHOWN: usize = 9;
const MIND: usize = 10;
const STANDSTILL: usize = 11;
const REGION: usize = 12;
const ANCHORS: usize = 13;
const CABIN: usize = 14;
const EMITTERS: usize = 15;
const KINDS: usize = 16;

/// What is known of a vehicle; its place is the low bits of the vehicle's id.
struct Row {
    vehicle: AtomicU32,
    seen: AtomicU32,
    /// For how many frames it stands still.
    still: AtomicU8,
    /// Its pose was brought up to date the last time.
    posed: AtomicBool,
    /// Without a driver component.
    bare: AtomicBool,
    away: AtomicBool,
    views: AtomicU8,
    thought: AtomicU32,
    place: AtomicU64,
}

static ROW: [Row; ROWS] = [const {
    Row {
        vehicle: AtomicU32::new(0),
        seen: AtomicU32::new(0),
        still: AtomicU8::new(0),
        posed: AtomicBool::new(true),
        bare: AtomicBool::new(false),
        away: AtomicBool::new(false),
        views: AtomicU8::new(0),
        thought: AtomicU32::new(0),
        place: AtomicU64::new(0),
    }
}; ROWS];
static FRAME: AtomicU32 = AtomicU32::new(0);
/// Nobody waits before this frame.
static FRESH: AtomicU32 = AtomicU32::new(0);
/// Where the camera was, and its angle of view.
static LAST: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
/// The engine's own updates.
static REAL: [AtomicUsize; KINDS] = [const { AtomicUsize::new(0) }; KINDS];

type Tick = unsafe extern "system" fn(*mut u8) -> usize;
type Mind = unsafe extern "system" fn(*mut u8, f32) -> usize;

fn fetch(at: *const u8) {
    // SAFETY: a hint; any address will do.
    unsafe { _mm_prefetch::<_MM_HINT_T0>(at.cast()) };
}

/// A number for where it is and how it is turned.
///
/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn fingerprint(entity: *const u8) -> u64 {
    // SAFETY: by contract.
    let words: [u64; 8] = unsafe { read(entity, 0x40) };
    words.into_iter().fold(0x9E37_79B9_7F4A_7C15, |sum: u64, word| (sum ^ word).wrapping_mul(0xFF51_AFD7_ED55_8CCD).rotate_left(29))
}

/// # Safety
/// `camera` is the engine's.
unsafe fn jumped(camera: *const u8, view: f32) -> bool {
    // SAFETY: by contract.
    let ([x, y, z], sector) = unsafe { (read::<[f32; 3]>(camera, 0x70), read::<[i16; 2]>(camera, 0x7C)) };
    let now = [x + f32::from(sector[0]) * SECTOR, y + f32::from(sector[1]) * SECTOR, z, view];
    let mut apart = 0.0;
    for (last, now) in LAST.iter().zip(now) {
        let before = f32::from_bits(last.swap(now.to_bits(), Relaxed));
        apart += (now - before) * (now - before);
    }
    apart.is_nan() || apart >= JUMP * JUMP
}

struct Scene {
    player: *const u8,
    camera: *const u8,
    /// Metres from the camera.
    near: f32,
    views: *const u32,
}

impl Scene {
    /// The views that had it in the last frame.
    unsafe fn views(&self, id: u32) -> u8 {
        if self.views.is_null() {
            return u8::MAX;
        }
        let index = id as usize & 0x1_FFFF;
        // SAFETY: the engine's list has four bits for each vehicle.
        (unsafe { self.views.add(index / 8).read_volatile() } >> (index % 8 * 4)) as u8 & 0xF
    }

    unsafe fn far(&self, entity: *const u8, reach: f32) -> bool {
        // SAFETY: things of the engine's.
        let clear = |near: f32, from: *const u8| unsafe { distance_squared(entity, from) } > (near + reach) * (near + reach);
        !self.player.is_null() && clear(DISTANCE, self.player) && clear(self.near, self.camera)
    }

    unsafe fn away(&self, driver: *const u8, entity: *const u8) -> bool {
        // SAFETY: things of the engine's.
        unsafe { (driver.is_null() || read::<u32>(driver, 0x10) & FORCED == 0) && self.far(entity, REACH) }
    }

    /// Whether nothing moves it: parked, its body asleep, and nobody near.
    unsafe fn settled(&self, driver: *const u8, entity: *const u8) -> bool {
        // SAFETY: things of the engine's.
        unsafe {
            let body: *const u8 = read(entity, 0x38);
            if driver.is_null() {
                return body.is_null() && self.far(entity, REACH);
            }
            read::<u32>(driver, 0x10) & FORCED == 0
                && read::<u32>(driver, 0x14) & PARKED != 0
                && read::<u32>(driver, 0x28) & SLICED != 0
                && read::<f32>(driver, 0x64) < STILL
                && (body.is_null() || read::<u8>(body, 0x156) == ASLEEP)
                && self.far(entity, read::<f32>(driver, 0x4C).clamp(0.0, REACH))
        }
    }

    /// `driven`: the pool is of the driver components, else of the vehicles.
    unsafe fn look(&self, pool: usize, driven: bool, frame: u32) {
        let mut found = [(ptr::null_mut::<u8>(), ptr::null_mut::<u8>()); ROWS];
        let mut count = 0;
        // SAFETY: the engine's pools and things, which nobody changes now.
        unsafe {
            pool::each(pool, |_, component| {
                let entity = owner(component);
                if !entity.is_null() && count < ROWS {
                    [0, 0x40, 0x80].into_iter().for_each(|line| fetch(entity.wrapping_add(line)));
                    found[count] = (component, entity);
                    count += 1;
                }
            });
            let found = &found[..count];
            for (i, &(component, entity)) in found.iter().enumerate() {
                if let Some(&(_, next)) = found.get(i + 6) {
                    fetch(read::<*const u8>(next, 0x38).wrapping_add(0x156));
                }
                let id: u32 = read(entity, 0x9C);
                let Some(row) = row_of(id) else { continue };
                if row.seen.swap(frame, Relaxed) == frame {
                    continue;
                }
                if row.vehicle.load(Relaxed) != id || row.bare.load(Relaxed) == driven {
                    row.still.store(0, Release);
                    row.posed.store(true, Relaxed);
                    row.bare.store(!driven, Relaxed);
                    row.thought.store(frame, Relaxed);
                    row.vehicle.store(id, Release);
                }
                let driver = if driven { component } else { ptr::null_mut() };
                let views = self.views(id);
                let place = fingerprint(entity);
                let moved = row.place.swap(place, Relaxed) != place;
                let turned = row.views.swap(views, Relaxed) != views;
                let still = if moved || !self.settled(driver, entity) { 0 } else { longer(row.still.load(Relaxed), turned) };
                let away = still < SETTLED && u32::from(views) & CAMERA == 0 && self.away(driver, entity);
                row.still.store(still, Release);
                row.away.store(away, Release);
            }
        }
    }
}

/// One frame more of standing still. `turned`: other views have it now, so its next update comes at once.
fn longer(still: u8, turned: bool) -> u8 {
    still.saturating_add(1).min(if turned { SETTLED - 1 } else { u8::MAX })
}

unsafe extern "system" fn look() {
    let frame = FRAME.fetch_add(1, AcqRel).wrapping_add(1);
    // SAFETY: called as the engine's own.
    unsafe {
        let (player, camera, view) = (player(), camera(), view());
        if jumped(camera, view) || player.is_null() || !(1.0..179.0).contains(&view) {
            FRESH.store(frame.wrapping_add(2), Release);
        }
        let scene = Scene { player, camera, near: DISTANCE * zoom(view.clamp(1.0, 179.0)), views: global(VIEWED + VEHICLE as usize * 16) };
        scene.look(DRIVERS, true, frame);
        scene.look(VEHICLES, false, frame);
        function::<unsafe extern "system" fn()>(LOOK)();
    }
}

fn row_of(id: u32) -> Option<&'static Row> {
    if id >> 17 & 0x1F != VEHICLE {
        return None;
    }
    ROW.get(id as usize & 0x1_FFFF)
}

/// # Safety
/// `component` is one of the engine's.
unsafe fn row(component: *const u8) -> Option<(&'static Row, *mut u8, u32)> {
    // SAFETY: by contract.
    unsafe {
        let entity = owner(component);
        if entity.is_null() {
            return None;
        }
        let id: u32 = read(entity, 0x9C);
        let row = row_of(id)?;
        (row.vehicle.load(Acquire) == id).then_some((row, entity, id))
    }
}

fn turn(id: u32, turns: u32) -> bool {
    let frame = FRAME.load(Acquire);
    frame.wrapping_add(id).is_multiple_of(turns) || FRESH.load(Acquire).wrapping_sub(frame) as i32 > 0
}

fn waits(row: &Row, id: u32, turns: u32) -> bool {
    row.still.load(Acquire) >= SETTLED && !turn(id, turns)
}

fn drifts(row: &Row, id: u32) -> bool {
    row.away.load(Acquire) && !turn(id, AWAY_TURNS)
}

/// Whether something moved its skeleton.
///
/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn stirred(entity: *mut u8) -> bool {
    // SAFETY: by contract; one of its own functions.
    unsafe {
        let skeleton: unsafe extern "system" fn(*mut u8) -> *const u8 = read(read(entity, 0), 0x98);
        let held = skeleton(entity);
        if held.is_null() {
            return true;
        }
        let other: *const u8 = read(held, 0x18);
        if other.is_null() { read::<u8>(held, 0x20) != 0 } else { other.read() != 0 }
    }
}

/// Whether this update is left out now.
///
/// # Safety
/// `component` is the engine's, of this kind.
unsafe fn spared<const KIND: usize>(component: *mut u8) -> bool {
    // SAFETY: by contract.
    unsafe {
        let Some((row, entity, id)) = row(component) else { return false };
        match KIND {
            POSE => {
                if row.bare.load(Relaxed) {
                    row.still.store(0, Release);
                }
                let plays: unsafe extern "system" fn(*mut u8, *mut u8) -> u8 = function(PLAYS);
                let spared = (drifts(row, id) || waits(row, id, TURNS) && !stirred(entity)) && plays(entity, read(component, 0x30)) & 1 == 0;
                row.posed.store(!spared, Release);
                spared
            }
            HIDDEN if row.bare.load(Relaxed) => drifts(row, id) || waits(row, id, TURNS),
            WHEELS | HIDDEN => !row.posed.load(Acquire),
            RATE => !row.posed.load(Acquire) && (drifts(row, id) || waits(row, id, SEEN_TURNS)),
            DETAIL => drifts(row, id) || waits(row, id, SEEN_TURNS),
            OUTLINE => drifts(row, id) || waits(row, id, TURNS),
            SHOWN => waits(row, id, SEEN_TURNS),
            _ => waits(row, id, TURNS),
        }
    }
}

/// # Safety
/// As the engine's own update of this kind.
unsafe fn real<const KIND: usize>(component: *mut u8) -> usize {
    // SAFETY: by contract; it was set before the update was replaced.
    unsafe { std::mem::transmute::<usize, Tick>(REAL[KIND].load(Acquire))(component) }
}

unsafe extern "system" fn tick<const KIND: usize>(component: *mut u8) -> usize {
    // SAFETY: called as the engine's own.
    unsafe { if spared::<KIND>(component) { 1 } else { real::<KIND>(component) } }
}

/// For a caller that needs the update now.
unsafe extern "system" fn straight<const KIND: usize>(component: *mut u8) -> usize {
    // SAFETY: called as the engine's own.
    unsafe {
        if let Some((row, ..)) = row(component) {
            row.still.store(0, Release);
            row.posed.store(true, Release);
        }
        real::<KIND>(component)
    }
}

unsafe extern "system" fn think(component: *mut u8, step: f32) -> usize {
    // SAFETY: called as the engine's own.
    unsafe {
        let real = std::mem::transmute::<usize, Mind>(REAL[MIND].load(Acquire));
        let Some((row, _, id)) = row(component) else { return real(component, step) };
        if waits(row, id, TURNS) {
            return 1;
        }
        let frame = FRAME.load(Relaxed);
        let passed = frame.wrapping_sub(row.thought.swap(frame, Relaxed));
        real(component, step * passed.clamp(1, TURNS) as f32)
    }
}

/// An update of the engine's: its number, name, code, the first instructions of it, and ours.
struct Update(usize, &'static str, Code, &'static [u8], usize);

fn updates() -> [Update; KINDS] {
    /// `push r15; push r14; push r13` and `push r15; push r14; push r12`.
    const R13: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
    const R12: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54];
    /// `push rsi; sub rsp, 0x20`.
    const RSI: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];
    macro_rules! tick {
        ($kind:ident) => {
            tick::<$kind> as *const () as usize
        };
    }
    [
        Update(
            POSE,
            "pose",
            Code(0x4DA_45D0, 0x4DA_4A19, "ee740db118de212a64f1c2d1f688c8ced8d4b88704267a9d496dcb419ce06004"),
            &[0x41, 0x56, 0x56, 0x57, 0x53],
            tick!(POSE),
        ),
        Update(WHEELS, "wheels", Code(0x4E2_A0D0, 0x4E2_A2BC, "ec93074477723e055263121b9bf8cf58b925595175a28d0cbc426e595b450498"), R12, tick!(WHEELS)),
        Update(HIDDEN, "hidden parts", Code(0x4EC_E550, 0x4EC_E580, "fe70a5cf47b3a2b39488bd2e7c4cee2eeafd18b238d343922aa6482da78afd06"), RSI, tick!(HIDDEN)),
        Update(DETAIL, "detail", Code(0x3D4_3BD0, 0x3D4_4C75, "39c03405c61bceddbd420094f4005e9ee63d355edfa8a9b424236cbdaec7642a"), R13, tick!(DETAIL)),
        Update(BOUNDS, "bounds", Code(0x37E_BE40, 0x37E_C112, "37d1ac4ec855de78951cf19d2f40196a6a1dbe54793dc692457b1abaa33cc286"), R13, tick!(BOUNDS)),
        Update(
            RATE,
            "rate",
            Code(0x3D1_6D00, 0x3D1_6F2F, "76d92c99b1f660cac66669448311644a64fae5a76c82f6a72969ed453d809cd5"),
            &[0x41, 0x56, 0x56, 0x57, 0x55],
            tick!(RATE),
        ),
        Update(
            SOUND,
            "sound",
            Code(0x3D1_9DF0, 0x3D1_9FC0, "c8e6a37c5e2bf35b54bfd81c05271f5a8380a5194b0412fd1616394b76905e2b"),
            &[0x56, 0x57, 0x53, 0xB8, 0x80, 0x10, 0, 0],
            tick!(SOUND),
        ),
        Update(OUTLINE, "outline", Code(0x4EE_6E90, 0x4EE_70F6, "2e80404dfdda72238ef26b7778bb28645e286627793577ad2a431a754045f0dc"), R12, tick!(OUTLINE)),
        Update(
            STAND,
            "stand",
            Code(0x528_E1D0, 0x528_E7EB, "99154a3a9e8f2bbb5f4dcce280e7badf145f04ee1b80056db594e92774dd94ed"),
            &[0x41, 0x56, 0x56, 0x57, 0x55],
            tick!(STAND),
        ),
        Update(
            SHOWN,
            "shown",
            Code(0x4EB_BD20, 0x4EB_BEAE, "e1fe08a3b300042f050c6eeaf7e25c6436587a341afc9333b0b4cfcd57af4fa0"),
            &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40],
            tick!(SHOWN),
        ),
        Update(STANDSTILL, "standstill", Code(0x86_0BD0, 0x86_1DFD, "052d4bad7c3410137032d580bbd4bd8e528ddb7e4b7dbf3caff78959766d0156"), R13, tick!(STANDSTILL)),
        Update(REGION, "region", Code(0x37E_7D00, 0x37E_7D50, "5d0136dd5df7430f48419275e997f43b8b69e86cbce376f050c21c6b2a02ea42"), RSI, tick!(REGION)),
        Update(ANCHORS, "anchors", Code(0x3D5_8D40, 0x3D5_8F04, "531996c733458c3c3823b7556cf72031a54c1db298a364c47ddc45b7fc9ed8b2"), R13, tick!(ANCHORS)),
        Update(CABIN, "cabin", Code(0x4FD_AD60, 0x4FD_ADA9, "276bf7ca442e507b30744bf21ac1e7fefd6e2033b4fae7d5b6501221978370f3"), RSI, tick!(CABIN)),
        Update(
            EMITTERS,
            "emitters",
            Code(0x50E_68A0, 0x50E_68ED, "a9bf5a8e093af496d594e900780def128ff8fc726b3a12c7b1ea1e45b24dc610"),
            &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20],
            tick!(EMITTERS),
        ),
        Update(
            MIND,
            "mind",
            Code(0x518_C6D0, 0x518_CC98, "6b894b9e1a7ad0670fe6fd9378fc7d1523e5a2aaaee191379edf44d8ae719f07"),
            &[0x48, 0x8B, 0x41, 0x08, 0x48, 0x83, 0xE0, 0xF0],
            think as *const () as usize,
        ),
    ]
}

/// `bounded`: see [`super::put`].
pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>, bounded: bool) -> Result<(), String> {
    const WHAT: &str = "parked and far vehicles";
    let code = [
        Code(LOOK, 0x103_3245, "72c3218feb0a63736e4b2cf6a6cf618062c4679a5afade03222a3158b3783e9e"),
        Code(PLAYS, 0x4DA_4C52, "caf0d72891db5e6a26c00f212a924c3cf4cbbb3715b49722544f91648063a189"),
    ];
    // SAFETY: the caller's; every update is replaced by ours of its kind.
    unsafe {
        if !known(WHAT, &code) || !place(WHAT, &[Call { at: 0x103_2AF4, to: LOOK, with: look as *const () as usize }])? {
            all.push((WHAT, false));
            return Ok(());
        }
        let mut posed = false;
        let mut there = 0;
        for Update(kind, name, code, first, with) in updates() {
            // (These two go by what became of the pose.)
            if matches!(kind, WHEELS | HIDDEN) && !posed {
                continue;
            }
            let what = format!("{WHAT}, {name},");
            if kind == DETAIL && !bounded {
                tracing::warn!("faster simulation: {what} stays the engine's own: the guard of the vehicles' places is not there");
                continue;
            }
            if !known(&what, std::slice::from_ref(&code)) {
                continue;
            }
            let at = base() + code.0;
            REAL[kind].store(at, Release);
            // Who calls it and needs it at once: before the update itself, which must not wait for them.
            let direct = match kind {
                POSE => Some((0x3D6_CD18, straight::<POSE> as *const () as usize)),
                DETAIL => Some((0x38D_8D24, straight::<DETAIL> as *const () as usize)),
                _ => None,
            };
            if let Some((call, with)) = direct
                && !place(&what, &[Call { at: call, to: code.0, with }])?
            {
                continue;
            }
            if let Err(why) = larp_loader::detour(at, first, &[], with, &REAL[kind]) {
                tracing::warn!("faster simulation: {what} stays the engine's own: {why}");
                continue;
            }
            posed |= kind == POSE;
            there += 1;
        }
        all.push((WHAT, there > 0));
        if there < KINDS {
            tracing::warn!("faster simulation: {WHAT}: {there} of {KINDS} updates take turns");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vehicle_waits_only_after_it_stood_still_and_comes_in_turns() {
        let id = VEHICLE << 17 | 5;
        let row = row_of(id).unwrap();
        assert!(row_of(3 << 17 | 5).is_none() && row_of(VEHICLE << 17 | ROWS as u32).is_none());
        FRESH.store(0, Relaxed);
        let updates = |turns| {
            let come = |frame| {
                FRAME.store(frame, Relaxed);
                !waits(row, id, turns)
            };
            (1000..1160).filter(|&frame| come(frame)).count()
        };
        row.still.store(SETTLED - 1, Relaxed);
        assert_eq!(updates(TURNS), 160);
        row.still.store(SETTLED, Relaxed);
        assert_eq!((updates(TURNS), updates(SEEN_TURNS)), (10, 40));
        // After a jump of the camera nobody waits for two frames.
        FRAME.store(1001, Relaxed);
        FRESH.store(1003, Relaxed);
        assert!(!waits(row, id, TURNS));
        assert_eq!((longer(200, false), longer(u8::MAX, false), longer(200, true)), (201, u8::MAX, SETTLED - 1));
    }
}
