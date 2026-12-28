//! Eight places for a frame's sound commands instead of two.
//!
//! What a frame wants of the sound (play, stop, move, change a volume) goes into a place of the engine's, 64 KiB large, and the mixer takes it when three of
//! its turns have gone by, at least 15 ms. The frame's writer has two such places, and the thread waits for the older one when both are still the mixer's: a
//! short frame behind another, or a turn of the mixer that came late, makes the game wait for the sound. Here the writer that belongs to the frame has
//! eight. The order, the three turns and the commands stay as they are, and so do the two places of every other writer.
//!
//! The mixer goes through the places in a function that knows of two, so the five functions that touch them are ours: who makes the frame's writer, who waits
//! for a place, who hands one over, who asks which one is written, and the mixer's walk. The end of the mixer frees what we added.
//!
//! From larp-more-better 0.9.0 (`audio_cmd_ring.rs`, GPL-3.0-or-later). `LARP_AUDIO_RING_8=0`: the engine keeps its two.
use std::alloc::Layout;
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI32, AtomicPtr, AtomicU8, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering::*, fence};
use std::time::Instant;

#[cfg(not(test))]
use std::alloc::{alloc, dealloc};
#[cfg(test)]
use tests::{alloc, dealloc};

const SLOTS: usize = 8;
const ENGINES: usize = 2;
const ADDED: usize = SLOTS - ENGINES;
const SLOT_BYTES: u32 = 0x1_0000;
const SLOT: Layout = match Layout::from_size_align(SLOT_BYTES as usize, 16) {
    Ok(layout) => layout,
    Err(_) => panic!("a slot has a layout"),
};
/// So many turns of the mixer go by before it takes a slot.
const TURNS: u32 = 3;
/// The slot a new writer begins with.
const FIRST: i32 = 1;
const NOBODY: u32 = u32::MAX;
/// A wait longer than this is one somebody could notice.
const LONG_US: u64 = 100;

/// A command: its bytes are in the upper bits of its first word, its kind in the lowest three. The last kind only fills room.
const BYTES_SHIFT: u32 = 22;
const FILLS: u32 = 7;

const MIXER: usize = 0xA92_4088;
const FRAME_CONTEXT: usize = 0x9F1_3F20;
const WRITERS: usize = 0x9AE_9950;
const WRITER_COUNT: usize = 0x9AE_9958;
/// In the mixer: its turns so far; that it runs.
const MIXED: usize = 0x1548;
const RUNS: usize = 0x1555;
/// The name of the frame's writer in the frame's context, and its number in the frame.
const FRAMES_NAME: usize = 0x1128;
const FRAMES_WRITER: usize = 0x112C;

const MAKE_FRAMES: usize = 0x5CC_ABB0;
const WAIT_FOR_SLOT: usize = 0x3A_80B0;
const SUBMIT: usize = 0x3E_1500;
const WRITTEN_NOW: usize = 0x4DC_BC10;
const CONSUME: usize = 0x43A_6B40;
const END_CALLED: usize = 0x43A_F57B;
const END_CALL: [u8; 5] = [0xE8, 0xB0, 0x06, 0x00, 0x00];

const FIND_WRITER: usize = 0x4E5_2B80;
const MAKE_WRITER: usize = 0x1D1_B800;
const MAKE_SEMAPHORE: usize = 0x679_3AC8;
const CLOSE: usize = 0x153_4710;
const WAIT: usize = 0x22_5110;
const RELEASE: usize = 0x4DA_A220;
const RUN: usize = 0x4EE_D290;
const SET_CURRENT: usize = 0x3A_80E0;
const END: usize = 0x43A_FC30;

