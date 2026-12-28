//! The network that shapes the characters' bodies and clothes, in two programs.
//!
//! The engine runs it as a program for each of its 133 steps, up to a hundred dispatches and more for each kind of character near the player, with a wait
//! behind each level. The two programs of ours (`shaders/characters.hlsl`) come to the same numbers, to the bit: one group for a character makes the pose's
//! features and the network's narrow middle in its own memory, then a thread for each number that comes out makes that. All characters go side by side.
//!
//! What they go by is made of the engine's own program, once for each network ([`plan`]): that is looked at step by step, and one that is not the network this
//! was made for stays the engine's. Its tables lie in memory that both sides see. They are read some frames after the network is first asked for, when what the
//! card had to put there is there; until then, and for all that does not fit, the engine does its work as before ([`crate::engine::characters`]).
//!
//! From larp-more-better 0.9.1 (`crates/larp-gpu/src/char_graph.rs`, GPL-3.0-or-later).
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use windows::Win32::Graphics::Direct3D12::*;

use super::rays::own_buffer;
use super::space::Space;
use super::views::Mapped;
use crate::d3d::err;

mod plan;

const TRUNK: &[u8] = include_bytes!("../../shaders/characters_trunk.dxil");
const WIDE: &[u8] = include_bytes!("../../shaders/characters_wide.dxil");
/// Threads of a group of the second program.
const GROUP: u32 = 64;
/// Networks that are kept, and characters in one go.
const MODELS: usize = 16;
pub(crate) const JOBS: usize = 32;
/// Bytes between the two programs, for each character.
const BETWEEN: u64 = 4096;
/// Frames from the first sight of a network until its tables are read; from one try to the next; and how many there are.
const FIRST: u64 = 8;
const AGAIN: u64 = 60;
const TRIES: u32 = 3;
/// Frames after which no list uses a plan any more.
const GONE: u64 = 8;
/// When nobody looked for so long whether the engine's tables still hold the same, nothing is known of them.
const UNSEEN: u64 = 16;
/// The largest tables.
const TABLE: u64 = 1 << 16;
const PICKS: u64 = 1 << 20;

/// Bytes at an address of the title's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) address: u64,
    pub(crate) bytes: u64,
}

impl Range {
    pub(crate) fn meets(&self, other: &Range) -> bool {
        let end = |r: &Range| r.address.saturating_add(r.bytes);
        self.address.max(other.address) < end(self).min(end(other))
    }
}

/// Which network: its program, the two places of the engine's table that hold its numbers with what is in them, and where that lies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Key {
    pub(crate) program: u64,
    pub(crate) slots: [(u32, u64); 2],
    pub(crate) weights: Range,
    pub(crate) table: Range,
}

/// A network as the engine has it.
pub(crate) struct Model {
    pub(crate) features: Vec<u8>,
    pub(crate) program: Vec<u8>,
    pub(crate) scratch_halves: usize,
    pub(crate) inputs: u32,
    pub(crate) outputs: u32,
}

/// One that is ready.
pub(crate) struct Bound {
    plan: Mapped,
    weights: Range,
    inputs: u32,
    outputs: u32,
}

pub(crate) struct Job<M = Arc<Bound>> {
    pub(crate) model: M,
    pub(crate) input: Range,
    pub(crate) output: Range,
}

struct Waiting {
    /// The place of the feature table's header in it.
    header: usize,
    network: plan::Network,
    inputs: u32,
    when: u64,
    tries: u32,
}

type Made = Arc<OnceLock<Option<plan::Plan>>>;

enum Stage {
    Waiting(Waiting),
    Making(Waiting, Made),
    Ready(Arc<Bound>),
    /// The engine's.
    Left,
}

struct Entry {
    key: Key,
    used: u64,
    stage: Stage,
}

#[derive(Default)]
struct Models {
    entries: Vec<Entry>,
    looked: u64,
    /// With the frame each was last there.
    leaving: Vec<(u64, Arc<Bound>)>,
}

impl Models {
    fn keep(&mut self, now: u64, keeps: impl Fn(&Entry) -> bool) {
        for entry in self.entries.extract_if(.., |e| !keeps(e)) {
            if let Stage::Ready(bound) = entry.stage {
                self.leaving.push((now, bound));
            }
        }
    }
}

/// For the log.
static DONE: AtomicU64 = AtomicU64::new(0);
static LEFT: AtomicU64 = AtomicU64::new(0);
static KNOWN: AtomicU64 = AtomicU64::new(0);

pub(crate) fn count(done: usize, left: usize) {
    DONE.fetch_add(done as u64, Relaxed);
    LEFT.fetch_add(left as u64, Relaxed);
}

