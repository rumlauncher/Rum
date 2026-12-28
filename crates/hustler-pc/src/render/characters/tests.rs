//! Networks of the engine's shape with numbers of ours: what is taken for one, what is not, and each followed step by step, for the card to be compared with
//! (that is in the recorder's tests). After larp-more-better's tests of the same.
use super::plan::{self, Features, Step};
use super::*;

const SMALL: u32 = 440;
const GATHERED: [u32; 8] = [52, 56, 52, 56, 52, 56, 56, 57];
const WIDTHS: [u32; 8] = [1932, 1932, 1932, 1932, 1932, 1932, 1932, 1938];
const OUTPUTS: u32 = 15_462;
const OUTPUT_IDS: u32 = 1760;
const HEADER: usize = 40;
const INPUTS: usize = 159;
const CONSTANTS: usize = 35;

struct Sizes {
    encode: [u32; 8],
    side: [u32; 8],
    joined: [u32; 4],
    joined_side: [u32; 4],
    deep: [u32; 2],
    turn: [u32; 2],
}

const SIZES: [Sizes; 2] = [
    Sizes {
        encode: [40, 56, 40, 48, 40, 36, 52, 48],
        side: [80, 128, 116, 108, 64, 44, 52, 60],
        joined: [76, 60, 56, 96],
        joined_side: [120, 112, 60, 40],
        deep: [56, 120],
        turn: [48, 120],
    },
    Sizes {
        encode: [32, 44, 40, 52, 44, 40, 40, 48],
        side: [104, 128, 64, 84, 76, 52, 60, 52],
        joined: [40, 72, 68, 76],
        joined_side: [76, 120, 52, 52],
        deep: [44, 108],
        turn: [40, 112],
    },
];

struct Assembler {
    steps: Vec<(u8, Step)>,
    scratch: u32,
    weights: u32,
}

impl Assembler {
    fn room(&mut self, count: u32) -> u32 {
        let at = self.scratch;
        self.scratch = (at + count).next_multiple_of(8);
        at
    }

    fn push(&mut self, level: u8, step: Step) {
        self.steps.push((level, step));
    }

    fn slices(&mut self, level: u8, source: u32, width: u32, parts: &[(u32, u32)]) -> Vec<u32> {
        let slice = |&(start, count): &(u32, u32)| {
            let target = self.room(count);
            self.push(level, Step::Slice { target, source, width, start, count });
            target
        };
        parts.iter().map(slice).collect()
    }

    fn products(&mut self, level: u8, near: bool, parts: &[(u32, u32, u32)]) -> Vec<u32> {
        let product = |&(source, inputs, outputs): &(u32, u32, u32)| {
            let target = self.room(outputs);
            let weights = self.weights;
            self.weights = (weights + inputs * outputs * 2).next_multiple_of(16);
            self.push(level, Step::Product { target, source, weights, inputs, outputs, near });
            target
        };
        parts.iter().map(product).collect()
    }

    fn joins(&mut self, level: u8, sources: &[u32], counts: &[u32]) -> Vec<u32> {
        let join = |i: usize| {
            let counts = [counts[i * 2], counts[i * 2 + 1]];
            let target = self.room(counts[0] + counts[1]);
            self.push(level, Step::Join { target, first: sources[i * 2], second: sources[i * 2 + 1], counts });
            target
        };
        (0..counts.len() / 2).map(join).collect()
    }

    fn moves(&mut self, level: u8, add: bool, parts: &[(u32, u32, u32, u32)]) {
        for &(target, source, start, count) in parts {
            self.push(level, Step::Move { target, source, start, count, add });
        }
    }

    fn program(&self) -> Vec<u8> {
        self.steps.iter().flat_map(|(level, step)| step.words(*level)).chain([0]).flat_map(u32::to_le_bytes).collect()
    }
}

struct Example {
    program: Vec<u8>,
    steps: Vec<Step>,
    scratch: usize,
    weight_bytes: usize,
}

fn starts(counts: &[u32]) -> Vec<(u32, u32)> {
    counts.iter().enumerate().map(|(i, &count)| (counts[..i].iter().sum(), count)).collect()
}

fn zipped(sources: &[u32], inputs: &[u32], outputs: &[u32]) -> Vec<(u32, u32, u32)> {
    sources.iter().zip(inputs).zip(outputs).map(|((&source, &inputs), &outputs)| (source, inputs, outputs)).collect()
}