/// The engine's code that ours goes by without replacing it: how old a slot has to be, how its parts are laid out, how its semaphores are made, and what it calls.
const RELIED_ON: [(usize, &[u8]); 14] = [
    (0x43A_6BE6, &[0x83, 0xC1, 0x03, 0x39, 0xC8, 0x72, 0x75]),
    (0x43A_6C9F, &[0x83, 0xC1, 0x03, 0x39, 0xC8, 0x72, 0x75]),
    (0x3E_155C, &[0x83, 0xE2, 0xFE]),
    (FIND_WRITER, &[0x0F, 0xB7, 0x15, 0xD1, 0x6D, 0xC9, 0x04]),
    (MAKE_WRITER, &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28]),
    (
        0x5A5_8558,
        &[
            0x31, 0xDB, 0xBD, 0xE8, 0x03, 0x00, 0x00, 0xB8, 0x7F, 0x00, 0x00, 0x00, 0x48, 0x89, 0xCE, 0x48, 0x89, 0x41, 0x10, 0x48, 0xBF, 0x00, 0x00, 0x00, 0x00,
            0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x89, 0x79, 0x08, 0x89, 0x59, 0x18, 0x89, 0x69, 0x24, 0x88, 0x59, 0x28, 0x89, 0x59, 0x2C, 0x89, 0x59, 0x30, 0xB9, 0x01,
            0x00, 0x00, 0x00,
        ],
    ),
    (
        0x4E5_2B30,
        &[
            0x8B, 0x44, 0x24, 0x28, 0x48, 0x89, 0x51, 0x08, 0x44, 0x89, 0x41, 0x10, 0xC7, 0x41, 0x18, 0x00, 0x00, 0x00, 0x00, 0x4C, 0x89, 0x09, 0x89, 0x41, 0x20,
            0xC3,
        ],
    ),
    (
        0x166_2437,
        &[
            0x31, 0xC9, 0x41, 0xB8, 0xFF, 0x7F, 0x00, 0x00, 0x45, 0x31, 0xC9, 0xC7, 0x44, 0x24, 0x28, 0x02, 0x00, 0x10, 0x00, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00,
            0x00, 0x00, 0x89, 0xF2, 0xFF, 0x15, 0x6E, 0x16, 0x13, 0x05,
        ],
    ),
    (CLOSE, &[0x48, 0xFF, 0x25, 0xC9, 0xF2, 0x25, 0x05]),
    (WAIT, &[0x48, 0x83, 0xEC, 0x28, 0x83, 0xFA, 0xFF]),
    (RELEASE, &[0xE9, 0x0B, 0xD1, 0x25, 0xFB]),
    (RUN, &[0x8B, 0x02, 0x41, 0x89, 0xC0, 0x41, 0x83, 0xE0, 0x07]),
    (SET_CURRENT + 0xC, &[0x89, 0x88, 0xDC, 0x10, 0x00, 0x00]),
    (END, &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x80, 0xB9, 0x55, 0x15, 0x00, 0x00, 0x01]),
];

/// The functions ours take the place of, by their first bytes.
fn replaced() -> [(usize, &'static [u8], usize); 5] {
    [
        (MAKE_FRAMES, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x83, 0x3D, 0xCA, 0x94, 0xC5, 0x04, 0x00], make_frames as *const () as usize),
        (WAIT_FOR_SLOT, &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x83, 0x3D, 0xCC, 0xBF, 0x57, 0x0A, 0x00, 0x74, 0x18], wait_for_slot as *const () as usize),
        (SUBMIT, &[0x83, 0xF9, 0xFF, 0x74, 0x66, 0x48, 0x8B, 0x05, 0x44, 0x84, 0x70, 0x09], submit as *const () as usize),
        (WRITTEN_NOW, &[0x85, 0xC9, 0x78, 0x1F, 0x48, 0x8B, 0x05, 0x35, 0xDD, 0xD1, 0x04], written_now as *const () as usize),
        (
            CONSUME,
            &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x66, 0x83, 0x3D, 0x05, 0x2E, 0x74, 0x05, 0x00],
            consume as *const () as usize,
        ),
    ]
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static RING: Ring = Ring::new();
static COUNTS: Counts = Counts::new();

fn at(rva: usize) -> usize {
    BASE.load(Relaxed) + rva
}

