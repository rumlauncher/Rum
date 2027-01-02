//! Faster simulation (`LARP_FAST_SIMULATION=1`; off unless asked for): people, vehicles, their parts and the sound that are far
//! away or out of sight are brought up to date less often. What is near, in a fight, aimed at or the player's own stays at the engine's full rate.
//!
//! The engine itself updates some things in turns: [`levels`] gives it more levels to choose from, and the other parts do the same for what it updates in
//! every frame. Rates are in times a second and not in frames ([`steady`]), so a high frame rate gains more than a low one, and the time that went by is
//! kept: whoever waited gets a longer step.
//!
//! Each part compares the code it was written for with a digest and its calls by their bytes first. One that differs stays the engine's own, with a line
//! in the log; without the first ([`levels`]), which knows how long a frame is, none of them is there. The log says which are.
//!
//! (From Warp 0.1.8, GTA Hub, Lumice/warp, GPL-3.0-or-later, there after PengVIn 8462b442, `native_jobs/entity_rates.rs` and `entity_rates/`, GPL-3.0-or-later. Its digests and numbers are kept.)
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicUsize, Ordering::*};

mod crowd;
mod distant;
mod drivers;
mod effects;
mod parked;
mod parts;
mod passes;
mod pool;
mod seen;
mod textures;

const SWITCH: &str = "LARP_FAST_SIMULATION";

/// Times a second for what is far, and for what is far and still or out of sight.
const HERTZ: [f32; 2] = [30.0, 15.0];
/// The same for the engine's own levels, and from how far (metres) each of them counts.
const LEVEL_HERTZ: [f32; 3] = [20.0, 12.0, 7.5];
const REACH: [f32; 4] = [0.0, 16.0, 40.0, 100.0];
/// Out of sight this counts like the first of those distances.
const UNSEEN: f32 = 40.0;
/// In sight and this close to the player: always at the full rate.
const NEAR: f32 = 14.0;
/// Who fights is at the full rate this far away in sight, and at the first level this far away out of sight.
const FIGHT_SEEN: f32 = 100.0;
const FIGHT_UNSEEN: f32 = 50.0;

const SEEN: u8 = 0xFB;
const PED: u8 = 3;
/// Places are kept within squares of the world this wide (metres).
const SECTOR: f32 = 32.0;
const CAMERA: u32 = 1;
/// An angle of view narrower than this one brings everything nearer (degrees).
const WIDE: f32 = 50.0;

// Variables of the engine's.
const TURN: usize = 0xA94_378C;
const FRAME: usize = 0xABB_EF44;
/// How long the frame took, and how much of that the game went on (seconds).
const REAL_STEP: usize = 0xA94_3774;
const GAME_STEP: usize = 0xABB_EF4C;
const VIEWED: usize = 0xAB7_5FB0;
const VIEW: usize = 0xA02_CF00;
const PLAYER: usize = 0xAB5_6E38;
const FIGHT_CLOCK: usize = 0xA95_5174;
const RATE_KIND: usize = 0xABB_E8D0;
// Functions of the engine's.
const LEVELS: usize = 0x14_12A0;
const PED_DATA: usize = 0x4DA_6540;
const MARKS: usize = 0x4FA_1860;
const MARKED: usize = 0x4ED_B730;
const CREWS: usize = 0x4DA_28F0;
const TASKS: usize = 0x4DA_10F0;
/// The engine's list of what everybody's mind is at has room for so many.
const TASKS_MOST: usize = 26;
/// The mark for who always counts as in a fight.
const ALWAYS_FIGHTS: u32 = 0x63;
/// A variable of the engine's: from here to what tells whether [`CREWS`] is asked.
const CREW: usize = 0xA9E_C5B0;

/// What gives each thing its level.
#[repr(C)]
struct Manager {
    _head: [u8; 0x2C],
    nominal_step: f32,
    _scales: [u8; 0x38],
    slowest: f32,
    _waits: [u8; 0x28],
    rates: [f32; 4],
    _budget: [u8; 0x48],
    growth: f32,
    _shrink: [u8; 0x10],
    distances: [f32; 4],
}

