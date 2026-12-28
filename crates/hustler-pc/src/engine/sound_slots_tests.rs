//! The engine's sound with eight slots, without the engine: a stand-in for the functions ours calls. And with it, if `HUSTLER_TEST_PROGRAM` says where the
//! game's program is (it is only read): its own code for writers, waits and the mixer's end around ours, and its own two slots beside our eight.
//! (After larp-more-better's tests of the same.)
use std::sync::atomic::{AtomicBool, AtomicI64};
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};
use windows_sys::Win32::System::Threading::{CreateSemaphoreExW, ReleaseSemaphore, WaitForSingleObject};

use super::*;

const NAME: u32 = 0x1234_5678;
const BEGAN: u32 = 100;
const ROOM: usize = 0xA92_5000;

static ALONE: Mutex<()> = Mutex::new(());
/// The commands that ran: the number each carries, and the mixer's turns then.
static RAN: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
static BLOCKS: AtomicI64 = AtomicI64::new(0);
static SEMAPHORES: AtomicI64 = AtomicI64::new(0);
static BLOCKS_LEFT: AtomicI64 = AtomicI64::new(i64::MAX);
static BLOCKED: AtomicU64 = AtomicU64::new(0);
/// While nobody else mixes, a wait does.
static MIXES_ALONE: AtomicBool = AtomicBool::new(false);
static THE_MIXER: AtomicUsize = AtomicUsize::new(0);
static MIX: AtomicUsize = AtomicUsize::new(0);

fn mixed() -> &'static AtomicU32 {
    unsafe { &*((THE_MIXER.load(Relaxed) + MIXED) as *const AtomicU32) }
}

fn mix() {
    let consume: extern "system" fn(usize) = unsafe { std::mem::transmute(MIX.load(Relaxed)) };
    consume(THE_MIXER.load(Relaxed));
    mixed().fetch_add(1, Relaxed);
}

pub(super) unsafe fn alloc(layout: Layout) -> *mut u8 {
    room(layout.align(), layout.size())
}

pub(super) unsafe fn dealloc(at: *mut u8, _: Layout) {
    free(at);
}

/// (With its size in front, and something behind it that must stay.)
extern "system" fn room(_: usize, bytes: usize) -> *mut u8 {
    if BLOCKS_LEFT.fetch_sub(1, Relaxed) <= 0 {
        return null_mut();
    }
    BLOCKS.fetch_add(1, Relaxed);
    unsafe {
        let block = std::alloc::alloc(Layout::from_size_align(bytes + 32, 16).unwrap());
        block.write_bytes(0xA5, bytes + 32);
        block.cast::<usize>().write(bytes);
        block.add(16)
    }
}

extern "system" fn room_for(bytes: usize) -> *mut u8 {
    room(16, bytes)
}

extern "system" fn free(at: *mut u8) {
    unsafe {
        let block = at.sub(16);
        let bytes = block.cast::<usize>().read();
        assert!((0..16).all(|i| at.add(bytes + i).read() == 0xA5), "written past {bytes:#x} bytes");
        BLOCKS.fetch_sub(1, Relaxed);
        std::alloc::dealloc(block, Layout::from_size_align(bytes + 32, 16).unwrap());
    }
}

extern "system" fn make_semaphore(_: *const c_void, first: i32, most: i32, _: *const u16, flags: u32, access: u32) -> *mut c_void {
    assert_eq!((first, most, flags, access), (1, 0x7FFF, 0, 0x10_0002));
    SEMAPHORES.fetch_add(1, Relaxed);
    unsafe { CreateSemaphoreExW(null(), first, most, null(), flags, access) }
}

extern "system" fn close(handle: *mut c_void) -> i32 {
    SEMAPHORES.fetch_sub(1, Relaxed);
    unsafe { CloseHandle(handle) }
}