/// Calls a function of the engine's.
macro_rules! engine {
    ($rva:expr, ($($t:ty),*) $(-> $r:ty)?, $($a:expr),*) => {
        std::mem::transmute::<usize, unsafe extern "system" fn($($t),*) $(-> $r)?>(at($rva))($($a),*)
    };
}

/// What a slot has beside its bytes, as the engine lays it out.
#[repr(C)]
struct Header {
    /// Free as long as nobody has the slot.
    semaphore: AtomicPtr<c_void>,
    lock: UnsafeCell<[u32; 8]>,
    ready: AtomicU8,
    /// The mixer's turns when it was handed over (0: it may go before others that are not old enough), and its number.
    stamp: AtomicU32,
    sequence: AtomicU32,
}

impl Header {
    const fn new() -> Header {
        Header { semaphore: AtomicPtr::new(null_mut()), lock: UnsafeCell::new([0; 8]), ready: AtomicU8::new(0), stamp: AtomicU32::new(0), sequence: AtomicU32::new(0) }
    }

    /// As the engine makes its own.
    ///
    /// # Safety
    /// Nobody uses it.
    unsafe fn open(&self) -> bool {
        type Make = unsafe extern "system" fn(*const c_void, i32, i32, *const u16, u32, u32) -> *mut c_void;
        // SAFETY: the engine's import, called with what it gives it itself.
        unsafe {
            let make = (at(MAKE_SEMAPHORE) as *const Make).read();
            let semaphore = make(null(), 1, 0x7FFF, null(), 0, 0x10_0002);
            self.lock.get().write([0, u32::MAX, 0x7F, 0, 0, 0, 0, 1000]);
            self.ready.store(0, Relaxed);
            self.stamp.store(0, Relaxed);
            self.sequence.store(0, Relaxed);
            self.semaphore.store(semaphore, Relaxed);
            !semaphore.is_null()
        }
    }

    /// # Safety
    /// As above.
    unsafe fn close(&self) {
        let semaphore = self.semaphore.swap(null_mut(), Relaxed);
        if !semaphore.is_null() {
            // SAFETY: made above, and nobody waits for it.
            unsafe { engine!(CLOSE, (*mut c_void) -> i32, semaphore) };
        }
        self.ready.store(0, Relaxed);
    }

    fn is_ready(&self) -> bool {
        self.ready.load(Acquire) & 1 != 0
    }

    fn is_due(&self, mixed: u32) -> bool {
        self.stamp.load(Relaxed).wrapping_add(TURNS) <= mixed
    }
}

/// A slot, as the engine lays it out.
#[repr(C)]
struct Slot {
    header: AtomicPtr<Header>,
    data: AtomicPtr<u8>,
    room: AtomicU32,
    owns: AtomicU8,
    written: AtomicU32,
    most: AtomicU32,
    name: AtomicU32,
}

impl Slot {
    const fn new() -> Slot {
        Slot {
            header: AtomicPtr::new(null_mut()),
            data: AtomicPtr::new(null_mut()),
            room: AtomicU32::new(0),
            owns: AtomicU8::new(0),
            written: AtomicU32::new(0),
            most: AtomicU32::new(0),
            name: AtomicU32::new(0),
        }
    }

    fn open(&self, header: &Header, name: u32) -> bool {
        // SAFETY: a size that is not nought.
        let data = unsafe { alloc(SLOT) };
        self.data.store(data, Relaxed);
        self.room.store(SLOT_BYTES, Relaxed);
        self.owns.store(0, Relaxed);
        self.written.store(0, Relaxed);
        self.most.store(0, Relaxed);
        self.name.store(name, Relaxed);
        self.header.store(std::ptr::from_ref(header).cast_mut(), Release);
        !data.is_null()
    }

    /// # Safety
    /// Nobody uses it, and it was opened here.
    unsafe fn close(&self) {
        let data = self.data.swap(null_mut(), Relaxed);
        if !data.is_null() {
            // SAFETY: from `open`.
            unsafe { dealloc(data, SLOT) };
        }
        self.header.store(null_mut(), Relaxed);
        self.written.store(0, Relaxed);
    }