/// Nothing as long as no character was asked for.
pub(crate) fn line() -> Option<String> {
    let [done, left, known] = [&DONE, &LEFT, &KNOWN].map(|n| n.load(Relaxed));
    (done + left != 0).then(|| format!("characters: the network of {done} in two dispatches each, {left} left to the engine; {known} networks known"))
}

pub(super) struct Characters {
    signature: ID3D12RootSignature,
    trunk: ID3D12PipelineState,
    wide: ID3D12PipelineState,
    between: ID3D12Resource,
    models: Mutex<Models>,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Characters {}
// SAFETY: as above.
unsafe impl Sync for Characters {}

impl Characters {
    pub(super) fn new(device: &ID3D12Device) -> Result<Characters, String> {
        // SAFETY: plain creations; programs of ours, with the same root signature in both.
        unsafe {
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, TRUNK).map_err(err("the root signature of the characters"))?;
            let pipeline = |code: &'static [u8]| {
                let mut desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: ManuallyDrop::new(Some(signature.clone())),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                let made = device.CreateComputePipelineState::<ID3D12PipelineState>(&desc);
                ManuallyDrop::drop(&mut desc.pRootSignature);
                made.map_err(err("a program of the characters"))
            };
            let (trunk, wide) = (pipeline(TRUNK)?, pipeline(WIDE)?);
            Ok(Characters { signature, trunk, wide, between: own_buffer(device, BETWEEN * JOBS as u64)?, models: Mutex::default() })
        }
    }

    /// Forgets every network whose places in the engine's table hold something else by now (`asset`: what is in a place). Call each frame, before [`Self::find`].
    pub(super) fn keep_live(&self, now: u64, asset: impl Fn(u32) -> u64) {
        let mut models = self.models.lock().unwrap_or_else(PoisonError::into_inner);
        let seen = now.saturating_sub(models.looked) <= UNSEEN;
        models.looked = now;
        models.keep(now, |e| seen && e.key.slots.iter().all(|&(place, held)| asset(place) == held));
        models.leaving.retain(|&(since, _)| since + GONE > now);
        KNOWN.store(models.entries.iter().filter(|e| matches!(e.stage, Stage::Ready(_))).count() as u64, Relaxed);
    }

    /// The network, if it is ready. `model`: what the engine has of it, which is asked for when it is new.
    pub(super) fn find(&self, device: &ID3D12Device, space: &Space, key: &Key, model: impl FnOnce() -> Option<Model>) -> Option<Arc<Bound>> {
        let now = space.frames();
        let mut models = self.models.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(entry) = models.entries.iter_mut().find(|e| e.key == *key) else {
            let stage = match model().and_then(|m| first_sight(key, &m, now)) {
                Some(waiting) => Stage::Waiting(waiting),
                None => {
                    tracing::info!("PC renderer: characters: another network ({:016x}), which stays the engine's", key.program);
                    Stage::Left
                }
            };
            if models.entries.len() >= MODELS
                && let Some(oldest) = models.entries.iter().map(|e| e.used).min()
            {
                models.keep(now, |e| e.used != oldest);
            }
            models.entries.push(Entry { key: *key, used: now, stage });
            return None;
        };
        entry.used = now;
        let next = match std::mem::replace(&mut entry.stage, Stage::Left) {
            Stage::Waiting(w) if now >= w.when => make(space, key, w, now),
            Stage::Making(w, made) => match made.get() {
                None => Stage::Making(w, made),
                Some(Some(plan)) => match bound(device, key, plan) {
                    Ok(bound) => {
                        tracing::info!("PC renderer: characters: network {:016x} in two dispatches ({} numbers in a group's memory)", key.program, plan.cells);
                        Stage::Ready(Arc::new(bound))
                    }
                    Err(why) => {
                        tracing::warn!("PC renderer: characters: {why}");
                        Stage::Left
                    }
                },
                Some(None) => later(key, w, now),
            },
            as_it_was => as_it_was,
        };
        entry.stage = next;
        match &entry.stage {
            Stage::Ready(bound) => Some(bound.clone()),
            _ => None,
        }
    }

    /// The card's addresses for all of the jobs. `None`: one of them has no memory, or too little.
    pub(super) fn places(&self, space: &Space, jobs: &[Job]) -> Option<Vec<[u64; 5]>> {
        // SAFETY: a plain query.
        let between = unsafe { self.between.GetGPUVirtualAddress() };
        let place = |range: Range, bytes: u64| {
            let address = space.title_address(range.address);
            (range.bytes >= bytes && address.is_multiple_of(4) && space.backed(address, bytes)).then(|| space.va(address)).filter(|&va| va != 0)
        };
        let all = jobs.iter().zip(0..JOBS as u64).map(|(job, n)| {
            let weights = place(job.model.weights, job.model.weights.bytes)?;
            let input = place(job.input, u64::from(job.model.inputs) * 2)?;
            let output = place(job.output, u64::from(job.model.outputs) * 2)?;
            Some([job.model.plan.va, weights, input, between + BETWEEN * n, output])
        });
        all.collect::<Option<Vec<_>>>().filter(|all| all.len() == jobs.len())
    }

    /// Records all of them. `wait`: what was written before is seen by what comes; that is needed in front of this and behind it too. The list has another
    /// compute pipeline and root signature from here on.
    ///
    /// # Safety
    /// The list is open, and the addresses are from [`Self::places`] for the same jobs.
    pub(super) unsafe fn record(&self, list: &ID3D12GraphicsCommandList7, places: &[[u64; 5]], jobs: &[Job], mut wait: impl FnMut()) {
        let bind = |[plan, weights, input, between, output]: [u64; 5]| {
            // SAFETY: our own root signature, with these parameters; memory the caller vouches for.
            unsafe {
                list.SetComputeRootConstantBufferView(0, plan);
                list.SetComputeRootShaderResourceView(1, plan);
                list.SetComputeRootShaderResourceView(2, weights);
                list.SetComputeRootShaderResourceView(3, input);
                list.SetComputeRootUnorderedAccessView(4, between);
                list.SetComputeRootUnorderedAccessView(5, output);
            }
        };
        // SAFETY: the caller's.
        unsafe {
            list.SetComputeRootSignature(&self.signature);
            list.SetPipelineState(&self.trunk);
            for &place in places {
                bind(place);
                list.Dispatch(1, 1, 1);
            }
            wait();
            list.SetPipelineState(&self.wide);
            for (&place, job) in places.iter().zip(jobs) {
                bind(place);
                list.Dispatch(job.model.outputs.div_ceil(GROUP), 1, 1);
            }
        }
    }
}