#[repr(C)]
struct List {
    capacity: u32,
    count: u32,
    items: *mut Item,
}

#[repr(C)]
struct Item {
    entity: *const u8,
    cost: f32,
    _reserved: u32,
    /// The square of a distance.
    score: f32,
    due: u8,
    seen: u8,
    _tail: [u8; 2],
}

const _: () = {
    assert!(std::mem::offset_of!(Manager, nominal_step) == 0x2C);
    assert!(std::mem::offset_of!(Manager, slowest) == 0x68);
    assert!(std::mem::offset_of!(Manager, rates) == 0x94);
    assert!(std::mem::offset_of!(Manager, growth) == 0xEC);
    assert!(std::mem::offset_of!(Manager, distances) == 0x100);
    assert!(std::mem::offset_of!(List, items) == 8);
    assert!(std::mem::offset_of!(Item, score) == 0x10);
    assert!(std::mem::offset_of!(Item, seen) == 0x15);
    assert!(size_of::<Item>() == 0x18);
};

// ---- The program -------------------------------------------------------------------------------------------------------------------------

/// Where the program is; set before anything of this is in place.
static BASE: AtomicUsize = AtomicUsize::new(0);

#[inline(always)]
fn base() -> usize {
    BASE.load(Relaxed)
}

/// # Safety
/// `at` is a thing of the engine's that has a `T` there.
#[inline(always)]
unsafe fn read<T: Copy>(at: *const u8, offset: usize) -> T {
    // SAFETY: by contract.
    unsafe { at.add(offset).cast::<T>().read_unaligned() }
}

/// # Safety
/// The program has a variable of this kind there.
#[inline(always)]
unsafe fn global<T: Copy>(rva: usize) -> T {
    // SAFETY: by contract.
    unsafe { ((base() + rva) as *const T).read_volatile() }
}

/// # Safety
/// `F` is the signature of the program's function there.
#[inline(always)]
unsafe fn function<F: Copy>(rva: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    // SAFETY: by contract.
    unsafe { std::mem::transmute_copy(&(base() + rva)) }
}

/// The thing a component belongs to.
///
/// # Safety
/// `component` is one of the engine's.
#[inline(always)]
unsafe fn owner(component: *const u8) -> *mut u8 {
    // SAFETY: by contract; the low bits are marks.
    unsafe { (read::<usize>(component, 8) & !15) as *mut u8 }
}