    /// # Safety
    /// The writer it is of is alive.
    unsafe fn header(&self) -> Option<&Header> {
        // SAFETY: the caller's.
        unsafe { self.header.load(Acquire).as_ref() }
    }
}

/// Who writes commands, as the engine lays it out.
#[repr(C)]
struct Writer {
    slots: [Slot; ENGINES],
    headers: [Header; ENGINES],
    name: AtomicU32,
    unused: u32,
    active: AtomicI32,
    next: AtomicU32,
    taken: AtomicU32,
}

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<Slot>() == 0x28 && offset_of!(Slot, owns) == 0x14 && offset_of!(Slot, written) == 0x18 && offset_of!(Slot, name) == 0x20);
    assert!(size_of::<Header>() == 0x38 && offset_of!(Header, ready) == 0x28 && offset_of!(Header, stamp) == 0x2C && offset_of!(Header, sequence) == 0x30);
    assert!(size_of::<Writer>() == 0xD8 && offset_of!(Writer, headers) == 0x50 && offset_of!(Writer, name) == 0xC0);
    assert!(offset_of!(Writer, active) == 0xC8 && offset_of!(Writer, next) == 0xCC && offset_of!(Writer, taken) == 0xD0);
    assert!(SLOTS.is_power_of_two());
};

/// The eight of the frame's writer: its own two, then ours. A slot's number says its place.
struct Ring {
    writer: AtomicPtr<Writer>,
    slots: [AtomicPtr<Slot>; SLOTS],
    added: [Slot; ADDED],
    headers: [Header; ADDED],
}

// SAFETY: what is in a cell is written before anybody else has the ring.
unsafe impl Sync for Ring {}

impl Ring {
    const fn new() -> Ring {
        Ring {
            writer: AtomicPtr::new(null_mut()),
            slots: [const { AtomicPtr::new(null_mut()) }; SLOTS],
            added: [const { Slot::new() }; ADDED],
            headers: [const { Header::new() }; ADDED],
        }
    }

    fn is_of(&self, writer: *const Writer) -> bool {
        !writer.is_null() && self.writer.load(Acquire).cast_const() == writer
    }

    fn place(sequence: u32) -> usize {
        sequence.wrapping_add(FIRST as u32) as usize % SLOTS
    }

    /// Gives a writer its six more. `false`: it is not new, somebody has them, or there is no memory.
    ///
    /// # Safety
    /// A writer of the engine's, made just now.
    unsafe fn attach(&self, writer: *mut Writer, name: u32) -> bool {
        // SAFETY: the caller's; ours are nobody's as long as no writer has them.
        unsafe {
            let new = (*writer).next.load(Relaxed) == 0 && (*writer).active.load(Relaxed) == FIRST;
            if !new || !self.writer.load(Acquire).is_null() {
                return false;
            }
            if !self.added.iter().zip(&self.headers).all(|(slot, header)| header.open() && slot.open(header, name)) {
                self.free();
                return false;
            }
            for (place, slot) in self.slots.iter().zip((*writer).slots.iter().chain(&self.added)) {
                place.store(std::ptr::from_ref(slot).cast_mut(), Relaxed);
            }
            self.writer.store(writer, Release);
            true
        }
    }

    fn detach(&self) -> bool {
        !self.writer.swap(null_mut(), SeqCst).is_null()
    }

    /// # Safety
    /// No writer has them.
    unsafe fn free(&self) {
        for (slot, header) in self.added.iter().zip(&self.headers) {
            // SAFETY: the caller's.
            unsafe {
                header.close();
                slot.close();
            }
        }
        self.slots.iter().for_each(|place| place.store(null_mut(), Relaxed));
    }

    /// # Safety
    /// This and the next three: a writer has the ring.
    unsafe fn ready(&self, place: usize) -> Option<&Header> {
        // SAFETY: the caller's.
        unsafe { self.slots[place].load(Relaxed).as_ref()?.header() }.filter(|h| h.is_ready())
    }