fn paired(counts: &[u32]) -> Vec<u32> {
    counts.chunks_exact(2).map(|pair| pair[0] + pair[1]).collect()
}

fn twins(counts: &[u32]) -> Vec<u32> {
    (0..counts.len()).map(|i| counts[i ^ 1]).collect()
}

fn assemble(sizes: &Sizes) -> Example {
    let gathered: u32 = GATHERED.iter().sum();
    let table_end = OUTPUT_IDS + OUTPUTS * 4;
    let mut a = Assembler { steps: Vec::new(), scratch: OUTPUTS.next_multiple_of(8), weights: table_end.next_multiple_of(16) };
    let clamped = a.room(SMALL);
    a.push(0, Step::Clamp { target: clamped, count: SMALL });
    a.push(0, Step::Clear { count: OUTPUTS.next_multiple_of(8) });
    let inputs = a.room(gathered);
    a.push(1, Step::Gather { target: inputs, source: clamped, ids: 0, count: gathered, last: false });
    let slices = a.slices(2, inputs, gathered, &[starts(&GATHERED), starts(&GATHERED)].concat());
    let encode = a.products(3, false, &zipped(&slices[..8], &GATHERED, &sizes.encode));
    let skip = a.products(3, false, &zipped(&slices[8..], &GATHERED, &WIDTHS));
    let pairs = a.joins(4, &encode, &sizes.encode);
    let side = a.products(4, false, &zipped(&encode, &sizes.encode, &sizes.side));
    let joined = a.products(5, false, &zipped(&pairs, &paired(&sizes.encode), &sizes.joined));
    let pairs = a.joins(6, &joined, &sizes.joined);
    let joined_side = a.products(6, false, &zipped(&joined, &sizes.joined, &sizes.joined_side));
    let deep = a.products(7, false, &zipped(&pairs, &paired(&sizes.joined), &sizes.deep));
    a.joins(8, &deep, &sizes.deep);
    let turn = a.products(8, false, &zipped(&deep, &sizes.deep, &sizes.turn));

    let quarters = [0, 3864, 7728, 11_592];
    let eighths: Vec<u32> = (0..8).map(|i| i * 1932).collect();
    a.moves(9, true, &[(7728, turn[0], 0, sizes.turn[0]), (0, turn[1], 0, sizes.turn[1])]);
    let risen = twins(&sizes.turn);
    let sources = a.slices(10, 0, OUTPUTS, &[(0, risen[0]), (7728, risen[1])]);
    let spread = twins(&sizes.joined_side);
    let rise = a.products(11, true, &zipped(&sources, &risen, &paired(&spread)));
    let parts = |sources: &[u32], counts: &[u32], targets: &[u32]| -> Vec<(u32, u32, u32, u32)> {
        let start = |i: usize| if i.is_multiple_of(2) { 0 } else { counts[i - 1] };
        (0..counts.len()).map(|i| (targets[i], sources[i / 2], start(i), counts[i])).collect()
    };
    a.moves(12, false, &parts(&rise, &spread, &quarters));
    let crossed: Vec<_> = (0..4).map(|i| (quarters[i ^ 1], joined_side[i], 0, sizes.joined_side[i])).collect();
    a.moves(13, true, &crossed);
    let ranges: Vec<_> = quarters.iter().copied().zip(spread.iter().copied()).collect();
    let sources = a.slices(14, 0, OUTPUTS, &ranges);
    let expand = twins(&sizes.side);
    let widened = a.products(15, true, &zipped(&sources, &spread, &paired(&expand)));
    a.moves(16, false, &parts(&widened, &expand, &eighths));
    let crossed: Vec<_> = (0..8).map(|i| (eighths[i ^ 1], side[i], 0, sizes.side[i])).collect();
    a.moves(17, true, &crossed);
    let ranges: Vec<_> = eighths.iter().copied().zip(expand.iter().copied()).collect();
    let sources = a.slices(18, 0, OUTPUTS, &ranges);
    let wide = a.products(19, true, &zipped(&sources, &expand, &WIDTHS));
    let whole = |sources: &[u32]| -> Vec<_> { (0..8).map(|i| (eighths[i], sources[i], 0, WIDTHS[i])).collect() };
    a.moves(20, false, &whole(&wide));
    a.moves(21, true, &whole(&skip));
    a.push(22, Step::Gather { target: 0, source: 0, ids: OUTPUT_IDS, count: OUTPUTS, last: true });
    Example { program: a.program(), steps: a.steps.iter().map(|(_, step)| *step).collect(), scratch: a.scratch as usize, weight_bytes: a.weights as usize }
}