extern "system" fn waits(handle: *mut c_void, ms: u32) -> u32 {
    let free = || unsafe { WaitForSingleObject(handle, 0) } == 0;
    if free() {
        return 0;
    }
    BLOCKED.fetch_add(1, Relaxed);
    if MIXES_ALONE.load(Relaxed) {
        while !free() {
            mix();
        }
        return 0;
    }
    unsafe { WaitForSingleObject(handle, ms) }
}

extern "system" fn release(handle: *mut c_void, count: i32, before: *mut i32) -> i32 {
    unsafe { ReleaseSemaphore(handle, count, before) }
}

extern "system" fn wait_yes(handle: *mut c_void, ms: u32) -> u8 {
    (waits(handle, ms) == 0).into()
}

extern "system" fn release_some(handle: *mut c_void, count: i32) {
    release(handle, count, null_mut());
}

extern "C" fn copy(to: *mut u8, from: *const u8, bytes: usize) -> *mut u8 {
    unsafe { std::ptr::copy(from, to, bytes) };
    to
}

extern "system" fn run(_: usize, command: *const u32) {
    RAN.lock().unwrap().push((unsafe { command.add(1).read() }, mixed().load(Relaxed)));
}

extern "system" fn nothing() {}

extern "system" fn find(name: u32) -> u32 {
    unsafe { (0..writer_count()).find(|&i| (*writer_at(i)).name.load(Relaxed) == name).map_or(NOBODY, |i| i as u32) }
}

extern "system" fn make(name: u32, bytes: u32) -> u32 {
    unsafe {
        let writer = room_for(size_of::<Writer>()).cast::<Writer>();
        writer.cast::<u8>().write_bytes(0, size_of::<Writer>());
        for (slot, header) in (*writer).slots.iter().zip(&(*writer).headers) {
            header.semaphore.store(make_semaphore(null(), 1, 0x7FFF, null(), 0, 0x10_0002), Relaxed);
            slot.header.store(std::ptr::from_ref(header).cast_mut(), Relaxed);
            slot.data.store(room_for(bytes as usize), Relaxed);
            slot.room.store(bytes, Relaxed);
        }
        (*writer).name.store(name, Relaxed);
        (*writer).active.store(FIRST, Relaxed);
        let count = &*(at(WRITER_COUNT) as *const AtomicU16);
        let index = count.fetch_add(1, Relaxed);
        (*(at(WRITERS) as *const AtomicPtr<AtomicPtr<Writer>>)).load(Relaxed).add(index.into()).write(AtomicPtr::new(writer));
        index.into()
    }
}