fn first_sight(key: &Key, model: &Model, now: u64) -> Option<Waiting> {
    let network = plan::recognise(&model.program, model.scratch_halves, key.weights.bytes)?;
    let header = plan::feature_table(&model.features)?;
    let fits = key.table.bytes <= TABLE && picks(&network) <= PICKS && network.outputs == model.outputs;
    fits.then_some(Waiting { header, network, inputs: model.inputs, when: now + FIRST, tries: 0 })
}

/// So many bytes at the front of a network's numbers say which come in and go out where.
fn picks(network: &plan::Network) -> u64 {
    let end = |at: u32, count: u32| u64::from(at) + u64::from(count) * 4;
    end(network.input_ids, network.gathered).max(end(network.output_ids, network.outputs))
}

/// Reads the tables, and has a thread make the plan.
fn make(space: &Space, key: &Key, waiting: Waiting, now: u64) -> Stage {
    let read = |range: Range, bytes: u64| {
        let mut to = vec![0u8; bytes as usize];
        // SAFETY: room for all of it; the engine loaded these tables and writes them no more.
        (range.bytes >= bytes && unsafe { space.read(space.title_address(range.address), to.as_mut_ptr(), bytes) }).then_some(to)
    };
    let (Some(table), Some(picked)) = (read(key.table, key.table.bytes), read(key.weights, picks(&waiting.network))) else {
        return later(key, waiting, now);
    };
    let (network, header, inputs) = (waiting.network.clone(), waiting.header, waiting.inputs);
    let made = Made::default();
    let into = made.clone();
    std::thread::spawn(move || {
        let planned = || {
            let table: Vec<u16> = table.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            let features = plan::Features::read(&table, header, network.small as usize)?;
            let from = |at: u32| picked.get(at as usize..);
            let plan = plan::plan(&network, &features, from(network.input_ids)?, from(network.output_ids)?)?;
            (features.inputs == inputs && u64::from(plan.trunk_halves) * 2 <= BETWEEN).then_some(plan)
        };
        let _ = into.set(std::panic::catch_unwind(std::panic::AssertUnwindSafe(planned)).ok().flatten());
    });
    Stage::Making(waiting, made)
}

/// Its tables were not there, or not yet what they are to be.
fn later(key: &Key, mut waiting: Waiting, now: u64) -> Stage {
    waiting.tries += 1;
    waiting.when = now + AGAIN;
    if waiting.tries < TRIES {
        return Stage::Waiting(waiting);
    }
    tracing::warn!("PC renderer: characters: the tables of network {:016x} are none we know: it stays the engine's", key.program);
    Stage::Left
}

fn bound(device: &ID3D12Device, key: &Key, plan: &plan::Plan) -> Result<Bound, String> {
    let held = Mapped::new(device, plan.bytes.len() as u64)?;
    // SAFETY: just made, with room for all of it.
    unsafe { std::ptr::copy_nonoverlapping(plan.bytes.as_ptr(), held.cpu as *mut u8, plan.bytes.len()) };
    Ok(Bound { plan: held, weights: key.weights, inputs: plan.inputs, outputs: plan.outputs })
}

#[cfg(test)]
pub(crate) mod tests;