fn to_half(value: f32) -> u16 {
    rounded(f64::from(value))
}

fn rounded(value: f64) -> u16 {
    let sign = if value.is_sign_negative() { 0x8000 } else { 0 };
    let magnitude = value.abs();
    if value.is_nan() {
        return sign | 0x7e00;
    }
    if magnitude >= 65_520.0 {
        return sign | 0x7c00;
    }
    let exponent = ((magnitude.to_bits() >> 52) as i32 - 1023).max(-14);
    let units = (magnitude / 2f64.powi(exponent - 10)).round_ties_even() as u32;
    sign | ((exponent + 14) as u32 * 1024 + units) as u16
}

fn from_half(half: u16) -> f32 {
    let sign = if half & 0x8000 == 0 { 1.0 } else { -1.0 };
    let (exponent, fraction) = (i32::from(half >> 10 & 0x1f), f32::from(half & 0x3ff));
    sign * match exponent {
        0 => fraction * 2f32.powi(-24),
        0x1f if fraction == 0.0 => f32::INFINITY,
        0x1f => f32::NAN,
        _ => (1024.0 + fraction) * 2f32.powi(exponent - 25),
    }
}

fn add(a: u16, b: u16) -> u16 {
    to_half(from_half(a) + from_half(b))
}

fn fused(a: u16, b: u16, c: u16) -> u16 {
    let [a, b, c] = [a, b, c].map(|half| f64::from(from_half(half)));
    rounded(a * b + c)
}

fn quad(v: [u16; 4], m: [u16; 4]) -> u16 {
    let product = |i: usize| to_half(from_half(v[i]) * from_half(m[i]));
    add(fused(v[0], m[0], product(1)), fused(v[2], m[2], product(3)))
}

fn halved(mut parts: Vec<u16>) -> u16 {
    while parts.len() > 1 {
        let (low, high) = parts.split_at(parts.len() / 2);
        parts = low.iter().zip(high).map(|(&a, &b)| add(a, b)).collect();
    }
    parts[0]
}

fn doubled(mut parts: Vec<u16>) -> u16 {
    while parts.len() > 1 {
        parts = parts.chunks_exact(2).map(|pair| add(pair[0], pair[1])).collect();
    }
    parts[0]
}

fn halves(bytes: &[u8]) -> Vec<u16> {
    bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
}

fn ids(weights: &[u16], at: u32, count: u32) -> Vec<usize> {
    let at = at as usize / 2;
    weights[at..at + count as usize * 2].chunks_exact(2).map(|b| usize::from(b[0]) | usize::from(b[1]) << 16).collect()
}

fn product(vector: &[u16], weights: &[u16], outputs: usize, near: bool) -> Vec<u16> {
    let inputs = vector.len();
    let one = |output: usize| {
        let quads = (0..64)
            .map(|q| {
                let at = |i: usize| q * 4 + i;
                let lane = |value: &dyn Fn(usize) -> u16| std::array::from_fn(|i| if at(i) < inputs { value(at(i)) } else { 0 });
                let weight = |i: usize| weights[if near { output * inputs + i } else { i * outputs + output }];
                quad(lane(&|i| vector[i]), lane(&weight))
            })
            .collect();
        add(if near { doubled(quads) } else { halved(quads) }, 0)
    };
    (0..outputs).map(one).collect()
}