extern "system" fn ends(mixer: usize) {
    unsafe {
        assert_eq!(((mixer + RUNS) as *const u8).read(), 1);
        for index in 0..writer_count() {
            let writer = writer_at(index);
            for (slot, header) in (*writer).slots.iter().zip(&(*writer).headers) {
                close(header.semaphore.load(Relaxed));
                free(slot.data.load(Relaxed));
            }
            free(writer.cast());
        }
        (*(at(WRITER_COUNT) as *const AtomicU16)).store(0, Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Program {
    StandIn,
    /// The game's, with its own two slots or with our eight.
    Games { eight: bool },
}

struct Rig {
    program: Program,
    base: usize,
    room: Vec<Box<[usize; 1024]>>,
    before: [i64; 2],
    _alone: MutexGuard<'static, ()>,
}

fn memory(bytes: usize) -> usize {
    let base = unsafe { VirtualAlloc(null(), bytes, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as usize;
    assert_ne!(base, 0);
    base
}

fn jump(from: usize, to: usize) {
    unsafe {
        (from as *mut [u8; 6]).write([0xFF, 0x25, 0, 0, 0, 0]);
        ((from + 6) as *mut usize).write_unaligned(to);
    }
}

/// The game's program as it lies in memory, without anything it needs from elsewhere.
fn games() -> usize {
    let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
    let info = larp_pe::ImageInfo::parse(&file).unwrap();
    let base = memory(info.size_of_image as usize);
    for s in &info.sections {
        let bytes = &file[s.file_offset as usize..][..s.file_size as usize];
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (base + s.rva as usize) as *mut u8, bytes.len()) };
    }
    base
}

impl Rig {
    fn new(program: Program) -> Rig {
        let alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
        let base = if program == Program::StandIn { memory(ROOM) } else { games() };
        BASE.store(base, Relaxed);
        let mut rig =
            Rig { program, base, room: (0..5).map(|_| Box::new([0; 1024])).collect(), before: [&BLOCKS, &SEMAPHORES].map(|n| n.load(Relaxed)), _alone: alone };
        match program {
            Program::StandIn => {
                for (rva, ours) in [
                    (FIND_WRITER, find as *const () as usize),
                    (MAKE_WRITER, make as *const () as usize),
                    (CLOSE, close as *const () as usize),
                    (WAIT, wait_yes as *const () as usize),
                    (RELEASE, release_some as *const () as usize),
                    (RUN, run as *const () as usize),
                    (SET_CURRENT, nothing as *const () as usize),
                    (END, ends as *const () as usize),
                ] {
                    jump(base + rva, ours);
                }
                unsafe { ((base + MAKE_SEMAPHORE) as *mut usize).write(make_semaphore as *const () as usize) };
            }
            Program::Games { eight } => {
                if eight {
                    unsafe { put_in(base) }.unwrap().unwrap();
                }
                rig.games_neighbours();
            }
        }
        [&COUNTS.handed_over, &COUNTS.saved, &COUNTS.waited, &COUNTS.waited_us, &COUNTS.longest_us, &COUNTS.most, &BLOCKED].iter().for_each(|n| n.store(0, Relaxed));
        RAN.lock().unwrap_or_else(PoisonError::into_inner).clear();
        rig.begin();
        rig
    }

    /// What the game's code calls outside of it, and its thread's own data.
    fn games_neighbours(&self) {
        let imports = [
            (MAKE_SEMAPHORE, make_semaphore as *const () as usize),
            (0x679_3B20, waits as *const () as usize),
            (0x679_3B08, release as *const () as usize),
            (0x679_39E0, close as *const () as usize),
            (0x679_4358, copy as *const () as usize),
        ];
        let quiet = nothing as *const () as usize;
        let functions = [
            (0x4D9_C130, free as *const () as usize),
            (0x4D9_C140, room as *const () as usize),
            (0x4F9_7130, room_for as *const () as usize),
            (RUN, run as *const () as usize),
            (0x4B40, quiet),
            (0x4D9_DAB0, quiet),
            (0x25A_F600, quiet),
            (0x43A_FE30, quiet),
            (0x43A_FE90, quiet),
            (0x43B_0030, quiet),
            (0x43B_00E0, quiet),
        ];
        unsafe {
            imports.iter().for_each(|(rva, to)| ((self.base + rva) as *mut usize).write(*to));
            functions.iter().for_each(|(rva, to)| jump(self.base + rva, *to));
            // (mov rax, gs:[58h]; mov rax, [rax]: the thread's block, which is ours here.)
            let mut load = [0x48, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0x66, 0x90];
            load[2..10].copy_from_slice(&(self.room[4].as_ptr() as usize).to_le_bytes());
            for rva in [SET_CURRENT, 0x4DC_BBE0, 0x4DC_BBF8] {
                let code = (self.base + rva) as *mut [u8; 12];
                assert_eq!(code.read(), [0x65, 0x48, 0x8B, 0x04, 0x25, 0x58, 0, 0, 0, 0x48, 0x8B, 0]);
                code.write(load);
            }
        }
    }

    /// A mixer that runs, a frame, and its context.
    fn begin(&mut self) {
        let [mixer, context, frame, table] = [0, 1, 2, 3].map(|i| self.room[i].as_mut_ptr() as usize);
        THE_MIXER.store(mixer, Relaxed);
        MIX.store(self.function(CONSUME, consume as *const () as usize), Relaxed);
        self.room[3] = Box::new([nothing as *const () as usize; 1024]);
        let functions = self.room[3].as_ptr() as usize;
        unsafe {
            (mixer as *mut usize).write(functions);
            ((mixer + RUNS) as *mut u8).write(1);
            ((context + FRAMES_NAME) as *mut u32).write(NAME);
            ((self.base + MIXER) as *mut usize).write(mixer);
            ((self.base + FRAME_CONTEXT) as *mut usize).write(context);
            // (An object of the engine's that is held twice, so that its end leaves it.)
            ((frame + 0x1858) as *mut u32).write(2);
            ((self.base + 0x9AE_9948) as *mut usize).write(frame + 0x1800);
            if self.program == Program::StandIn {
                ((self.base + WRITERS) as *mut usize).write(Box::leak(Box::new([0usize; 16])).as_ptr() as usize);
            }
        }
        let _ = table;
        mixed().store(BEGAN, Relaxed);
    }

    fn function(&self, rva: usize, ours: usize) -> usize {
        if self.program == Program::StandIn { ours } else { self.base + rva }
    }

    fn frames_writer(&self) -> u32 {
        let frame = self.room[2].as_ptr() as usize;
        let make: extern "system" fn(usize) = unsafe { std::mem::transmute(self.function(MAKE_FRAMES, make_frames as *const () as usize)) };
        make(frame);
        unsafe { ((frame + FRAMES_WRITER) as *const u32).read() }
    }

    fn wait(&self, writer: u32) {
        let wait: extern "system" fn(u32) = unsafe { std::mem::transmute(self.function(WAIT_FOR_SLOT, wait_for_slot as *const () as usize)) };
        wait(writer);
    }

    fn submit(&self, writer: u32, stamp: u32) {
        let submit: extern "system" fn(u32, u32) = unsafe { std::mem::transmute(self.function(SUBMIT, submit as *const () as usize)) };
        submit(writer, stamp);
    }

    fn write(&self, writer: u32, number: u32, kind: u32) {
        let now: extern "system" fn(u32) -> *const Slot = unsafe { std::mem::transmute(self.function(WRITTEN_NOW, written_now as *const () as usize)) };
        unsafe {
            let slot = &*now(writer);
            assert!(!slot.header().unwrap().is_ready(), "the mixer still has the slot");
            let written = slot.written.fetch_add(8, Relaxed);
            let command = slot.data.load(Relaxed).add(written as usize).cast::<u32>();
            command.write(8 << BYTES_SHIFT | kind);
            command.add(1).write(number);
        }
    }

    fn send(&self, writer: u32, number: u32, stamp: u32) {
        self.wait(writer);
        self.write(writer, number, 0);
        self.write(writer, u32::MAX, FILLS);
        self.submit(writer, stamp);
    }

    fn end(&self) {
        let mixer = THE_MIXER.load(Relaxed);
        if self.program == Program::StandIn {
            end(mixer);
        } else {
            let end: extern "system" fn() = unsafe { std::mem::transmute(self.base + 0x43A_F570) };
            end();
            unsafe { ((self.base + MIXER) as *mut usize).write(mixer) };
        }
        assert_eq!(unsafe { writer_count() }, 0);
        assert_eq!([&BLOCKS, &SEMAPHORES].map(|n| n.load(Relaxed)), self.before, "blocks, semaphores left behind");
        assert!(RING.writer.load(Relaxed).is_null());
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        MIXES_ALONE.store(false, Relaxed);
        BLOCKS_LEFT.store(i64::MAX, Relaxed);
        unsafe {
            if RING.detach() {
                RING.free();
            }
            VirtualFree(self.base as _, 0, MEM_RELEASE);
        }
    }
}

fn numbers() -> Vec<u32> {
    std::mem::take(&mut *RAN.lock().unwrap()).into_iter().map(|(number, _)| number).collect()
}

/// Frames of `ns` with the mixer's own clock beside them: a turn each 5 ms, and none each sixteenth time. How often a frame waited.
fn plays(rig: &Rig, writer: u32, ns: u64, frames: u32) -> u64 {
    MIXES_ALONE.store(true, Relaxed);
    let (mut now, mut turn) = (0, 0u64);
    let mut stamps = Vec::new();
    let before = BLOCKED.load(Relaxed);
    let mut until = |time: u64| {
        while turn * 5_000_000 <= time {
            if turn % 16 != 15 {
                mix();
            }
            turn += 1;
        }
    };
    for frame in 0..frames {
        rig.wait(writer);
        rig.write(writer, frame, frame % 3);
        until(now + ns * 6 / 10);
        stamps.push(mixed().load(Relaxed));
        rig.submit(writer, stamps[frame as usize]);
        now += ns;
        until(now);
    }
    until(now + 40_000_000);
    MIXES_ALONE.store(false, Relaxed);
    let ran = std::mem::take(&mut *RAN.lock().unwrap());
    let want: Vec<(u32, u32)> = stamps.iter().enumerate().map(|(i, stamp)| (i as u32, stamp + TURNS)).collect();
    assert_eq!(ran, want, "each once, in order, three turns behind its frame");
    BLOCKED.load(Relaxed) - before
}

fn eight_never_wait(program: Program) {
    let rig = Rig::new(program);
    let writer = rig.frames_writer();
    for fps in [60, 90, 120, 240] {
        assert_eq!(plays(&rig, writer, 1_000_000_000 / fps, 1000), 0, "{fps} pictures a second");
    }
    assert_eq!(COUNTS.handed_over.load(Relaxed), 4000);
    assert!(COUNTS.saved.load(Relaxed) > 0 && COUNTS.most.load(Relaxed) < SLOTS as u64);
    rig.end();
}

fn what_is_due_runs_in_order(program: Program) {
    let rig = Rig::new(program);
    let writer = rig.frames_writer();
    // One that is not old enough lets one through that need not be.
    rig.send(writer, 1, BEGAN);
    rig.send(writer, 2, 0);
    mix();
    assert_eq!(numbers(), [2]);
    (0..3).for_each(|_| mix());
    assert_eq!(numbers(), [1]);
    for start in (0..40).step_by(SLOTS) {
        let all: Vec<u32> = (start..start + SLOTS as u32).collect();
        all.iter().for_each(|&n| rig.send(writer, n, if n % 3 == 0 { 0 } else { n % 5 }));
        mix();
        assert_eq!(numbers(), all);
        rig.send(writer, 1000, 0);
        mix();
        assert_eq!(numbers(), [1000]);
    }
    rig.end();
}

fn numbers_go_round(program: Program) {
    let rig = Rig::new(program);
    let writer = rig.frames_writer();
    unsafe {
        // (On the same place: a number says it.)
        (*writer_at(writer as usize)).next.store(u32::MAX - 15, Relaxed);
    }
    for round in 0..8 {
        (0..5).for_each(|n| rig.send(writer, round * 5 + n, 0));
        mix();
        assert_eq!(numbers(), (round * 5..round * 5 + 5).collect::<Vec<_>>());
    }
    rig.end();
}

fn a_full_ring_waits_for_the_oldest(program: Program) {
    let rig = Rig::new(program);
    let writer = rig.frames_writer();
    (0..SLOTS as u32).for_each(|n| rig.send(writer, n, BEGAN + n));
    assert_eq!(BLOCKED.load(Relaxed), 0);
    MIXES_ALONE.store(true, Relaxed);
    rig.wait(writer);
    assert_eq!((numbers(), BLOCKED.load(Relaxed)), (vec![0], 1));
    rig.write(writer, 8, 0);
    rig.submit(writer, 0);
    mix();
    assert_eq!(numbers(), [1, 8]);
    rig.end();
}

fn without_room_there_are_two(program: Program, left: i64) {
    let mut rig = Rig::new(program);
    // (The writer itself and its two slots; then so many of ours.)
    BLOCKS_LEFT.store(3 + left, Relaxed);
    let writer = rig.frames_writer();
    BLOCKS_LEFT.store(i64::MAX, Relaxed);
    assert!(RING.writer.load(Relaxed).is_null());
    assert!(plays(&rig, writer, 8_000_000, 200) > 0);
    rig.end();
    // The next one has them again.
    rig.begin();
    let writer = rig.frames_writer();
    assert_eq!(plays(&rig, writer, 8_000_000, 200), 0);
    rig.end();
}

fn a_writer_and_a_mixer_at_once(program: Program) {
    const FRAMES: u32 = 20_000;
    let rig = Rig::new(program);
    let writer = rig.frames_writer();
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Relaxed) {
                mix();
            }
            (0..8).for_each(|_| mix());
        });
        for n in 0..FRAMES {
            rig.send(writer, n, mixed().load(Relaxed));
        }
        done.store(true, Relaxed);
    });
    assert_eq!(numbers(), (0..FRAMES).collect::<Vec<_>>());
    rig.end();
}

