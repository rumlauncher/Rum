//! The characters' network goes to two programs of ours ([`crate::render::characters`]).
//!
//! Each frame the engine writes a job for every character whose body and clothes its network is to shape, and one function of its records them all, step by
//! step. The one call of it goes to ours, which looks at every job: which network, where its numbers come from and go to, and that no job reads or writes what
//! another one writes. Those that fit are begun with the engine's own function, which has the card wait for what they read, and recorded with ours. A job that
//! was begun the engine's function passes over, so whatever is left is the engine's as before.
//!
//! From larp-more-better 0.9.1 (`crates/larp-game/.../char_graph.rs`, GPL-3.0-or-later). `LARP_CHARGRAPH_FUSE=0`: the engine records all of them.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use crate::render::characters::{JOBS, Job, Key, Model, Range, count};
use crate::render;

const CALL: usize = 0xD3_ADCA;
const IS: [u8; 5] = [0xE8, 0x41, 0x46, 0x14, 0x04];

/// The engine's: records all jobs; the commands of a context; tells the card what the pass reads and writes; begins one job.
const ALL: usize = 0x4E7_F410;
const COMMANDS: usize = 0x4E6_B090;
const TURN: usize = 0x8C_F630;
const BEGIN: usize = 0x4E8_9820;
/// By their first bytes, among which are the places of the engine's data below.
const RELIED_ON: [(usize, &[u8]); 5] = [
    (ALL, &[0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x6C, 0x24, 0x20, 0x88, 0x0D, 0xD5, 0x10, 0xAB, 0x04]),
    (
        ALL + 0x6A,
        &[
            0x8B, 0x05, 0xAC, 0x0E, 0xAB, 0x04, 0x48, 0x8D, 0x0D, 0x99, 0xCE, 0xA7, 0x04, 0x48, 0x83, 0xF0, 0x01, 0x89, 0x05, 0x9F, 0x0E, 0xAB, 0x04, 0x8B, 0x84, 0x81,
            0x00, 0x40, 0x03, 0x00, 0x89, 0x05, 0x96, 0x0E, 0xAB, 0x04,
        ],
    ),
    (COMMANDS, &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0xB1, 0x90, 0x21, 0x01, 0x00, 0x48, 0x8D, 0x3D, 0x1C, 0xCE, 0x77, 0x02]),
    (TURN, &[0x48, 0x83, 0xEC, 0x78, 0x48, 0x8D, 0x44, 0x24, 0x70, 0x4C, 0x8D, 0x4C, 0x24, 0x68, 0x4C, 0x8D, 0x15, 0x2B, 0x62, 0xBC, 0x01]),
    (BEGIN, &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x78, 0x48, 0x89, 0xCF, 0x48, 0x8B, 0x0A, 0x31, 0xC0, 0x48, 0x85, 0xC9, 0x0F, 0x84]),
];

/// Two banks of jobs, how many are in each, and which one is written now; what the engine's functions go by while it records.
const BANKS: usize = 0x98F_C320;
const BANK_BYTES: usize = 0x1_A000;
const COUNTS: usize = 0x993_0320;
const WRITTEN: usize = 0x993_032C;
const RUNNING_BANK: usize = 0x993_0330;
const RUNNING_COUNT: usize = 0x993_0334;
const RUNNING_ASIDE: usize = 0x993_0500;
/// The table of what networks take their numbers from, and what the pass reads and writes.
const SLOTS: usize = 0x98F_B700;
const SLOT_BYTES: usize = 0x30;
const SLOTS_MOST: u32 = 0x40;
const TURNS: usize = 0x3EF_C9F0;
/// In the thread's own data: its context. In a context: what kind of list it has.
const CONTEXT: usize = 0x12A8;
const KIND: usize = 0x1_2295;

mod job {
    pub(super) const BYTES: usize = 0x68;
    pub(super) const MODEL: usize = 0;
    pub(super) const INPUT: usize = 0x10;
    pub(super) const OUTPUT: usize = 0x28;
    pub(super) const BEGUN: usize = 0x64;
}