    /// The places that are ready, a bit each.
    unsafe fn all_ready(&self) -> u32 {
        // SAFETY: the caller's.
        (0..SLOTS).filter(|&place| unsafe { self.ready(place) }.is_some()).fold(0, |all, place| all | 1 << place)
    }

    /// The number of the slot that was handed over first of those that are ready.
    unsafe fn oldest(&self) -> Option<u32> {
        // SAFETY: the caller's.
        let numbers = (0..SLOTS).filter_map(|place| unsafe { self.ready(place) }).map(|h| h.sequence.load(Relaxed));
        numbers.reduce(|a, b| if (b.wrapping_sub(a) as i32) < 0 { b } else { a })
    }

    /// Whether the engine's two would both be the mixer's still.
    unsafe fn two_are_taken(&self, next: u32) -> bool {
        let before = next.wrapping_sub(ENGINES as u32);
        // SAFETY: the caller's.
        unsafe { self.ready(Self::place(before)) }.is_some_and(|h| h.sequence.load(Relaxed) == before)
    }
}

struct Counts {
    handed_over: AtomicU64,
    /// Frames that would have waited with two, frames that waited, and for how long.
    saved: AtomicU64,
    waited: AtomicU64,
    waited_us: AtomicU64,
    longest_us: AtomicU64,
    most: AtomicU64,
}

impl Counts {
    const fn new() -> Counts {
        Counts {
            handed_over: AtomicU64::new(0),
            saved: AtomicU64::new(0),
            waited: AtomicU64::new(0),
            waited_us: AtomicU64::new(0),
            longest_us: AtomicU64::new(0),
            most: AtomicU64::new(0),
        }
    }
}

/// For the log; nothing without the eight.
pub(crate) fn line() -> Option<String> {
    let n = |c: &AtomicU64| c.load(Relaxed);
    let c = &COUNTS;
    if n(&c.handed_over) == 0 {
        return None;
    }
    Some(format!(
        "sound: {} frames handed over their commands; {} found the engine's two slots taken, {} waited with the eight ({} us in all, {} at the longest); at most {} were the mixer's at once",
        n(&c.handed_over),
        n(&c.saved),
        n(&c.waited),
        n(&c.waited_us),
        n(&c.longest_us),
        n(&c.most)
    ))
}

/// # Safety
/// The program is mapped; so with all below.
unsafe fn mixer() -> usize {
    // SAFETY: the engine's own place.
    unsafe { (*(at(MIXER) as *const AtomicUsize)).load(Relaxed) }
}

unsafe fn writer_count() -> usize {
    // SAFETY: as above.
    unsafe { (*(at(WRITER_COUNT) as *const AtomicU16)).load(Relaxed) }.into()
}

unsafe fn writer_at(index: usize) -> *mut Writer {
    // SAFETY: as above; the caller has the number of a writer.
    unsafe {
        let all = (*(at(WRITERS) as *const AtomicPtr<AtomicPtr<Writer>>)).load(Relaxed);
        (*all.add(index)).load(Relaxed)
    }
}

unsafe fn being_written(writer: *mut Writer) -> *mut Slot {
    // SAFETY: a writer of the engine's.
    unsafe {
        if RING.is_of(writer) {
            RING.slots[Ring::place((*writer).next.load(Acquire))].load(Relaxed)
        } else {
            writer.cast::<Slot>().offset((*writer).active.load(Relaxed) as isize)
        }
    }
}

extern "system" fn written_now(index: i32) -> *mut Slot {
    // SAFETY: the engine asks with a writer's number, or a negative one.
    usize::try_from(index).map_or(null_mut(), |index| unsafe { being_written(writer_at(index)) })
}