#[test]
fn eight_slots_never_make_a_frame_wait() {
    eight_never_wait(Program::StandIn);
}

#[test]
fn commands_run_in_order_when_they_are_due() {
    what_is_due_runs_in_order(Program::StandIn);
}

#[test]
fn the_numbers_of_slots_go_past_their_end() {
    numbers_go_round(Program::StandIn);
}

#[test]
fn all_eight_taken_waits() {
    a_full_ring_waits_for_the_oldest(Program::StandIn);
}

#[test]
fn a_writer_without_room_for_more_keeps_two() {
    [0, 1, 5].into_iter().for_each(|left| without_room_there_are_two(Program::StandIn, left));
}

#[test]
fn a_frame_and_the_mixer_at_the_same_time_lose_nothing() {
    a_writer_and_a_mixer_at_once(Program::StandIn);
}

/// Any other byte in what ours goes by, and nothing is changed.
#[test]
fn another_program_stays_as_it_is() {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let base = memory(ROOM);
    let all: Vec<(usize, &[u8])> = replaced().iter().map(|r| (r.0, r.1)).chain([(END_CALLED, &END_CALL[..])]).chain(RELIED_ON).collect();
    let read = |rva: usize, len: usize| unsafe { std::slice::from_raw_parts((base + rva) as *const u8, len) };
    for (rva, is) in &all {
        unsafe { std::ptr::copy_nonoverlapping(is.as_ptr(), (base + rva) as *mut u8, is.len()) };
    }
    for (rva, is) in &all {
        let last = (base + rva + is.len() - 1) as *mut u8;
        unsafe { *last ^= 1 };
        assert!(unsafe { put_in(base) }.unwrap().is_err(), "+{rva:#x}");
        unsafe { *last ^= 1 };
        assert!(all.iter().all(|(rva, is)| read(*rva, is.len()) == *is), "+{rva:#x}");
    }
    unsafe { put_in(base) }.unwrap().unwrap();
    assert!(replaced().iter().all(|r| read(r.0, 1) == [0xE9]) && read(END_CALLED, 5) != END_CALL);
    unsafe { VirtualFree(base as _, 0, MEM_RELEASE) };
}

#[test]
#[ignore = "needs the game's program"]
fn the_games_own_sound_works_with_eight() {
    let games = Program::Games { eight: true };
    eight_never_wait(games);
    what_is_due_runs_in_order(games);
    numbers_go_round(games);
    a_full_ring_waits_for_the_oldest(games);
    a_writer_and_a_mixer_at_once(games);
}

/// What the game does by itself: the same commands at the same turns, and frames that wait.
#[test]
#[ignore = "needs the game's program"]
fn the_games_own_two_make_frames_wait() {
    let rig = Rig::new(Program::Games { eight: false });
    let writer = rig.frames_writer();
    for fps in [30, 60, 90, 120] {
        let waited = plays(&rig, writer, 1_000_000_000 / fps, 1000);
        println!("{fps} pictures a second: {waited} of 1000 frames waited");
        assert!(fps < 90 || waited > 0, "{fps}");
    }
    rig.end();
}