/// Halves for every number: what a network says of its types.
const HALVES: u32 = 0x7_0007;
/// The most sources of numbers a job may have for us to see whether another one writes them.
const SOURCES: usize = 4;
const PROGRAM_MOST: usize = 1 << 16;
/// So many jobs are looked at.
const LOOKED: usize = 2 * JOBS;

static BASE: AtomicUsize = AtomicUsize::new(0);

unsafe fn get<T: Copy>(at: usize) -> T {
    // SAFETY: the caller's.
    unsafe { (at as *const T).read_unaligned() }
}

unsafe fn put<T>(at: usize, value: T) {
    // SAFETY: the caller's.
    unsafe { (at as *mut T).write_unaligned(value) }
}

macro_rules! engine {
    ($base:expr, $rva:expr, ($($t:ty),*) $(-> $r:ty)?, $($a:expr),*) => {
        std::mem::transmute::<usize, unsafe extern "system" fn($($t),*) $(-> $r)?>($base + $rva)($($a),*)
    };
}

extern "system" fn all(aside: u8) {
    let base = BASE.load(Relaxed);
    // SAFETY: the engine's call; what is not ours goes on to its function.
    unsafe {
        if !ours(base, aside) {
            engine!(base, ALL, (u8), aside);
        }
    }
}

/// `true`: nothing is left for the engine.
///
/// # Safety
/// Called where the engine records the jobs, on the thread that does; so with all below.
unsafe fn ours(base: usize, aside: u8) -> bool {
    let Some(r) = render::renderer() else { return false };
    // SAFETY: the engine's own data, as its function reads it.
    unsafe {
        if !r.characters_keep(|slot| get(base + SLOTS + slot as usize * SLOT_BYTES + 0x10)) {
            return false;
        }
        let bank = get::<u32>(base + WRITTEN) ^ 1;
        let thread = super::thread_block();
        if bank > 1 || thread == 0 {
            return false;
        }
        let jobs: u32 = get(base + COUNTS + bank as usize * 4);
        let context: usize = get(thread + CONTEXT);
        if jobs == 0 {
            return false;
        }
        if aside != 0 || context == 0 || !matches!(get::<u8>(context + KIND), 1 | 2) {
            count(0, jobs as usize);
            return false;
        }
        let first = base + BANKS + bank as usize * BANK_BYTES;
        let (places, taken) = take(base, first, (jobs as usize).min(BANK_BYTES / job::BYTES), |shape, key| r.character(&key, || shape.model()));
        let done = !taken.is_empty() && record(base, context, [bank, jobs], &places, &taken);
        let done = if done { taken.len() } else { 0 };
        count(done, jobs as usize - done);
        done == jobs as usize
    }
}

/// Begins the jobs as the engine does and records them.
unsafe fn record(base: usize, context: usize, [bank, jobs]: [u32; 2], places: &[usize], taken: &[Job]) -> bool {
    // SAFETY: the engine's functions, called as its own does it, with its own arguments.
    unsafe {
        put(base + RUNNING_ASIDE, 0u8);
        put(base + RUNNING_BANK, bank);
        put(base + RUNNING_COUNT, jobs);
        let commands = engine!(base, COMMANDS, (usize) -> usize, context);
        let banks = base + BANKS;
        engine!(base, TURN, (usize, *const usize, usize), context, &raw const banks, base + TURNS);
        // (Room in memory of the engine's, which it deals out anew for the jobs that are left.)
        let begun = places.iter().all(|&place| {
            let (mut scratch, mut small) = (0u32, 0u32);
            engine!(base, BEGIN, (usize, usize, *mut u32, *mut u32) -> u8, commands, place, &raw mut scratch, &raw mut small) != 0
        });
        let done = begun && render::record_characters(context, taken);
        if !done {
            places.iter().for_each(|place| put(place + job::BEGUN, 0u8));
        }
        done
    }
}