/// What comes out when every step is made in turn.
fn follow(steps: &[Step], scratch: usize, small: &[u16], weights: &[u16]) -> Vec<u16> {
    let mut held = vec![0u16; scratch];
    let mut result = Vec::new();
    for step in steps {
        let taken = |at: u32, count: u32| held[at as usize..(at + count) as usize].to_vec();
        let (target, values) = match *step {
            Step::Clamp { target, count } => (target, small[..count as usize].iter().map(|&value| to_half(from_half(value).clamp(0.0, 1.0))).collect()),
            Step::Clear { count } => (0, vec![0; count as usize]),
            Step::Gather { target, source, ids: at, count, last } => {
                let picked = ids(weights, at, count).into_iter().map(|id| held[source as usize + id]).collect();
                if last {
                    result = picked;
                    continue;
                }
                (target, picked)
            }
            Step::Slice { target, source, start, count, .. } => (target, taken(source + start, count)),
            Step::Product { target, source, weights: at, inputs, outputs, near } => {
                (target, product(&taken(source, inputs), &weights[at as usize / 2..], outputs as usize, near))
            }
            Step::Join { target, first, second, counts } => (target, [taken(first, counts[0]), taken(second, counts[1])].concat()),
            Step::Move { target, source, start, count, add: false } => (target, taken(source + start, count)),
            Step::Move { target, source, start, count, add: true } => {
                (target, taken(target, count).into_iter().zip(taken(source + start, count)).map(|(a, b)| add(a, b)).collect())
            }
        };
        held[target as usize..target as usize + values.len()].copy_from_slice(&values);
    }
    result
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }

    fn below(&mut self, most: usize) -> usize {
        (self.next() % most as u64) as usize
    }

    fn value(&mut self, scale: f32) -> u16 {
        let unit = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        match self.below(64) {
            0 => 0,
            1 => 0x8000,
            2 => to_half((unit - 0.5) * 1e-6),
            _ => to_half((unit * 2.0 - 1.0) * scale),
        }
    }

    fn order(&mut self, count: usize) -> Vec<u32> {
        let mut order: Vec<u32> = (0..count as u32).collect();
        (1..count).rev().for_each(|i| order.swap(i, self.below(i + 1)));
        order
    }
}

fn weights_of(example: &Example, random: &mut Random) -> Vec<u8> {
    let gathered = GATHERED.iter().sum::<u32>() as usize;
    let mut words: Vec<u16> = (0..example.weight_bytes / 2).map(|_| random.value(0.35)).collect();
    for (at, ids) in [(0, random.order(gathered)), (OUTPUT_IDS as usize, random.order(OUTPUTS as usize))] {
        for (i, id) in ids.iter().enumerate() {
            words[at / 2 + i * 2] = *id as u16;
            words[at / 2 + i * 2 + 1] = (*id >> 16) as u16;
        }
    }
    bytes_of(&words)
}

#[derive(Clone)]
struct Lane {
    kind: u16,
    target: u16,
    sources: Vec<u16>,
}

fn table_of(inputs: u16, constants: &[u16], passes: &[Vec<Lane>]) -> Vec<u16> {
    const PROGRAMS: usize = 32;
    let mut table = vec![0u16; HEADER];
    table[..constants.len()].copy_from_slice(constants);
    table.extend([inputs, constants.len() as u16, 32, passes.len() as u16, 0, 0, 0, 0]);
    table.resize(HEADER + 8 + PROGRAMS, 0);
    for program in 0..PROGRAMS {
        table[HEADER + 8 + program] = (table.len() - HEADER) as u16;
        table.push(passes.len() as u16);
        for pass in passes {
            let lanes: Vec<&Lane> = pass.iter().skip(program).step_by(PROGRAMS).collect();
            table.push(lanes.len() as u16);
            for lane in lanes {
                let aligned = (table.len() - HEADER).next_multiple_of(8) + HEADER;
                table.resize(aligned, 0);
                let mut at = vec![lane.kind | lane.target << 8, lane.target >> 8 | 1 << 8, 0];
                for (i, value) in lane.sources.iter().enumerate() {
                    at.resize(at.len().max(i + 4), 0);
                    at[i + 2] |= value << 8;
                    at[i + 3] |= value >> 8;
                }
                table.extend(at);
            }
        }
    }
    table.resize(table.len().next_multiple_of(2) + 64, 0);
    table
}

const FIRST_CONSTANT: usize = INPUTS.next_multiple_of(4);
const FIRST_VALUE: usize = FIRST_CONSTANT + CONSTANTS + 1;
const VALUES_A_PASS: usize = 90;

fn feature_passes(random: &mut Random) -> Vec<Vec<Lane>> {
    let mut known: Vec<u16> = (0..INPUTS).chain(FIRST_CONSTANT..FIRST_CONSTANT + CONSTANTS).map(|at| at as u16).collect();
    let mut passes = Vec::new();
    for pass in 0..5 {
        let mut lane = |i: usize| {
            let kind = [3, 4, 5, 6, 8, 9, 10][random.below(7)];
            let mut source = || known[random.below(known.len())];
            let first = source();
            let sources = match kind {
                6 => vec![first, (FIRST_CONSTANT + i % CONSTANTS) as u16],
                8 => vec![first],
                _ => vec![first, source()],
            };
            Lane { kind, target: (FIRST_VALUE + pass * VALUES_A_PASS + i) as u16, sources }
        };
        let lanes: Vec<Lane> = (0..VALUES_A_PASS).map(&mut lane).collect();
        known.extend(lanes.iter().map(|lane| lane.target));
        passes.push(lanes);
    }
    passes.push((0..SMALL as u16).map(|to| Lane { kind: 2, target: 0, sources: vec![to, known[random.below(known.len())]] }).collect());
    passes
}