/// Code that has to be as it was when a part was written for it: from, to, digest.
struct Code(usize, usize, &'static str);

impl Code {
    /// # Safety
    /// The program is mapped at `base` and holds all of it.
    unsafe fn is_there(&self, base: usize) -> bool {
        // SAFETY: by contract.
        let live = unsafe { std::slice::from_raw_parts((base + self.0) as *const u8, self.1 - self.0) };
        blake3::hash(live).to_hex().as_str() == self.2
    }
}

/// Whether the program has all of this. If not, `what` stays the engine's own, and the log says so.
///
/// # Safety
/// See [`Code::is_there`].
unsafe fn known(what: &str, code: &[Code]) -> bool {
    // SAFETY: by contract.
    let other = code.iter().find(|code| unsafe { !code.is_there(base()) });
    if let Some(Code(at, ..)) = other {
        tracing::warn!("faster simulation: {what} stays the engine's own: the code at +{at:#x} differs");
    }
    other.is_none()
}

/// A call in the program, the function it is to, and ours.
struct Call {
    at: usize,
    to: usize,
    with: usize,
}

impl Call {
    fn is(&self) -> [u8; 5] {
        let [a, b, c, d] = (self.to as i32 - self.at as i32 - 5).to_le_bytes();
        [0xE8, a, b, c, d]
    }
}

/// Puts ours in the place of all these calls, or of none if one is another. An error: some could not be put back.
///
/// # Safety
/// Nothing of the program at [`base`] runs yet, and each of ours takes and gives what the function does that is called there.
unsafe fn place(what: &str, calls: &[Call]) -> Result<bool, String> {
    let now = |call: &Call| {
        // SAFETY: by contract.
        unsafe { ((base() + call.at) as *const [u8; 5]).read() }
    };
    if let Some(call) = calls.iter().find(|call| now(call) != call.is()) {
        tracing::warn!("faster simulation: {what} stays the engine's own: the call at +{:#x} is another", call.at);
        return Ok(false);
    }
    for (n, call) in calls.iter().enumerate() {
        // SAFETY: by contract; the bytes are compared.
        if let Err(why) = unsafe { larp_loader::call_site(base() + call.at, &call.is(), call.with) } {
            for done in &calls[..n] {
                // SAFETY: as it was before.
                unsafe { larp_loader::patch(base() + done.at, &now(done), &done.is()) }
                    .map_err(|e| format!("the engine: faster simulation, {what} at +{:#x} is half changed: {e}", done.at))?;
            }
            tracing::warn!("faster simulation: {what} stays the engine's own: +{:#x}: {why}", call.at);
            return Ok(false);
        }
    }
    Ok(true)
}

// ---- How often ---------------------------------------------------------------------------------------------------------------------------

/// How long a frame takes, evened out over some twenty (seconds; nought before the first).
static STEP: AtomicU32 = AtomicU32::new(0);
static PERIODS: [AtomicU8; 2] = [const { AtomicU8::new(1) }; 2];
static LEVEL_PERIODS: [AtomicU8; 3] = [const { AtomicU8::new(1) }; 3];

fn evened(held: f32, step: f32) -> f32 {
    let step = step.clamp(0.002, 0.1);
    if held > 0.0 { held + (step - held) * 0.05 } else { step }
}

fn advance(step: f32) -> f32 {
    let step = evened(self::step(), step);
    STEP.store(step.to_bits(), Relaxed);
    step
}

fn step() -> f32 {
    f32::from_bits(STEP.load(Relaxed))
}

/// The same in the game's own time, which can be slower.
///
/// # Safety
/// The program at [`base`] runs.
unsafe fn scaled(step: f32) -> f32 {
    // SAFETY: by contract.
    let (game, real) = unsafe { (global::<f32>(GAME_STEP), global::<f32>(REAL_STEP)) };
    if real > 0.0 { step * (game / real).clamp(0.02, 1.0) } else { step }
}

/// One in so many frames, for each of these rates. What was held stays until it is off by more than half a frame, so nothing goes to and fro.
fn steady<const N: usize>(held: &[AtomicU8; N], hertz: [f32; N], step: f32) -> [u8; N] {
    std::array::from_fn(|i| {
        let wanted = 1.0 / (step * hertz[i]);
        let kept = held[i].load(Relaxed);
        if (wanted - f32::from(kept)).abs() <= 0.65 {
            return kept;
        }
        let period = wanted.round().clamp(1.0, 63.0) as u8;
        held[i].store(period, Relaxed);
        period
    })
}

fn periods(step: f32) -> [u8; 2] {
    steady(&PERIODS, HERTZ, step)
}

fn zoom(view: f32) -> f32 {
    (WIDE / view).max(1.0)
}

// ---- Who -----------------------------------------------------------------------------------------------------------------------------------

/// The camera, which has its place where things have theirs.
fn camera() -> *const u8 {
    (base() + VIEW) as *const u8
}

/// Its angle of view (degrees).
///
/// # Safety
/// The program at [`base`] is there.
unsafe fn view() -> f32 {
    // SAFETY: by contract.
    unsafe { read(camera(), 0x90) }
}

/// # Safety
/// Both are things of the engine's, or the camera.
unsafe fn distance_squared(a: *const u8, b: *const u8) -> f32 {
    // SAFETY: by contract: the place within the square, and which square.
    let (within, sector) = unsafe { ([read::<[f32; 3]>(a, 0x70), read(b, 0x70)], [read::<[i16; 2]>(a, 0x7C), read(b, 0x7C)]) };
    let mut apart = 0.0;
    for i in 0..3 {
        let mut along = within[0][i] - within[1][i];
        if i < 2 {
            along += (f32::from(sector[0][i]) - f32::from(sector[1][i])) * SECTOR;
        }
        apart += along * along;
    }
    apart
}

/// Whether one of these views had it in the last frame.
///
/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn viewed(entity: *const u8, views: u32) -> bool {
    // SAFETY: by contract; four bits for each of its kind.
    unsafe {
        let kind = usize::from(read::<u8>(entity, 0x30) & 31);
        let marks = global::<*const u32>(VIEWED + kind * 16);
        if marks.is_null() {
            return true;
        }
        let index = read::<u32>(entity, 0x9C) as usize & 0x1_FFFF;
        marks.add(index / 8).read_volatile() >> (index % 8 * 4) & views != 0
    }
}

/// The engine's clock says until when somebody is in a fight; the two numbers are of those they fight and those who fight them.
fn in_a_fight(until: u32, now: u32, foes: [u32; 2]) -> bool {
    until.wrapping_sub(now) as i32 > 0 || foes[0].wrapping_add(foes[1]) != 0
}

/// What somebody does by whom the engine's test (`+0x430870`) knows a fight, if none of the quicker signs is there: one of these, or both of a pair.
/// `tasks`: the number of each in the upper half; `marks`: a bit for each number, which repeat after 64.
///
/// The engine looks closer at 0x89 and 0xe7 (at whom, and how). Here they count as a fight as they are: who is not known to be at peace is not slowed.
fn tasks_of_a_fight(tasks: &[u32], marks: u64) -> bool {
    let has = |task: u32| marks >> (task & 63) & 1 != 0 && tasks.iter().any(|entry| entry >> 16 == task);
    [0x89, 0xE7, 0x155, 0x156, 0x182, 0x183, 0x18E, 0x19B].into_iter().any(has) || [[0x8C, 0x193], [0xBF, 0xCF]].into_iter().any(|pair| pair.into_iter().all(has))
}

/// Whether somebody is in a fight, by all that the engine's own test asks (`+0x50a0e20`, then `+0x1e7170`), and in doubt they are. The engine's locks the
/// one mark it reads where a job asks for it, and may wait for a worker there. This one only reads, as the engine does itself outside of such jobs, so
/// it never waits.
///
/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn fighting(entity: *const u8) -> bool {
    // SAFETY: by contract. (The functions only look things up. Of the tasks no more are read than there is room for.)
    unsafe {
        if read::<u8>(entity, 0x30) != PED {
            return false;
        }
        let ped = ped_data(entity);
        let mind: *const u8 = if ped.is_null() { std::ptr::null() } else { read(ped, 0x1078) };
        if !mind.is_null() && in_a_fight(read(mind, 0x180), global(FIGHT_CLOCK), [read(mind, 0x1A0), read(mind, 0x1AC)]) {
            return true;
        }
        let id: u32 = read(entity, 0x9C);
        let marks = function::<unsafe extern "system" fn(u32) -> *const u8>(MARKS)(id);
        if !marks.is_null() && function::<unsafe extern "system" fn(*const u8, u32) -> u8>(MARKED)(marks, ALWAYS_FIGHTS) != 0 {
            return true;
        }
        let crew: *const u8 = global(CREW);
        let crew: *const u8 = if crew.is_null() { crew } else { read(crew, 0x18) };
        if !crew.is_null() && read::<u8>(crew, 0x415) & 1 != 0 && function::<unsafe extern "system" fn(u32) -> u8>(CREWS)(id) != 0 {
            return true;
        }
        let tasks = function::<unsafe extern "system" fn(u32) -> *const u8>(TASKS)(id);
        if tasks.is_null() {
            return false;
        }
        let count = read::<i32>(tasks, 0x188).clamp(0, TASKS_MOST as i32) as usize;
        let all: [u32; TASKS_MOST] = read(tasks, 0x120);
        tasks_of_a_fight(&all[..count], read(tasks, 0x190))
    }
}

/// # Safety
/// `entity` is a person of the engine's.
unsafe fn ped_data(entity: *const u8) -> *const u8 {
    // SAFETY: by contract.
    unsafe { function::<unsafe extern "system" fn(u32) -> *const u8>(PED_DATA)(read(entity, 0x9C)) }
}

/// # Safety
/// The program at [`base`] is there.
unsafe fn player() -> *const u8 {
    // SAFETY: by contract.
    unsafe { global(PLAYER) }
}

/// # Safety
/// `player` is the player's person.
unsafe fn aimed_at(player: *const u8) -> [*const u8; 2] {
    // SAFETY: by contract.
    unsafe {
        let ped = ped_data(player);
        let aim: *const u8 = if ped.is_null() { std::ptr::null() } else { read(ped, 0x10B0) };
        if aim.is_null() { [std::ptr::null(); 2] } else { [read(aim, 0x4E0), read(aim, 0xF70)] }
    }
}

/// The distance (squared) the engine is to take for somebody. `chosen`: the player, or who the player aims at. Nought is the full rate.
fn counts_as(score: f32, seen: bool, chosen: bool, apart: impl FnOnce() -> f32, fights: impl Fn() -> bool) -> f32 {
    let score = if seen { score } else { score * ((REACH[1] / UNSEEN) * (REACH[1] / UNSEEN)) };
    // (The first level that still has everybody in it.)
    let often = REACH[2] * REACH[2] * 0.99;
    if score < REACH[1] * REACH[1] {
        return score;
    }
    if chosen {
        return 0.0;
    }
    let within = |apart: f32, metres: f32| apart < metres * metres;
    let apart = apart();
    match seen {
        true if within(apart, NEAR) => 0.0,
        true if within(apart, FIGHT_SEEN) && fights() => 0.0,
        false if score > often && within(apart, FIGHT_UNSEEN) && fights() => often,
        _ => score,
    }
}

/// # Safety
/// The items are the engine's.
unsafe fn keep_close(items: &mut [Item]) {
    // SAFETY: by contract.
    unsafe {
        let player = player();
        if player.is_null() {
            return;
        }
        let targets = aimed_at(player);
        for item in items.iter_mut().filter(|item| !item.entity.is_null()) {
            let entity = item.entity;
            let chosen = entity == player || targets.contains(&entity);
            item.score = counts_as(item.score, item.seen & SEEN != 0, chosen, || distance_squared(entity, player), || fighting(entity));
        }
    }
}

/// # Safety
/// `list` is the engine's, and nobody else has it now.
unsafe fn items<'a>(list: *const List) -> &'a mut [Item] {
    // SAFETY: by contract.
    unsafe {
        match (*list).count as usize {
            0 => &mut [],
            count => std::slice::from_raw_parts_mut((*list).items, count),
        }
    }
}

/// In the place of the function that gives everything its level: the same, with our distances and rates for as long as it runs.
unsafe extern "system" fn levels(manager: *mut Manager, list: *const List) {
    // SAFETY: called as the engine's own.
    unsafe {
        let step = advance(global(REAL_STEP));
        keep_close(items(list));
        let ours = steady(&LEVEL_PERIODS, LEVEL_HERTZ, step);
        let (rates, distances, growth, nominal) = ((*manager).rates, (*manager).distances, (*manager).growth, (*manager).nominal_step);
        for (i, period) in ours.into_iter().enumerate() {
            (*manager).rates[i + 1] = 1.0 / ((f32::from(period) + 0.5) * nominal);
        }
        (*manager).distances = REACH;
        (*manager).growth = 1.0;
        function::<unsafe extern "system" fn(*mut Manager, *const List)>(LEVELS)(manager, list);
        (*manager).rates = rates;
        (*manager).distances = distances;
        (*manager).growth = growth;
    }
}

/// How often this one is updated: the engine's own note of it (a byte at 0x116: so many frames to wait).
///
/// # Safety
/// `director` is the engine's.
unsafe fn rate_of(director: *const u8) -> *mut u8 {
    // SAFETY: by contract.
    unsafe {
        let first = director.add(0x18 + usize::from(global::<u8>(RATE_KIND)) * 6);
        let slot = (0..6).map(|i| first.add(i).read()).find(|&slot| slot != 0x1E);
        slot.map_or(std::ptr::null_mut(), |slot| read(director, 0xA0 + usize::from(slot) * 8))
    }
}

// ---- The start ---------------------------------------------------------------------------------------------------------------------------

/// Puts everything in place that fits; what each part is called, and whether it is there.
///
/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet. `bounded`: no vehicle's list of places can grow beyond what its update has
/// room for ([`super::guards`]), which matters more when that comes less often.
unsafe fn put(base: usize, bounded: bool) -> Result<Vec<(&'static str, bool)>, String> {
    BASE.store(base, Relaxed);
    let code = [
        Code(0x500_7760, 0x500_7875, "426c465d876f13ef0887d91b1f7c25ff33ccb1b4cbf487217aae6f3025e46059"),
        Code(0x500_7880, 0x500_7AA7, "91e9bc05a7a0227079a806c9378a5479f66f7ed594044ecb27ac77c3edc79947"),
        Code(LEVELS, 0x14_16B7, "4508f7f6c587e329ae8a1595bd988568cd7efb83abb06690c1e9672ae68469da"),
        Code(0x54A_67A0, 0x54A_6DB9, "618892912bbcbf85aa1b49469af80ee91d92c6493592b4841e67550a0e9de1cb"),
        Code(PED_DATA, 0x4DA_658B, "bc7112e28a700645c1f575a9e0a076650def43900f16fad7897e014ae489f2f2"),
        // Whether somebody fights: the engine's own test, which [`fighting`] follows, and what both ask.
        Code(0x50A_0E20, 0x50A_0E82, "4f7ab429f70a2de03fcbfc62f4986095a2e0c45b9d6a969234419c512e4fa5e4"),
        Code(0x1E_7170, 0x1E_76C7, "150843ca1366e7ea18e8244e6d3e7ea525c3e57a20bc473a4e8ae20b9c0ff30e"),
        Code(0x43_0870, 0x43_1BB3, "abc98a52c4a08228c35c21f9acdd9f561bbe19ce787a8a24aefcd99ce09dcce9"),
        Code(MARKS, 0x4FA_18AB, "af167b2ff62ff0cf1d3548e59ac8be5f22d13fb7accd304cc36650db136c8352"),
        Code(MARKED, 0x4ED_B784, "2ccc70ecf8b333587c1e7884451d182a224ae7c378e4942b1118c32c5dd78e93"),
        Code(0x4ED_B790, 0x4ED_B7FB, "e318fa31e871b4c01a6218712f784a47cf919c1204a0efea5ac36ecb33603df1"),
        Code(CREWS, 0x4DA_2914, "347354059c89051421d3291a61c2063e70aa3e0644c5151e110e61726f31b404"),
        Code(TASKS, 0x4DA_113B, "2a2df2284ddb9ba12972f2eb432e1c79be20d8d650b881c3fb99f147052bc5c9"),
    ];
    const WHAT: &str = "levels of people and vehicles";
    // SAFETY: by contract.
    unsafe {
        if !known(WHAT, &code) || !place(WHAT, &[Call { at: 0x500_77B1, to: LEVELS, with: levels as *const () as usize }])? {
            return Ok(Vec::new());
        }
        let mut all = vec![(WHAT, true)];
        crowd::install(&mut all)?;
        drivers::install(&mut all)?;
        parts::install(&mut all)?;
        passes::install(&mut all)?;
        distant::install(&mut all)?;
        textures::install(&mut all)?;
        effects::install(&mut all)?;
        seen::install(&mut all)?;
        parked::install(&mut all, bounded)?;
        Ok(all)
    }
}

/// What the list of features says.
fn says(all: &[(&str, bool)]) -> String {
    let names = |there: bool| all.iter().filter(|part| part.1 == there).map(|part| part.0).collect::<Vec<_>>().join(", ");
    match (names(true), names(false)) {
        (on, _) if on.is_empty() => "NOT THERE: it does not fit this program".into(),
        (on, own) if own.is_empty() => format!("on: {on}"),
        (on, own) => format!("on: {on}. The engine's own: {own}"),
    }
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if !larp_core::switch::on(SWITCH) {
        return Ok(());
    }
    // (RUM has no guard for the vehicles' lists of places, so how often those are brought up to date stays the engine's own.)
    // SAFETY: by contract.
    let all = unsafe { put(base, false) }?;
    tracing::info!("faster simulation: {}", says(&all));
    Ok(())
}

#[cfg(test)]
mod tests;
