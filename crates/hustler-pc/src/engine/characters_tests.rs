//! The engine's jobs as they lie in its memory, and against its program itself (`HUSTLER_TEST_PROGRAM`, only read).
use super::*;

/// The engine's data of the pass, made up: it begins at [`SLOTS`].
struct World {
    data: Vec<u64>,
    held: Vec<Box<[u32; 64]>>,
}

fn long(to: &mut [u32], at: usize, value: usize) {
    to[at / 4] = value as u32;
    to[at / 4 + 1] = (value as u64 >> 32) as u32;
}

impl World {
    fn new() -> World {
        World { data: vec![0; (RUNNING_ASIDE + 8 - SLOTS) / 8], held: Vec::new() }
    }

    fn base(&self) -> usize {
        self.data.as_ptr() as usize - SLOTS
    }

    fn hold(&mut self, words: [u32; 64]) -> usize {
        self.held.push(Box::new(words));
        self.held.last().unwrap().as_ptr() as usize
    }

    /// A view of `bytes` at `address`, shown from `offset` on.
    fn view(&mut self, at: usize, address: usize, bytes: u32, offset: u32) {
        let mut buffer = [0; 64];
        (buffer[2], buffer[3]) = (bytes / 2, 2);
        long(&mut buffer, 0x18, address);
        let mut object = [0; 64];
        long(&mut object, 8, self.hold(buffer));
        let object = self.hold(object);
        unsafe {
            put(at, object);
            put(at + 0x10, offset | 0xC000_0000);
        }
    }

    fn slot(&mut self, n: usize, asset: u64, address: usize) {
        let at = self.base() + SLOTS + n * SLOT_BYTES;
        unsafe { put(at + 0x10, asset) };
        self.view(at + 0x18, address, 4096, 0);
    }

    fn model(&mut self, numbers: [u32; 2]) -> usize {
        let blob = |program: u32| {
            let mut blob = [0; 64];
            (blob[4], blob[0x48 / 4]) = (64, program);
            blob
        };
        let (features, program) = (self.hold(blob(1)), self.hold(blob(2)));
        for at in [features, program] {
            unsafe { put(at + 0x18, at) };
        }
        let mut last = [0; 64];
        long(&mut last, 0, program);
        let mut model = [0; 64];
        long(&mut model, 0x10, features);
        long(&mut model, 0x30, self.hold(last));
        long(&mut model, 0x80, self.hold([u32::MAX; 64]));
        let mut ids = [0; 64];
        ids[..2].copy_from_slice(&numbers);
        long(&mut model, 0x98, self.hold(ids));
        (model[0x40 / 4], model[0x48 / 4], model[0x50 / 4], model[0x54 / 4], model[0x60 / 4]) = (318, 1024, HALVES, 8192, 2);
        self.hold(model)
    }

    fn job(&mut self, n: usize, model: usize, input: usize, output: usize) -> usize {
        let at = self.base() + BANKS + n * job::BYTES;
        unsafe { put(at, model) };
        self.view(at + job::INPUT, input, 512, 0);
        self.view(at + job::OUTPUT, output, 2048, 0);
        at
    }

    fn taken(&self, jobs: usize) -> Vec<usize> {
        let first = self.base() + BANKS;
        let (places, taken) = unsafe { take(self.base(), first, jobs, |_, _| Some(())) };
        assert_eq!(places.len(), taken.len());
        places.into_iter().map(|p| (p - first) / job::BYTES).collect()
    }
}

fn world() -> (World, usize) {
    let mut w = World::new();
    w.slot(3, 0x333, 0x10_0000);
    w.slot(5, 0x555, 0x20_0000);
    let model = w.model([3, 5]);
    (w, model)
}

#[test]
fn a_view_is_the_rest_of_its_buffer() {
    let mut w = World::new();
    let at = w.base() + SLOTS;
    let mut of = |address, offset| {
        w.view(at, address, 200, offset);
        unsafe { bytes_of(at) }
    };
    assert_eq!(of(0x5000, 0), Some(Range { address: 0x5000, bytes: 200 }));
    assert_eq!(of(0x5000, 64), Some(Range { address: 0x5040, bytes: 136 }));
    assert_eq!([of(0x5000, 200), of(0x5000, 201), of(0, 0)], [None; 3]);
    unsafe { put(at, 0usize) };
    assert_eq!(unsafe { bytes_of(at) }, None);
}