fn evaluate(kind: u16, a: u16, b: u16) -> u16 {
    let (x, y) = (from_half(a), from_half(b));
    match kind {
        3 => to_half(x + y),
        4 => to_half(x - y),
        5 => to_half(x * y),
        6 => to_half(x * from_half(to_half(1.0 / y))),
        8 => a ^ 0x8000,
        9 if x == y => a | b,
        10 if x == y => a & b,
        9 => to_half(x.min(y)),
        10 => to_half(x.max(y)),
        _ => unreachable!(),
    }
}

fn small_of(inputs: &[u16], constants: &[u16], passes: &[Vec<Lane>]) -> Vec<u16> {
    let mut held = vec![0u16; FIRST_VALUE + passes.len() * VALUES_A_PASS];
    held[..INPUTS].copy_from_slice(&inputs[..INPUTS]);
    held[FIRST_CONSTANT..FIRST_CONSTANT + CONSTANTS].copy_from_slice(constants);
    let mut small = vec![0u16; SMALL as usize];
    for lane in passes.iter().flatten() {
        let source = |i: usize| held[usize::from(lane.sources[i])];
        if lane.kind == 2 {
            small[usize::from(lane.sources[0])] = source(1);
        } else {
            held[usize::from(lane.target)] = evaluate(lane.kind, source(0), source(lane.sources.len() - 1));
        }
    }
    small
}

fn bytes_of(halves: &[u16]) -> Vec<u8> {
    halves.iter().copied().flat_map(u16::to_le_bytes).collect()
}

/// One network with all that belongs to it, a pose, and what the engine's steps make of it.
pub(crate) struct Whole {
    pub(crate) program: Vec<u8>,
    pub(crate) features: Vec<u8>,
    pub(crate) scratch: usize,
    pub(crate) table: Vec<u8>,
    pub(crate) weights: Vec<u8>,
    pub(crate) pose: Vec<u8>,
    pub(crate) want: Vec<u8>,
}

impl Whole {
    /// `which`: of the engine's two sizes.
    pub(crate) fn new(which: usize, seed: u64) -> Whole {
        let mut random = Random(seed);
        let example = assemble(&SIZES[which]);
        let weights = weights_of(&example, &mut random);
        let inputs: Vec<u16> = (0..INPUTS + 1).map(|_| random.value(1.5)).collect();
        let constants: Vec<u16> = (0..CONSTANTS).map(|_| to_half(0.25 + random.below(1000) as f32 / 400.0)).collect();
        let passes = feature_passes(&mut random);
        let want = follow(&example.steps, example.scratch, &small_of(&inputs, &constants, &passes), &halves(&weights));
        assert!(want.iter().collect::<std::collections::HashSet<_>>().len() > 1000, "numbers that say nothing");
        let place = (HEADER as u32 / 8) << 7 | 2;
        Whole {
            program: example.program,
            features: [0x4e, 5, 0, 2, place, 3, 0].into_iter().flat_map(u32::to_le_bytes).collect(),
            scratch: example.scratch,
            table: bytes_of(&table_of(INPUTS as u16, &constants, &passes)),
            weights,
            pose: bytes_of(&inputs),
            want: bytes_of(&want),
        }
    }

    pub(crate) fn model(&self) -> Model {
        Model { features: self.features.clone(), program: self.program.clone(), scratch_halves: self.scratch, inputs: INPUTS as u32, outputs: OUTPUTS }
    }
}

fn recognised(example: &Example, program: &[u8]) -> Option<plan::Network> {
    plan::recognise(program, example.scratch, example.weight_bytes as u64)
}