/// The jobs that go to ours, and where the engine has each.
unsafe fn take<M>(base: usize, first: usize, jobs: usize, mut find: impl FnMut(&Shape, Key) -> Option<M>) -> (Vec<usize>, Vec<Job<M>>) {
    let (mut places, mut taken) = (Vec::new(), Vec::new());
    // What the jobs before one read and write. (`None`: nobody knows of one of them, so none behind it is taken.)
    let mut before: Option<Vec<Spans>> = Some(Vec::new());
    for place in (0..jobs).map(|n| first + n * job::BYTES) {
        // SAFETY: the engine's jobs, as many as it says.
        unsafe {
            let there = |at: usize| get::<usize>(place + at) != 0;
            if !there(job::MODEL) || get::<u8>(place + job::BEGUN) != 0 || !there(job::INPUT) || !there(job::OUTPUT) {
                continue;
            }
            let spans = Spans::of(base, place);
            let apart = spans.as_ref().zip(before.as_ref()).is_some_and(|(spans, before)| before.iter().all(|b| b.apart(spans)));
            // (Asked for in any case: a network that waits for its tables has to be asked for to come to them.)
            if let Some(job) = resolve(base, place, &mut find).filter(|_| apart && taken.len() < JOBS) {
                places.push(place);
                taken.push(job);
            }
            before = before.zip(spans).filter(|(b, _)| b.len() < LOOKED).map(|(mut b, s)| {
                b.push(s);
                b
            });
        }
    }
    (places, taken)
}

unsafe fn resolve<M>(base: usize, place: usize, find: &mut impl FnMut(&Shape, Key) -> Option<M>) -> Option<Job<M>> {
    // SAFETY: a job of the engine's with a network and both views.
    unsafe {
        let (input, output) = (bytes_of(place + job::INPUT)?, bytes_of(place + job::OUTPUT)?);
        let shape = Shape::of(get(place + job::MODEL))?;
        let (first, table) = numbers(base, shape.numbers[0])?;
        let (second, weights) = numbers(base, shape.numbers[1])?;
        let key = Key { program: get(shape.program + 0x48), slots: [first, second], weights, table };
        Some(Job { model: find(&shape, key)?, input, output })
    }
}

/// The bytes a view of the engine's shows, to the end of its buffer.
unsafe fn bytes_of(view: usize) -> Option<Range> {
    // SAFETY: the caller's: a view, with its object and buffer or nothing in it.
    unsafe {
        let object: usize = get(view);
        let buffer: usize = if object == 0 { 0 } else { get(object + 8) };
        if buffer == 0 {
            return None;
        }
        let offset = u64::from(get::<u32>(view + 0x10) & 0x3FFF_FFFF);
        let bytes = u64::from(get::<u32>(buffer + 8)) * u64::from(get::<u16>(buffer + 0xC));
        let address: u64 = get(buffer + 0x18);
        let left = bytes.checked_sub(offset).filter(|&left| left != 0 && address != 0)?;
        Some(Range { address: address + offset, bytes: left })
    }
}

/// A place of the engine's table: its number with what is in it, and the bytes.
unsafe fn numbers(base: usize, slot: u32) -> Option<((u32, u64), Range)> {
    if slot >= SLOTS_MOST {
        return None;
    }
    let at = base + SLOTS + slot as usize * SLOT_BYTES;
    // SAFETY: the engine's table has so many places.
    let (asset, range) = unsafe { (get::<u64>(at + 0x10), bytes_of(at + 0x18)?) };
    (asset != 0).then_some(((slot, asset), range))
}

/// What a job reads and writes.
#[derive(Clone, Copy, Default)]
struct Spans {
    output: Range,
    input: Range,
    numbers: [Range; SOURCES],
}