extern "system" fn make_frames(frame: usize) {
    // SAFETY: the engine's call, with the frame; its functions with the arguments it gives them.
    unsafe {
        if mixer() == 0 {
            return;
        }
        let context = (at(FRAME_CONTEXT) as *const usize).read();
        let name = ((context + FRAMES_NAME) as *const u32).read();
        if engine!(FIND_WRITER, (u32) -> u32, name) != NOBODY {
            return;
        }
        let index = engine!(MAKE_WRITER, (u32, u32) -> u32, name, SLOT_BYTES);
        let attached = RING.attach(writer_at(index as usize), name);
        ((frame + FRAMES_WRITER) as *mut u32).write(index);
        if attached {
            tracing::info!("the engine: the frame's sound commands have {SLOTS} slots");
        } else {
            tracing::warn!("the engine: the frame's sound commands keep their {ENGINES} slots: the writer was not new, or there was no memory");
        }
    }
}

extern "system" fn wait_for_slot(index: i32) {
    // SAFETY: as above.
    unsafe {
        if mixer() == 0 {
            return;
        }
        if let Some(header) = written_now(index).as_ref().and_then(|slot| slot.header()) {
            let writer = writer_at(index as usize);
            let frames = RING.is_of(writer);
            if frames && RING.two_are_taken((*writer).next.load(Relaxed)) {
                COUNTS.saved.fetch_add(1, Relaxed);
            }
            let began = Instant::now();
            engine!(WAIT, (*mut c_void, u32) -> u8, header.semaphore.load(Relaxed), u32::MAX);
            let us = began.elapsed().as_micros() as u64;
            if frames && us > LONG_US {
                COUNTS.waited.fetch_add(1, Relaxed);
                COUNTS.waited_us.fetch_add(us, Relaxed);
                COUNTS.longest_us.fetch_max(us, Relaxed);
            }
        }
        engine!(SET_CURRENT, (u32), NOBODY);
    }
}

extern "system" fn submit(index: u32, stamp: u32) {
    if index == NOBODY {
        return;
    }
    // SAFETY: as above; the slot is the calling thread's until it says it is ready.
    unsafe {
        let writer = writer_at(index as usize);
        let Some(header) = being_written(writer).as_ref().and_then(|slot| slot.header()) else { return };
        let writer = &*writer;
        let sequence = writer.next.load(Relaxed);
        header.stamp.store(stamp, Relaxed);
        header.sequence.store(sequence, Relaxed);
        writer.next.store(sequence.wrapping_add(1), Release);
        fence(SeqCst);
        header.ready.store(1, Release);
        if RING.is_of(writer) {
            COUNTS.handed_over.fetch_add(1, Relaxed);
            COUNTS.most.fetch_max(RING.all_ready().count_ones().into(), Relaxed);
        } else {
            writer.active.store(writer.active.load(Relaxed).wrapping_add(1) % ENGINES as i32, Relaxed);
        }
    }
}

extern "system" fn consume(mixer: usize) {
    // SAFETY: as above; the mixer's thread.
    unsafe {
        let mut index = 0;
        while index < writer_count() {
            let writer = &*writer_at(index);
            if RING.is_of(writer) {
                consume_eight(mixer, writer);
            } else {
                consume_two(mixer, writer);
            }
            index += 1;
        }
    }
}

/// No more than eight in a turn, however fast more come.
unsafe fn consume_eight(mixer: usize, writer: &Writer) {
    let mut left = SLOTS;
    while left > 0 {
        // SAFETY: the caller's.
        let taken = unsafe { take_ready(mixer, writer, left) };
        if taken == 0 {
            return;
        }
        left -= taken;
    }
}

unsafe fn take_ready(mixer: usize, writer: &Writer, most: usize) -> usize {
    // SAFETY: the caller's.
    unsafe {
        // (Until it is the same twice: a slot that is seen has all before it seen too.)
        let mut ready = RING.all_ready();
        loop {
            let again = RING.all_ready();
            if again == ready {
                break;
            }
            ready = again;
        }
        let Some(oldest) = RING.oldest() else { return 0 };
        let mut taken = 0;
        for age in 0..SLOTS as u32 {
            let place = Ring::place(oldest.wrapping_add(age));
            if ready & 1 << place != 0 && taken < most && take(mixer, writer, &*RING.slots[place].load(Relaxed)) {
                taken += 1;
            }
        }
        taken
    }
}