#[test]
fn halves_are_rounded_once_and_to_even() {
    for half in (0..=u16::MAX).filter(|&half| !from_half(half).is_nan()) {
        assert_eq!(to_half(from_half(half)), half);
    }
    assert_eq!([1.0 + 1.0 / 2048.0, 1.0 + 3.0 / 2048.0, 2f32.powi(-25), 65_519.0].map(to_half), [0x3c00, 0x3c02, 0, 0x7bff]);
    let [a, b, smallest] = [0x3c01, 0x3e00, 0x0001];
    assert_eq!(to_half(from_half(a) * from_half(b) - from_half(smallest)), 0x3e02);
    assert_eq!(fused(a, b, smallest | 0x8000), 0x3e01);
}

#[test]
fn both_sizes_are_recognised() {
    for sizes in &SIZES {
        let example = assemble(sizes);
        let network = recognised(&example, &example.program).unwrap();
        assert_eq!((network.small, network.gathered, network.outputs, network.input_ids, network.output_ids), (SMALL, 437, OUTPUTS, 0, OUTPUT_IDS));
        let got: Vec<_> = network.products.iter().map(|p| (p.weights, p.inputs, p.outputs)).collect();
        let product = |step: &Step| match *step {
            Step::Product { weights, inputs, outputs, .. } => Some((weights, inputs, outputs)),
            _ => None,
        };
        let want: Vec<_> = example.steps.iter().filter_map(product).collect();
        assert_eq!((got.len(), got), (50, want));
    }
}

#[test]
fn every_other_kind_or_level_of_a_step_is_refused() {
    for sizes in &SIZES {
        let example = assemble(sizes);
        let mut at = 0;
        for step in &example.steps {
            for bit in 0..32 {
                let mut program = example.program.clone();
                program[at + bit / 8] ^= 1 << (bit % 8);
                assert!(recognised(&example, &program).is_none(), "{step:?} bit {bit}");
            }
            at += step.words(0).len() * 4;
        }
        assert_eq!((example.steps.len(), at + 4), (133, example.program.len()));
    }
}

#[test]
fn a_step_that_reads_beside_its_place_is_refused() {
    let moved = |step: Step| {
        Some(match step {
            Step::Gather { target, source, ids, count, last } => Step::Gather { target, source: source + 8, ids, count, last },
            Step::Slice { target, source, width, start, count } => Step::Slice { target, source: source + 8, width, start, count },
            Step::Product { target, source, weights, inputs, outputs, near } => Step::Product { target, source: source + 8, weights, inputs, outputs, near },
            Step::Join { target, first, second, counts } => Step::Join { target, first: first + 8, second, counts },
            Step::Move { target, source, start, count, add } => Step::Move { target, source: source + 8, start, count, add },
            Step::Clamp { .. } | Step::Clear { .. } => return None,
        })
    };
    for sizes in &SIZES {
        let example = assemble(sizes);
        let mut at = 0;
        for step in &example.steps {
            let bytes = step.words(0).len() * 4;
            if let Some(moved) = moved(*step) {
                let mut program = example.program.clone();
                let words = moved.words(program[at + 1]);
                program[at..at + bytes].copy_from_slice(&words.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>());
                // (What the last join makes nobody reads.)
                let nobodys = matches!(step, Step::Join { counts, .. } if *counts == sizes.deep);
                assert!(nobodys || recognised(&example, &program).is_none(), "{step:?}");
            }
            at += bytes;
        }
    }
}

#[test]
fn what_is_too_short_is_refused() {
    let example = assemble(&SIZES[0]);
    assert!((0..example.program.len() - 3).all(|length| recognised(&example, &example.program[..length]).is_none()));
    assert!(plan::recognise(&example.program, example.scratch - 8, example.weight_bytes as u64).is_none());
    assert!(plan::recognise(&example.program, example.scratch, example.weight_bytes as u64 - 16).is_none());
}

/// Tables that are not there yet, for one.
#[test]
fn a_table_that_puts_two_numbers_in_one_place_is_refused() {
    let whole = Whole::new(0, 3);
    let network = plan::recognise(&whole.program, whole.scratch, whole.weights.len() as u64).unwrap();
    assert_eq!(plan::feature_table(&whole.features), Some(HEADER));
    let features = Features::read(&halves(&whole.table), HEADER, SMALL as usize).unwrap();
    let made = |weights: &[u8]| plan::plan(&network, &features, weights, &weights[OUTPUT_IDS as usize..]).is_some();
    assert!(made(&whole.weights) && !made(&vec![0; whole.weights.len()]));
    for at in [0, OUTPUT_IDS as usize] {
        let mut twice = whole.weights.clone();
        twice.copy_within(at..at + 4, at + 4);
        assert!(!made(&twice));
    }
}