#[test]
fn a_job_says_which_network_and_where() {
    let (mut w, model) = world();
    let place = w.job(0, model, 0x30_0000, 0x40_0000);
    let mut seen = None;
    let job = unsafe { resolve(w.base(), place, &mut |shape, key| (seen = shape.model().map(|m| (m, key))).into()) };
    let job = job.expect("a job");
    assert_eq!((job.input, job.output), (Range { address: 0x30_0000, bytes: 512 }, Range { address: 0x40_0000, bytes: 2048 }));
    let (m, key) = seen.expect("a network");
    assert_eq!((m.inputs, m.outputs, m.scratch_halves, m.program.len(), m.features.len()), (159, 512, 4096, 64, 64));
    let range = |address| Range { address, bytes: 4096 };
    assert_eq!(key, Key { program: 2, slots: [(3, 0x333), (5, 0x555)], weights: range(0x20_0000), table: range(0x10_0000) });
}

#[test]
fn another_shape_is_left() {
    // (Types, sources of numbers, scratch, a part behind the last, a place past the table's end, an empty one.)
    let changes: [fn(&mut World, usize); 6] = [
        |_, m| unsafe { put(m + 0x50, 0x7_0006u32) },
        |_, m| unsafe { put(m + 0x60, 1u32) },
        |_, m| unsafe { put(get::<usize>(m + 0x80), 0u32) },
        |_, m| unsafe { put(get::<usize>(m + 0x30) + 0x20, 1usize) },
        |_, m| unsafe { put(get::<usize>(m + 0x98), SLOTS_MOST) },
        |w, _| unsafe { put(w.base() + SLOTS + 5 * SLOT_BYTES + 0x10, 0u64) },
    ];
    for (n, change) in changes.iter().enumerate() {
        let (mut w, model) = world();
        w.job(0, model, 0x30_0000, 0x40_0000);
        assert_eq!(w.taken(1), [0]);
        change(&mut w, model);
        assert_eq!(w.taken(1), [0; 0], "{n}");
    }
}

#[test]
fn jobs_that_meet_stay_in_the_engines_order() {
    let (mut w, model) = world();
    w.job(0, model, 0x30_0000, 0x40_0000);
    w.job(1, model, 0x30_0000, 0x41_0000);
    // Writes what one before it writes; reads what one before it writes; writes the numbers; and one that has nothing to do with them.
    w.job(2, model, 0x31_0000, 0x40_0200);
    w.job(3, model, 0x41_0100, 0x42_0000);
    w.job(4, model, 0x31_0000, 0x20_0800);
    assert_eq!(w.taken(5), [0, 1]);
    let (mut w, model) = world();
    w.job(0, model, 0x40_0100, 0x41_0000);
    w.job(1, model, 0x30_0000, 0x40_0000);
    w.job(2, model, 0x30_0000, 0x43_0000);
    assert_eq!(w.taken(3), [0, 2]);
}

#[test]
fn begun_and_unknown_jobs_are_left() {
    let (mut w, model) = world();
    let places: Vec<usize> = (0..40).map(|n| w.job(n, model, 0x30_0000, 0x40_0000 + n * 0x1000)).collect();
    unsafe {
        put(places[1] + job::BEGUN, 1u8);
        put(places[2], 0usize);
        put(places[3] + job::OUTPUT, 0usize);
    }
    assert_eq!(w.taken(6), [0, 4, 5]);
    // No more than there is room for.
    assert_eq!(w.taken(40).len(), JOBS);
    // Behind one that writes nobody knows where.
    unsafe { put(get::<usize>(places[4] + job::OUTPUT) + 8, 0usize) };
    assert_eq!(w.taken(40), [0]);
}

#[test]
#[ignore = "needs the game's program"]
fn the_games_program_is_the_one_this_goes_by() {
    let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
    let info = larp_pe::ImageInfo::parse(&file).unwrap();
    let at = |rva: usize, count: usize| {
        let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(rva as u32))).unwrap();
        &file[s.file_offset as usize + rva - s.rva as usize..][..count]
    };
    assert_eq!(at(CALL, 5), IS);
    assert!(RELIED_ON.iter().all(|&(rva, is)| at(rva, is.len()) == is));
    // The places of the jobs, as the code names them.
    let names = |of: usize, next: usize| next + i32::from_le_bytes(at(of, 4).try_into().unwrap()) as usize;
    assert_eq!(names(ALL + 0x17, ALL + 0x1B), RUNNING_ASIDE);
    assert_eq!(names(ALL + 0x6C, ALL + 0x70), WRITTEN);
    assert_eq!(names(ALL + 0x73, ALL + 0x77), BANKS);
    assert_eq!(names(ALL + 0x7D, ALL + 0x81), RUNNING_BANK);
    assert_eq!(names(ALL + 0x8A, ALL + 0x8E), RUNNING_COUNT);
    assert_eq!(BANKS + 0x3_4000, COUNTS);
}