/// As the engine does it.
unsafe fn consume_two(mixer: usize, writer: &Writer) {
    // SAFETY: the caller's.
    unsafe {
        let [first, second] = writer.slots.each_ref();
        let number = |slot: &Slot| slot.header().map_or(0, |h| h.sequence.load(Relaxed));
        let in_order = if number(second) < number(first) { [second, first] } else { [first, second] };
        for slot in in_order {
            take(mixer, writer, slot);
        }
    }
}

unsafe fn take(mixer: usize, writer: &Writer, slot: &Slot) -> bool {
    // SAFETY: the caller's; a slot that is ready is the mixer's.
    unsafe {
        let mixed = (*((mixer + MIXED) as *const AtomicU32)).load(Relaxed);
        let Some(header) = slot.header().filter(|h| h.is_ready() && h.is_due(mixed)) else { return false };
        writer.taken.store(header.sequence.load(Relaxed), Relaxed);
        let mut at_byte = 0u32;
        while at_byte < slot.written.load(Relaxed) {
            let command = slot.data.load(Relaxed).add(at_byte as usize).cast::<u32>();
            let first = command.read();
            if first >> BYTES_SHIFT == 0 {
                break;
            }
            at_byte = at_byte.wrapping_add(first >> BYTES_SHIFT);
            if first & FILLS != FILLS {
                engine!(RUN, (usize, *mut u32), mixer, command);
            }
        }
        slot.written.store(0, Relaxed);
        header.ready.store(0, Release);
        engine!(RELEASE, (*mut c_void, i32), header.semaphore.load(Relaxed), 1);
        true
    }
}

extern "system" fn end(mixer: usize) {
    // SAFETY: the engine's call; behind its own end nobody has a slot.
    unsafe {
        let detached = ((mixer + RUNS) as *const u8).read() == 1 && RING.detach();
        engine!(END, (usize), mixer);
        if detached {
            RING.free();
        }
    }
}

/// `Err`: some of the engine's code is changed, some is not, and it cannot be put back: the game must not run.
///
/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("LARP_AUDIO_RING_8").is_ok_and(|v| v.trim() == "0") {
        tracing::info!("the engine: the frame's sound commands keep their {ENGINES} slots (LARP_AUDIO_RING_8=0)");
        return Ok(());
    }
    // SAFETY: by contract.
    if let Err(why) = unsafe { put_in(base) }? {
        super::or_without(Err(format!("eight slots for the frame's sound commands: {why}")));
    }
    Ok(())
}

/// # Safety
/// As above.
unsafe fn put_in(base: usize) -> Result<Result<(), String>, String> {
    // SAFETY: by contract.
    let code = |rva: usize, len: usize| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, len) };
    let ours = replaced();
    let changed = || ours.iter().map(|&(rva, is, _)| (rva, is)).chain([(END_CALLED, &END_CALL[..])]);
    if let Some((rva, _)) = changed().chain(RELIED_ON).find(|&(rva, is)| code(rva, is.len()) != is) {
        return Ok(Err(format!("the code at +{rva:#x} is another")));
    }
    BASE.store(base, Release);
    // SAFETY: whole functions and a call, with the same signatures; nothing runs yet.
    let done = unsafe {
        ours.iter()
            .try_for_each(|&(rva, is, with)| larp_loader::replace(base + rva, is, with))
            .and_then(|()| larp_loader::call_site(base + END_CALLED, &END_CALL, end as *const () as usize))
    };
    let Err(why) = done else { return Ok(Ok(())) };
    for (rva, is) in changed() {
        let now = code(rva, is.len()).to_vec();
        if now != is {
            // SAFETY: the engine's own bytes back; nothing runs yet.
            unsafe { larp_loader::patch(base + rva, &now, is) }.map_err(|e| format!("the engine's sound at +{rva:#x} is half changed: {why}; {e}"))?;
        }
    }
    Ok(Err(why.to_string()))
}

#[cfg(test)]
#[path = "sound_slots_tests.rs"]
mod tests;