impl Spans {
    unsafe fn of(base: usize, place: usize) -> Option<Spans> {
        // SAFETY: as for `resolve`.
        unsafe {
            let model: usize = get(place + job::MODEL);
            let said = |view: usize, at: usize| {
                let mut range = bytes_of(view)?;
                let [a, b] = get::<[u32; 2]>(model + at);
                if a.max(b) != 0 {
                    range.bytes = range.bytes.min(a.max(b).into());
                }
                Some(range)
            };
            let mut spans = Spans { input: said(place + job::INPUT, 0x40)?, output: said(place + job::OUTPUT, 0x48)?, ..Spans::default() };
            let ids: usize = get(model + 0x98);
            for (n, of) in spans.numbers.get_mut(..get::<u32>(model + 0x60) as usize)?.iter_mut().enumerate() {
                if ids == 0 {
                    return None;
                }
                *of = numbers(base, get(ids + 4 * n))?.1;
            }
            Some(spans)
        }
    }

    fn apart(&self, other: &Spans) -> bool {
        let meets = |output: &Range, of: &Spans| of.numbers.iter().chain([&of.input, &of.output]).any(|r| r.meets(output));
        !meets(&self.output, other) && !meets(&other.output, self)
    }
}

/// A network as the engine keeps it, if it has the shape of the one we know.
struct Shape {
    features: usize,
    program: usize,
    numbers: [u32; 2],
    scratch: u32,
    input: u32,
    output: u32,
}

impl Shape {
    unsafe fn of(model: usize) -> Option<Shape> {
        // SAFETY: the caller's: a network of the engine's.
        unsafe {
            // (Two parts: what makes the features, and the last one, behind which there is none.)
            let (features, last): (usize, usize) = (get(model + 0x10), get(model + 0x30));
            if features == 0 || last == 0 || get::<usize>(last + 0x20) != 0 {
                return None;
            }
            let program: usize = get(last);
            let (scratch, numbers): (usize, usize) = (get(model + 0x80), get(model + 0x98));
            let known = program != 0 && get::<u32>(model + 0x50) == HALVES && get::<u32>(model + 0x60) == 2 && scratch != 0 && numbers != 0;
            if !known || get::<[u32; 2]>(scratch) != [u32::MAX; 2] {
                return None;
            }
            Some(Shape { features, program, numbers: get(numbers), scratch: get(model + 0x54), input: get(model + 0x40), output: get(model + 0x48) })
        }
    }

    unsafe fn model(&self) -> Option<Model> {
        // SAFETY: from `of`; two pieces of the engine's program, each with its bytes.
        let piece = |at: usize| unsafe {
            let (bytes, from): (u32, usize) = (get(at + 0x10), get(at + 0x18));
            (from != 0 && bytes as usize <= PROGRAM_MOST).then(|| std::slice::from_raw_parts(from as *const u8, bytes as usize).to_vec())
        };
        Some(Model {
            features: piece(self.features)?,
            program: piece(self.program)?,
            scratch_halves: self.scratch as usize / 2,
            inputs: self.input / 2,
            outputs: self.output / 2,
        })
    }
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("LARP_CHARGRAPH_FUSE").is_ok_and(|v| v.trim() == "0") {
        tracing::info!("the engine: the characters' network stays the engine's (LARP_CHARGRAPH_FUSE=0)");
        return Ok(());
    }
    // SAFETY: by contract.
    unsafe {
        if let Some((rva, _)) = RELIED_ON.iter().find(|(rva, is)| std::slice::from_raw_parts((base + rva) as *const u8, is.len()) != *is) {
            return Err(format!("the engine: the characters' network: the code at +{rva:#x} is another"));
        }
        BASE.store(base, Relaxed);
        larp_loader::call_site(base + CALL, &IS, all as *const () as usize).map_err(|e| format!("the engine: the characters' network at +{CALL:#x}: {e}"))
    }
}

#[cfg(test)]
#[path = "characters_tests.rs"]
mod tests;
