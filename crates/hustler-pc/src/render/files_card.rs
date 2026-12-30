//! The card's side of the files' textures (`docs/PC_RENDER.md`, "The files' textures"): memory for them, the textures ([`Tex`]), room in which the
//! processor lays their rows out ([`Card::lay`]), and the queue that copies those ([`Worker`]).
//!
//! Nobody writes to such a texture once it can be seen. So it lies in the layout COMMON for good: the copying queue writes it there and every
//! program reads it there, without a barrier. Its memory is a stretch of a heap, in steps of 4 KiB for small textures and of 64 KiB for all
//! others. A stretch is looked for from the first heap on, so that the last ones run empty and can go. When much of the heaps is free and none is
//! empty, the textures of the emptiest move into the others ([`Card::choose`]): a texture is the same one wherever it lies ([`Tex`], [`Made`]).
//! When we had more than Windows gives, it put some of these heaps into ordinary memory, and they stay there when there is room again. So then the
//! textures of all heaps from before move into new ones, a heap at a time ([`Card::renew`]).

use std::collections::{BTreeMap, VecDeque};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use larp_formats::texture::Layout;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3, IDXGIFactory4};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};
use windows::core::Interface;

use super::decode::{self, family, members, pc_format, typeless};
use super::files_tiles::{self as tiles, Key, Read, Rows};
use super::slow::{self, On};
use super::space::buffer_desc;
use crate::d3d::err;

/// Steps in which memory is dealt out: to textures whose finest level is small, and to all others.
const STEP: [u64; 2] = [4 << 10, 64 << 10];
/// Bytes of a heap for either. (A larger texture gets one of its own size.)
const HEAP: [u64; 2] = [4 << 20, 16 << 20];
/// A heap with nothing in it stays so long.
const KEPT: Duration = Duration::from_secs(5);
/// Textures that move at a time, and their bytes; the same when the card is short of memory.
const MOVES: [(usize, u64); 2] = [(48, 8 << 20), (256, 48 << 20)];
/// A heap that is not empty after so long is used again, and left alone for a while.
const STUBBORN: Duration = Duration::from_secs(3);
const REST: Duration = Duration::from_secs(20);
/// So many heaps become empty at a time while the card is short of memory.
const CLOSING: usize = 3;
/// So many are looked at for that in one go. (Each is dealt out to the others to see whether it fits.)
const TRIES: usize = 8;
/// Heaps from before the card was full are renewed when it has had room for so long, and so much of it.
const CALM: Duration = Duration::from_secs(5);
const ROOMY: u64 = 96 << 20;
/// Windows put so much more away without a word of DXGI's: the same is done ([`Card::strayed`]).
const OUTSIDE: u64 = 192 << 20;
/// Rows are laid out in buffers of so many bytes, of which there are so many while the card is busy with some.
const CHUNK: u64 = 16 << 20;
const CHUNKS: usize = 16;
/// Buffers for rows that nobody has used for a while go, but for these.
const CHUNKS_KEPT: usize = 2;
/// Bytes of rows the card gets in one go.
const AT_ONCE: u64 = 64 << 20;
/// ... and textures. (Each has to be made first. A whole new part of the city is some thousand at a time, and none was shown before all of them were.)
const FEW: usize = 64;
/// Where the card wants a level's rows to begin.
const PLACEMENT: u64 = D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT as u64;
const PITCH: u32 = D3D12_TEXTURE_DATA_PITCH_ALIGNMENT;
/// How long the worker sleeps when there is nothing to do, and how often it tidies up.
const NAP: Duration = Duration::from_millis(100);
const TIDY: Duration = Duration::from_millis(250);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What nobody has of a heap, in stretches that do not touch.
#[derive(Clone, Default)]
struct Stretches {
    free: BTreeMap<u64, u64>,
    longest: u64,
}

impl Stretches {
    fn of(bytes: u64) -> Stretches {
        Stretches { free: BTreeMap::from([(0, bytes)]), longest: bytes }
    }

    /// The shortest one that is long enough, or its beginning.
    fn take(&mut self, bytes: u64) -> Option<u64> {
        if self.longest < bytes {
            return None;
        }
        let (&at, &len) = self.free.iter().filter(|(_, len)| **len >= bytes).min_by_key(|(at, len)| (**len, **at))?;
        self.free.remove(&at);
        if len > bytes {
            self.free.insert(at + bytes, len - bytes);
        }
        if len == self.longest {
            self.longest = self.free.values().copied().max().unwrap_or(0);
        }
        Some(at)
    }

    fn give(&mut self, at: u64, bytes: u64) {
        let (mut at, mut len) = (at, bytes);
        if let Some((&before, &its)) = self.free.range(..at).next_back()
            && before + its == at
        {
            self.free.remove(&before);
            (at, len) = (before, its + len);
        }
        if let Some(its) = self.free.remove(&(at + len)) {
            len += its;
        }
        self.free.insert(at, len);
        self.longest = self.longest.max(len);
    }
}

struct Heap {
    heap: ID3D12Heap,
    bytes: u64,
    used: u64,
    stretches: Stretches,
    /// What lies in it, by where it begins, and its bytes.
    of: BTreeMap<u64, (Weak<Tex>, u64)>,
    /// Nobody has anything of it since then.
    empty: Option<Instant>,
    /// It is to become empty, since then: nothing new goes into it.
    closing: Option<Instant>,
    /// That came to nothing, then.
    rests: Option<Instant>,
    /// The others had no room for what is in it, then.
    no_room: Option<Instant>,
    made: Instant,
    /// Its memory is there when [`Card::resident`] has come so far.
    ready: u64,
}

/// Whether the other heaps have a stretch for each texture of heap `n`, dealt out as [`Card::take`] does. That much is free in all of them together says
/// little: a texture of 5 MiB does not go into holes of one. It went into a heap made for it then, which was the emptiest from there on, and the next to
/// become empty: 22,924 heaps and 89 GiB of copies in a play of 100 minutes here. (After Darner's `finds_room`, by TrustNo1 and its contributors.)
fn finds_room(heaps: &[Option<Heap>], n: usize) -> bool {
    let Some(Some(from)) = heaps.get(n) else { return false };
    let mut all: Vec<u64> = from.of.values().map(|&(_, bytes)| bytes).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    // (What is free is only copied where something would go. Into an empty one nothing goes to make another empty.)
    let mut then: BTreeMap<usize, Stretches> = BTreeMap::new();
    all.into_iter().all(|bytes| {
        let others = heaps.iter().enumerate().filter(|&(o, _)| o != n);
        others.filter_map(|(o, h)| Some((o, h.as_ref().filter(|h| h.closing.is_none() && h.used > 0)?))).any(|(o, h)| match then.get_mut(&o) {
            Some(is) => is.take(bytes).is_some(),
            None => h.stretches.longest >= bytes && then.entry(o).or_insert(h.stretches.clone()).take(bytes).is_some(),
        })
    })
}

/// A stretch of a heap: of which kind and number, where, and how long.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    kind: usize,
    heap: usize,
    at: u64,
    bytes: u64,
    /// See [`Heap::ready`].
    ready: u64,
}

/// Where a texture lies. Its memory goes back when the last who holds this lets go: whoever shows the resource, or has it in a list, does.
pub(super) struct Made {
    card: Arc<Card>,
    pub(super) resource: ID3D12Resource,
    place: Place,
}

impl Drop for Made {
    fn drop(&mut self) {
        // (Letting go of many takes a while: the worker does, the resource first.)
        lock(&self.card.graves).push((self.resource.clone(), self.place));
    }
}

enum Stand {
    New,
    There(Arc<Made>),
    /// The card would not.
    Failed,
}

/// A texture of the files' on the card, with the levels from one on.
pub(super) struct Tex {
    me: Weak<Tex>,
    card: Arc<Card>,
    desc: D3D12_RESOURCE_DESC1,
    casts: Vec<DXGI_FORMAT>,
    /// Bytes of its finest level.
    finest: u64,
    /// The file's level that is its first one, the first of the file's that is filled, and how many it has.
    pub(super) base: u32,
    pub(super) held: u32,
    pub(super) levels: u32,
    made: Mutex<Stand>,
    /// Handles that have shown it. (Some do not any more.)
    pub(super) by: Mutex<Vec<u64>>,
}

impl Tex {
    /// For the levels of `key` from `first` on. The card is asked for it when somebody needs it.
    pub(super) fn new(card: &Arc<Card>, key: &Key, layout: &Layout, first: u32) -> Arc<Tex> {
        let l = &layout.desc;
        let held = first.min(l.mips - 1);
        let top = |n: u32| (n >> held).max(1);
        // (Some cards want whole blocks in the first level.)
        let broken = l.block > 1 && (!top(l.width).is_multiple_of(l.block) || !top(l.height).is_multiple_of(l.block));
        let base = if broken && !card.broken_blocks { 0 } else { held };
        let format = pc_format(key[8]);
        let casts = if typeless(format) { Vec::new() } else { members(format).filter(|&m| m != format).map(|m| DXGI_FORMAT(m as i32)).collect() };
        let depth = if tiles::volume(layout) { (l.depth >> base).max(1) } else { l.depth.max(1) };
        let desc = D3D12_RESOURCE_DESC1 {
            Dimension: D3D12_RESOURCE_DIMENSION(key[0] as i32),
            Width: u64::from((l.width >> base).max(1)),
            Height: (l.height >> base).max(1),
            DepthOrArraySize: depth as u16,
            MipLevels: (l.mips - base) as u16,
            Format: DXGI_FORMAT(format as i32),
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
            ..Default::default()
        };
        let finest = Rows::of(layout, base, 1).bytes();
        Arc::new_cyclic(|me| Tex {
            me: me.clone(),
            card: card.clone(),
            desc,
            casts,
            finest,
            base,
            held,
            levels: l.mips - base,
            made: Mutex::new(Stand::New),
            by: Mutex::default(),
        })
    }

    /// Where it lies now; it is made if it was not. `None`: the card would not.
    pub(super) fn there(&self) -> Option<Arc<Made>> {
        let mut made = lock(&self.made);
        if let Stand::New = *made {
            *made = self.make().map_or(Stand::Failed, Stand::There);
        }
        if let Stand::There(m) = &*made { Some(m.clone()) } else { None }
    }

    /// The card would not have it, and it stays like that.
    pub(super) fn refused(&self) -> bool {
        matches!(*lock(&self.made), Stand::Failed)
    }

    /// ... from now on, for tests.
    #[cfg(test)]
    pub(super) fn refuse(&self) {
        *lock(&self.made) = Stand::Failed;
    }

    /// Bytes of its memory (0 while it has none).
    pub(super) fn bytes(&self) -> u64 {
        if let Stand::There(m) = &*lock(&self.made) { m.place.bytes } else { 0 }
    }

    fn make(&self) -> Option<Arc<Made>> {
        let began = Instant::now();
        let made = self.placed().map_err(|why| self.card.failed(&format!("a texture of a file's: {why}"))).ok();
        let c = &self.card.counts;
        c.making.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Making, began.elapsed());
        if let Some(m) = &made {
            c.made.fetch_add(1, Relaxed);
            c.alive.fetch_add(1, Relaxed);
            c.alive_bytes.fetch_add(m.place.bytes, Relaxed);
        }
        made.map(Arc::new)
    }

    fn placed(&self) -> Result<Made, String> {
        let device = &self.card.device;
        let ask = |alignment: u64| {
            let desc = D3D12_RESOURCE_DESC1 { Alignment: alignment, ..self.desc };
            // SAFETY: a plain query.
            (unsafe { device.GetResourceAllocationInfo2(0, 1, &desc, None) }, desc)
        };
        let small = (self.finest <= STEP[1]).then(|| ask(STEP[0])).filter(|(i, _)| i.Alignment == STEP[0] && i.SizeInBytes < HEAP[0]);
        let kind = usize::from(small.is_none());
        let (info, desc) = small.unwrap_or_else(|| ask(0));
        if info.SizeInBytes == u64::MAX {
            return Err(format!("{:?}: no texture of a card's", self.desc));
        }
        let (heap, place) = self.card.take(kind, info.SizeInBytes, &self.me)?;
        let mut made: Option<ID3D12Resource> = None;
        let casts = (!self.casts.is_empty()).then_some(&self.casts[..]);
        // SAFETY: a stretch of a heap of ours that nobody else has; the description and the list live for the call.
        let created = unsafe { device.CreatePlacedResource2(&heap, place.at, &desc, D3D12_BARRIER_LAYOUT_COMMON, None, casts, &mut made) };
        match (created, made) {
            (Ok(()), Some(resource)) => Ok(Made { card: self.card.clone(), resource, place }),
            (created, _) => {
                self.card.give(place);
                Err(format!("{:?}: {created:?}", self.desc))
            }
        }
    }

    /// The number the card has for a level (the file's) of a slice.
    fn part(&self, level: u32, slice: u32) -> Option<u32> {
        let own = level.checked_sub(self.base).filter(|&l| l < self.levels)?;
        let slices = if self.desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(self.desc.DepthOrArraySize) };
        (slice < slices).then_some(own + slice * self.levels)
    }

    /// A view's words (`None`: of all there is) with the levels as this texture has them. `None`: the card has no such view of it.
    pub(super) fn view(&self, words: Option<&[u32; 10]>) -> Option<[u32; 10]> {
        let (dimension, depth) = (self.desc.Dimension, u32::from(self.desc.DepthOrArraySize));
        let volume = dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
        let own = self.desc.Format.0 as u32;
        let mut w = words.copied().unwrap_or_else(|| {
            let mut w = [0u32; 10];
            (w[2], w[5]) = (D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, u32::MAX);
            w[1] = match dimension {
                D3D12_RESOURCE_DIMENSION_TEXTURE1D => 2,
                D3D12_RESOURCE_DIMENSION_TEXTURE3D => 8,
                _ => 4,
            };
            if depth > 1 && !volume {
                (w[1], w[7]) = (w[1] + 1, depth);
            }
            w
        });
        // (A view with other dimensions than the texture's takes the card down.)
        let clamp = match (dimension, w[1]) {
            (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 2) | (D3D12_RESOURCE_DIMENSION_TEXTURE3D, 8) => 6,
            (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 3) => 8,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 4) => 7,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 5) => 9,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 9) if depth >= 6 => 6,
            (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 10) if depth >= 6 => 8,
            _ => return None,
        };
        let asked = match pc_format(w[0]) {
            0 => own,
            f => f,
        };
        w[0] = (!typeless(asked) && family(asked) == family(own)).then_some(asked)?;
        let (first, count) = (w[4], w[5]);
        let begin = first.max(self.held).saturating_sub(self.base).min(self.levels - 1);
        if count != u32::MAX {
            w[5] = first.saturating_add(count).saturating_sub(self.base).saturating_sub(begin).clamp(1, self.levels - begin);
        }
        w[4] = begin;
        w[clamp] = (f32::from_bits(w[clamp]) - self.base as f32).max(0.0).to_bits();
        decode::part(&w, false, self.levels, depth, volume)?;
        Some(w)
    }
}

/// A buffer rows are laid out in: ordinary memory the card can read.
struct Chunk {
    resource: ID3D12Resource,
    cpu: usize,
    bytes: u64,
}

#[derive(Default)]
struct Room {
    /// (Whoever has rows in one holds it: one only this list holds is free.)
    all: Vec<Arc<Chunk>>,
    /// The one rows are laid out in just now, and how much of it is taken.
    now: Option<(Arc<Chunk>, u64)>,
    /// When more than [`CHUNKS_KEPT`] were last needed at once. (Something is loaded all the time: by the last use none ever went back. The way is
    /// tequila-3070's, 23529203, by jestermaxxer; GPL-3.0-or-later.)
    rush: Option<Instant>,
}

/// Rows for some levels and slices of a texture, kept until the card has copied them.
pub(super) struct Upload {
    chunk: Arc<Chunk>,
    parts: Vec<(u32, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)>,
    bytes: u64,
}

/// A texture to be filled, for a handle that shows it when it is.
pub(super) struct Job {
    pub(super) handle: u64,
    pub(super) into: Arc<Tex>,
    pub(super) uploads: Vec<Upload>,
    /// Levels it has in common with an older one: that, and the parts (its, ours).
    pub(super) kept: Option<(Arc<Tex>, Vec<(u32, u32)>)>,
    /// When its first bytes were there.
    pub(super) since: Instant,
}

struct Event(HANDLE);
// SAFETY: an event's handle, which any thread may use.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Event {
    fn new() -> Result<Event, String> {
        // SAFETY: a plain creation.
        unsafe { CreateEventW(None, false, false, None) }.map(Event).map_err(err("an event"))
    }
}

#[derive(Default)]
pub(super) struct Counts {
    made: AtomicU64,
    /// Microseconds.
    making: AtomicU64,
    failed: AtomicU32,
    alive: AtomicU64,
    alive_bytes: AtomicU64,
    lists: AtomicU64,
    uploaded: AtomicU64,
    parts: AtomicU64,
    parts_kept: AtomicU64,
    /// Times somebody had to wait for room to lay rows out in.
    waits: AtomicU64,
    read_back: AtomicU64,
    /// Textures that moved, their bytes, and heaps that were to become empty: did, did not.
    moved: AtomicU64,
    moved_bytes: AtomicU64,
    emptied: AtomicU64,
    stubborn: AtomicU64,
    /// Heaps left as they are, as the others had no room for what is in them; empty ones that stayed for what comes next.
    no_room: AtomicU64,
    stayed: AtomicU64,
    /// Heaps from before the card was full that were to become empty.
    renewed: AtomicU64,
    /// Heaps made, the microseconds that took, and the longest of them.
    heaps: AtomicU64,
    heaps_took: AtomicU64,
    heaps_most: AtomicU64,
}

/// See the module.
pub(super) struct Card {
    device: ID3D12Device10,
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    /// The fence's last value. (Held while a list is sent: the values go up in the lists' order.)
    sent: Mutex<u64>,
    /// Textures in blocks may begin with a level that ends within one.
    broken_blocks: bool,
    heaps: Mutex<[Vec<Option<Heap>>; 2]>,
    /// Somebody makes a heap of this kind, without holding `heaps`: who finds no room either waits for that one. (Written while `heaps` is held.)
    making: [AtomicBool; 2],
    heap_made: Condvar,
    /// How far Windows is with the memory of new heaps, and the last value it was asked for.
    resident: ID3D12Fence,
    asked: Mutex<u64>,
    graves: Mutex<Vec<(ID3D12Resource, Place)>>,
    /// Textures that are to lie elsewhere.
    moves: Mutex<VecDeque<Weak<Tex>>>,
    /// Windows lets us have little more than we have.
    short: AtomicBool,
    /// When we last had more than Windows gives, and how much is left of that now.
    over: Mutex<(Option<Instant>, u64)>,
    /// So much lay in ordinary memory unseen when the heaps were last renewed for that, or less since.
    stayed: AtomicU64,
    room: Mutex<Room>,
    jobs: Mutex<VecDeque<Job>>,
    /// Handles somebody waits for just now: theirs go before the others.
    pub(super) first: Mutex<Vec<u64>>,
    /// Set when there is something to do; set when the card has come so far.
    woken: [Event; 2],
    adapter: Option<IDXGIAdapter3>,
    failures: Mutex<Vec<String>>,
    pub(super) counts: Counts,
}

/// Somebody makes a heap that others may find room in.
struct Making<'a>(&'a Card, usize);

impl Making<'_> {
    /// (While the heaps are held.)
    fn one(card: &Card, kind: usize) -> Making<'_> {
        card.making[kind].store(true, Relaxed);
        Making(card, kind)
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        let heaps = lock(&self.0.heaps);
        self.0.making[self.1].store(false, Relaxed);
        drop(heaps);
        self.0.heap_made.notify_all();
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        let sent = *lock(&self.sent);
        if sent > 0 {
            // SAFETY: our fence; without an event the call returns when it has come so far.
            let _ = unsafe { self.fence.SetEventOnCompletion(sent, HANDLE::default()) };
        }
        let asked = *lock(&self.asked);
        if asked > 0 {
            // SAFETY: as above.
            let _ = unsafe { self.resident.SetEventOnCompletion(asked, HANDLE::default()) };
        }
    }
}

impl Card {
    pub(super) fn new(device: &ID3D12Device) -> Result<Arc<Card>, String> {
        // SAFETY: plain creations and queries.
        unsafe {
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_COPY, ..Default::default() };
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&desc).map_err(err("the files' queue"))?;
            let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS8::default();
            let asked = device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS8, (&raw mut o).cast(), size_of_val(&o) as u32);
            let adapter = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)).and_then(|f| f.EnumAdapterByLuid(device.GetAdapterLuid())).ok();
            Ok(Arc::new(Card {
                queue,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("the files' fence"))?,
                sent: Mutex::new(0),
                broken_blocks: asked.is_ok() && o.UnalignedBlockTexturesSupported.as_bool(),
                heaps: Mutex::default(),
                making: Default::default(),
                heap_made: Condvar::new(),
                resident: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("the heaps' fence"))?,
                asked: Mutex::new(0),
                graves: Mutex::default(),
                moves: Mutex::default(),
                short: AtomicBool::new(false),
                over: Mutex::default(),
                stayed: AtomicU64::new(0),
                room: Mutex::default(),
                jobs: Mutex::default(),
                first: Mutex::default(),
                woken: [Event::new()?, Event::new()?],
                adapter,
                failures: Mutex::default(),
                counts: Counts::default(),
                device: device.cast().map_err(err("the device is no ID3D12Device10"))?,
            }))
        }
    }

    /// Counts what the card would not do, and says the first few.
    fn failed(&self, why: &str) {
        self.counts.failed.fetch_add(1, Relaxed);
        let mut all = lock(&self.failures);
        if all.len() < 12 && !all.iter().any(|w| w == why) {
            tracing::warn!(why, "PC renderer: a file's texture");
            all.push(why.to_owned());
        }
    }

    /// A stretch of a heap of this kind for a texture, and the heap.
    fn take(&self, kind: usize, bytes: u64, of: &Weak<Tex>) -> Result<(ID3D12Heap, Place), String> {
        let bytes = bytes.max(1).next_multiple_of(STEP[kind]);
        let size = HEAP[kind].max(bytes);
        // (One of a texture's own size has no room for others.)
        let shared = size == HEAP[kind];
        let over = lock(&self.over).0;
        let mut heaps = lock(&self.heaps);
        loop {
            // (Those from before the card was full come last, before them the empty ones: [`finds_room`] does not count on these.)
            let mut order: Vec<usize> = (0..heaps[kind].len()).collect();
            order.sort_by_key(|&n| heaps[kind][n].as_ref().map(|h| (Some(h.made) < over, h.used == 0)));
            for n in order {
                if let Some(h) = &mut heaps[kind][n]
                    && h.closing.is_none()
                    && let Some(at) = h.stretches.take(bytes)
                {
                    h.empty = None;
                    h.used += bytes;
                    h.of.insert(at, (of.clone(), bytes));
                    return Ok((h.heap.clone(), Place { kind, heap: n, at, bytes, ready: h.ready }));
                }
            }
            if !shared || !self.making[kind].load(Relaxed) {
                break;
            }
            heaps = self.heap_made.wait(heaps).unwrap_or_else(PoisonError::into_inner);
        }
        // (Nobody waits for Windows with the heaps in his hands: the others may find room in those there are.)
        let making = shared.then(|| Making::one(self, kind));
        drop(heaps);
        let (heap, ready, made) = self.new_heap(size)?;
        let mut stretches = Stretches::of(size);
        let at = stretches.take(bytes).ok_or("a heap too short")?;
        let of = BTreeMap::from([(at, (of.clone(), bytes))]);
        let new = Some(Heap { heap: heap.clone(), bytes: size, used: bytes, stretches, of, empty: None, closing: None, rests: None, no_room: None, made, ready });
        let mut heaps = lock(&self.heaps);
        let n = match heaps[kind].iter().position(Option::is_none) {
            Some(n) => {
                heaps[kind][n] = new;
                n
            }
            None => {
                heaps[kind].push(new);
                heaps[kind].len() - 1
            }
        };
        drop(heaps);
        drop(making);
        Ok((heap, Place { kind, heap: n, at, bytes, ready }))
    }

    /// A new heap, the value of [`Card::resident`] when its memory is there, and when it was begun.
    fn new_heap(&self, size: u64) -> Result<(ID3D12Heap, u64, Instant), String> {
        let began = Instant::now();
        let make = |more: D3D12_HEAP_FLAGS| {
            let desc = D3D12_HEAP_DESC {
                SizeInBytes: size,
                Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES | D3D12_HEAP_FLAG_CREATE_NOT_ZEROED | more,
                ..Default::default()
            };
            let mut heap: Option<ID3D12Heap> = None;
            // SAFETY: a plain creation.
            unsafe { self.device.CreateHeap(&desc, &mut heap) }.map(|()| heap)
        };
        // (On a full card Windows puts something away for it first, up to 77 ms by Darner's count. Only the lists that write into it wait for that.
        // Where that cannot be, it is made as any other.)
        let later = || {
            let heap = make(D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT).ok().flatten()?;
            self.comes(&heap).map(|ready| (heap, ready))
        };
        let (heap, ready) = match if heaps_later() { later() } else { None } {
            Some(made) => made,
            None => (make(D3D12_HEAP_FLAG_NONE).map_err(err("a heap for textures"))?.ok_or("no heap for textures")?, 0),
        };
        let took = began.elapsed().as_micros() as u64;
        self.counts.heaps.fetch_add(1, Relaxed);
        self.counts.heaps_took.fetch_add(took, Relaxed);
        self.counts.heaps_most.fetch_max(took, Relaxed);
        Ok((heap, ready, began))
    }

    /// Windows is to find memory for a heap that has none yet: the value of [`Card::resident`] when it has. `None`: it will not.
    fn comes(&self, heap: &ID3D12Heap) -> Option<u64> {
        let its = [Some(heap.cast::<ID3D12Pageable>().ok()?)];
        // (The values are signalled in the order they were asked for.)
        let mut asked = lock(&self.asked);
        // SAFETY: a live heap and our fence.
        unsafe { self.device.EnqueueMakeResident(D3D12_RESIDENCY_FLAG_NONE, &its, &self.resident, *asked + 1) }.ok()?;
        *asked += 1;
        Some(*asked)
    }

    /// How far Windows is with the heaps' memory. (A card that is gone says it is through with everything.)
    fn came(&self) -> u64 {
        // SAFETY: a plain query.
        unsafe { self.resident.GetCompletedValue() }
    }

    fn give(&self, p: Place) {
        let mut heaps = lock(&self.heaps);
        if let Some(Some(h)) = heaps[p.kind].get_mut(p.heap) {
            h.stretches.give(p.at, p.bytes);
            h.of.remove(&p.at);
            h.used -= p.bytes;
            if h.used == 0 {
                h.empty = Some(Instant::now());
            }
        }
    }

    /// Chooses the emptiest heap of either kind to become empty, if much of the heaps is free and the others have room for what is in it. Then all of
    /// its textures are to move.
    fn choose(&self) {
        let short = self.short.load(Relaxed);
        let mut moves = Vec::new();
        for (kind, heaps) in lock(&self.heaps).iter_mut().enumerate() {
            let (mut all, mut free, mut closing) = (0, 0, 0);
            for h in heaps.iter_mut().flatten() {
                if h.closing.is_some_and(|c| c.elapsed() >= STUBBORN) {
                    (h.closing, h.rests) = (None, Some(Instant::now()));
                    self.counts.stubborn.fetch_add(1, Relaxed);
                }
                // (An empty one that stays for a moment is no room to move into.)
                if h.used > 0 {
                    all += h.bytes;
                    free += h.bytes - h.used;
                }
                closing += usize::from(h.closing.is_some());
            }
            if closing >= if short { CLOSING } else { 1 } || free < (2 * HEAP[kind]).max(all / if short { 32 } else { 8 }) {
                continue;
            }
            // (Some is lost where the others have it in short stretches.)
            let fits = |h: &Heap| h.used <= h.bytes / 4 * 3 && h.used + h.used / 4 <= free - (h.bytes - h.used);
            let rested = |r: Option<Instant>| r.is_none_or(|r| r.elapsed() >= REST);
            let may = |h: &&Heap| h.closing.is_none() && h.used > 0 && fits(h) && rested(h.rests) && rested(h.no_room);
            let mut may: Vec<_> = heaps.iter().enumerate().filter_map(|(n, h)| h.as_ref().filter(may).map(|h| (h.used, n))).collect();
            may.sort_unstable();
            for (_, n) in may.into_iter().take(TRIES) {
                let room = !keeps_heaps() || finds_room(heaps, n);
                let Some(h) = &mut heaps[n] else { continue };
                if room {
                    h.closing = Some(Instant::now());
                    moves.extend(h.of.values().map(|(t, _)| t.clone()));
                    break;
                }
                // (Not looked at again and again: what is free elsewhere does not change that fast.)
                h.no_room = Some(Instant::now());
                self.counts.no_room.fetch_add(1, Relaxed);
            }
        }
        lock(&self.moves).extend(moves);
    }

    /// Chooses a heap from before the card was full to become empty, if there is room now. Its textures are to move, and lie on the card then.
    fn renew(&self) {
        let (over, room) = *lock(&self.over);
        let Some(over) = over.filter(|o| o.elapsed() >= CALM && room >= ROOMY) else { return };
        let mut heaps = lock(&self.heaps);
        // (While the card is short, [`Self::choose`] always has some on their way: waiting for none took minutes, and the scenery was drawn from ordinary
        // memory until then.)
        if heaps.iter().flatten().flatten().filter(|h| h.closing.is_some()).count() >= CLOSING {
            return;
        }
        let old = |h: &&mut Heap| h.made < over && h.closing.is_none() && h.used > 0 && h.rests.is_none_or(|r| r.elapsed() >= REST);
        // (The large ones first: most of the bytes are there.)
        if let Some(h) = heaps.iter_mut().rev().flatten().flatten().find(old) {
            h.closing = Some(Instant::now());
            lock(&self.moves).extend(h.of.values().map(|(t, _)| t.clone()));
            self.counts.renewed.fetch_add(1, Relaxed);
        }
    }

    /// Windows has `outside` bytes of what counts as the card's in ordinary memory ([`super::strayed`]), and does not say which. The files' textures go
    /// first, so their heaps are renewed as after an over-full card. What stays outside then is something else: only when more comes to it again.
    /// (Darner's `fetch_back`, dadeba34.)
    pub(super) fn strayed(&self, outside: u64) {
        if outside < self.stayed.fetch_min(outside, Relaxed) + OUTSIDE {
            return;
        }
        self.stayed.store(outside, Relaxed);
        lock(&self.over).0 = Some(Instant::now());
        tracing::info!("PC renderer: Windows has {} MiB of the card's memory outside: the files' textures move into new memory", outside >> 20);
    }

    /// Which card it is.
    pub(super) fn luid(&self) -> windows::Win32::Foundation::LUID {
        // SAFETY: a plain question.
        unsafe { self.device.GetAdapterLuid() }
    }

    /// Some of the textures that are to move.
    fn next_moves(&self) -> Vec<Arc<Tex>> {
        let (most, mut bytes) = MOVES[usize::from(self.short.load(Relaxed))];
        let mut moves = lock(&self.moves);
        let mut some = Vec::new();
        while some.len() < most
            && bytes > 0
            && let Some(t) = moves.pop_front()
        {
            if let Some(t) = t.upgrade() {
                bytes = bytes.saturating_sub(t.bytes());
                some.push(t);
            }
        }
        some
    }

    /// Bytes of the heaps, and how many of them nobody has.
    pub(super) fn memory(&self) -> (u64, u64) {
        let heaps = lock(&self.heaps);
        heaps.iter().flatten().flatten().fold((0, 0), |(all, free), h| (all + h.bytes, free + h.bytes - h.used))
    }

    /// Bytes copied into textures so far.
    pub(super) fn uploaded(&self) -> u64 {
        self.counts.uploaded.load(Relaxed)
    }

    /// What Windows lets us have of the card's memory, and what we have.
    pub(super) fn budget(&self) -> Option<(u64, u64)> {
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        // SAFETY: a plain query into our own structure.
        unsafe { self.adapter.as_ref()?.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) }.ok()?;
        info.Budget = super::card::room(info.Budget);
        // (What Windows still looks for room for need not be in its figures yet.)
        let came = self.came();
        let comes: u64 = lock(&self.heaps).iter().flatten().flatten().filter(|h| h.ready > came).map(|h| h.bytes).sum();
        self.short.store(info.CurrentUsage + comes + super::card::short_below() > info.Budget, Relaxed);
        let mut over = lock(&self.over);
        over.1 = info.Budget.saturating_sub(info.CurrentUsage + comes);
        if info.CurrentUsage > info.Budget {
            over.0 = Some(Instant::now());
        }
        Some((info.Budget, info.CurrentUsage))
    }

    fn chunk(&self, bytes: u64) -> Result<Arc<Chunk>, String> {
        // (Ordinary memory in the processor's caches: rows are laid out in no order the other kinds would like.)
        let props = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        let mut cpu = std::ptr::null_mut();
        // SAFETY: a plain creation, mapped for as long as it lives.
        unsafe {
            let desc = buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE);
            self.device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_CREATE_NOT_ZEROED, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made).map_err(err("room for rows"))?;
            let resource = made.ok_or("no room for rows")?;
            resource.Map(0, None, Some(&mut cpu)).map_err(err("its mapping"))?;
            Ok(Arc::new(Chunk { resource, cpu: cpu as usize, bytes }))
        }
    }

    /// Room for rows: a buffer and where in it. `patient`: if there is none, it is waited for until the card has done some of its work. (Not by
    /// whoever has something the worker needs for that.)
    fn room(&self, bytes: u64, patient: bool) -> Result<(Arc<Chunk>, u64), String> {
        if bytes > CHUNK / 2 {
            return Ok((self.chunk(bytes)?, 0));
        }
        let mut waited = false;
        loop {
            {
                let mut room = lock(&self.room);
                if let Some((chunk, taken)) = &mut room.now {
                    let at = taken.next_multiple_of(PLACEMENT);
                    if at + bytes <= chunk.bytes {
                        *taken = at + bytes;
                        return Ok((chunk.clone(), at));
                    }
                }
                room.now = None;
                if room.all.iter().filter(|c| Arc::strong_count(c) > 1).count() >= CHUNKS_KEPT {
                    room.rush = Some(Instant::now());
                }
                let free = room.all.iter().find(|c| Arc::strong_count(c) == 1).cloned();
                // (Only for the card, and only while it has something to do.)
                let next = match free {
                    Some(c) => Some(c),
                    None if room.all.len() < CHUNKS || !patient || !self.busy() => {
                        let c = self.chunk(CHUNK)?;
                        room.all.push(c.clone());
                        Some(c)
                    }
                    None => None,
                };
                if let Some(c) = next {
                    room.now = Some((c.clone(), bytes));
                    return Ok((c, 0));
                }
            }
            if !waited {
                self.counts.waits.fetch_add(1, Relaxed);
                waited = true;
            }
            std::thread::sleep(Duration::from_micros(300));
        }
    }

    /// Whether the card, or the worker, has something of ours to do.
    fn busy(&self) -> bool {
        // SAFETY: a plain query.
        !lock(&self.jobs).is_empty() || unsafe { self.fence.GetCompletedValue() } < *lock(&self.sent)
    }

    /// Lays pieces (level, slice) of a read out for `to`. Also which of them could be.
    pub(super) fn lay(&self, to: &Tex, read: &Read<'_>, pieces: &[(u32, u32)]) -> Option<(Upload, Vec<(u32, u32)>)> {
        let mut bytes = 0u64;
        let rows: Vec<(u64, Rows)> = pieces
            .iter()
            .map(|&(level, _)| {
                let r = Rows::of(read.image, level - read.shift, PITCH);
                let at = bytes.next_multiple_of(PLACEMENT);
                bytes = at + r.bytes();
                (at, r)
            })
            .collect();
        let (chunk, at) = self.room(bytes, true).map_err(|why| self.failed(&why)).ok()?;
        // SAFETY: a stretch of a mapped buffer that is this call's alone.
        let memory = unsafe { std::slice::from_raw_parts_mut((chunk.cpu + at as usize) as *mut u8, bytes as usize) };
        let laid = read.lay(pieces, &rows, memory);
        let (mut parts, mut done) = (Vec::with_capacity(pieces.len()), Vec::with_capacity(pieces.len()));
        for ((&(level, slice), (from, r)), ok) in pieces.iter().zip(&rows).zip(laid) {
            if ok && let Some(part) = to.part(level, slice) {
                parts.push((part, r.footprint(to.desc.Format, at + from)));
                done.push((level, slice));
            }
        }
        Some((Upload { chunk, parts, bytes }, done))
    }

    /// Rows of nothing, for pieces whose bytes never came.
    pub(super) fn blank(&self, to: &Tex, layout: &Layout, pieces: &[(u32, u32)]) -> Option<Upload> {
        let most = pieces.iter().map(|&(level, _)| Rows::of(layout, level, PITCH).bytes()).max()?;
        let (chunk, at) = self.room(most, false).map_err(|why| self.failed(&why)).ok()?;
        // SAFETY: as in `lay`.
        unsafe { std::ptr::write_bytes((chunk.cpu + at as usize) as *mut u8, 0, most as usize) };
        let part = |&(level, slice): &(u32, u32)| Some((to.part(level, slice)?, Rows::of(layout, level, PITCH).footprint(to.desc.Format, at)));
        Some(Upload { chunk, parts: pieces.iter().filter_map(part).collect(), bytes: most })
    }

    /// The parts of two textures of one file that hold the same level of the same slice.
    pub(super) fn common(old: &Tex, new: &Tex, level: u32, slice: u32) -> Option<(u32, u32)> {
        (level >= old.held).then(|| Some((old.part(level, slice)?, new.part(level, slice)?))).flatten()
    }

    /// Asks for a texture to be filled. Those of one handle are done in the order they were asked for.
    pub(super) fn send(&self, job: Job) {
        lock(&self.jobs).push_back(job);
        // SAFETY: our event.
        let _ = unsafe { SetEvent(self.woken[0].0) };
    }

    /// So far the card is. (One that is gone says it is through with everything.)
    fn reached(&self) -> u64 {
        // SAFETY: a plain query.
        unsafe { self.fence.GetCompletedValue() }
    }

    /// Jobs for one list.
    fn next(&self) -> Vec<Job> {
        let mut jobs = lock(&self.jobs);
        for handle in lock(&self.first).iter() {
            if jobs.iter().any(|j| j.handle == *handle) {
                let all: Vec<_> = jobs.iter().map(|j| (j.handle, Arc::as_ptr(&j.into), j.kept.as_ref().map(|k| Arc::as_ptr(&k.0)))).collect();
                // (From the last to the first, both times.)
                let these: Vec<Job> = with_all_before(&all, *handle).into_iter().filter_map(|n| jobs.remove(n)).collect();
                these.into_iter().for_each(|j| jobs.push_front(j));
            }
        }
        let (mut n, mut bytes) = (0, 0);
        while n < jobs.len().min(FEW) && bytes < AT_ONCE {
            bytes += jobs[n].uploads.iter().map(|u| u.bytes).sum::<u64>();
            n += 1;
        }
        jobs.drain(..n).collect()
    }

    /// Sends a closed list, and says which value the fence has when it is done. `ready`: what it names has its memory when [`Card::resident`] has come
    /// so far, and the queue waits for that.
    fn execute(&self, list: &ID3D12GraphicsCommandList7, ready: u64) -> Result<u64, String> {
        let list: ID3D12CommandList = list.cast().map_err(err("a list"))?;
        let mut sent = lock(&self.sent);
        if ready > self.came() {
            // SAFETY: our queue and fence, whose value Windows signals.
            unsafe { self.queue.Wait(&self.resident, ready) }.map_err(err("the wait for a heap's memory"))?;
        }
        // SAFETY: a closed list of our own; whoever sends it keeps what it names until the fence has come so far.
        unsafe {
            self.queue.ExecuteCommandLists(&[Some(list)]);
            self.queue.Signal(&self.fence, *sent + 1).map_err(err("the files' signal"))?;
        }
        *sent += 1;
        self.counts.lists.fetch_add(1, Relaxed);
        Ok(*sent)
    }

    fn list(&self) -> Result<(ID3D12CommandAllocator, ID3D12GraphicsCommandList7), String> {
        // SAFETY: plain creations.
        unsafe {
            let a: ID3D12CommandAllocator = self.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY).map_err(err("the files' allocator"))?;
            let l: ID3D12GraphicsCommandList7 = self.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &a, None).map_err(err("the files' list"))?;
            Ok((a, l))
        }
    }

    /// The rows of a level (the file's) as the card has them, slice after slice without gaps. Waits for the card.
    pub(super) fn read(&self, from: &Tex, layout: &Layout, level: u32) -> Option<Vec<u8>> {
        let read = || -> Result<Vec<u8>, String> {
            let made = from.there().ok_or("no texture")?;
            let texture = &made.resource;
            let r = Rows::of(layout, level, PITCH);
            let step = r.bytes().next_multiple_of(PLACEMENT);
            let slices = tiles::slices(layout);
            let props = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
            let desc = buffer_desc(step * u64::from(slices), D3D12_RESOURCE_FLAG_NONE);
            let mut to: Option<ID3D12Resource> = None;
            // SAFETY: a buffer with room for every slice's rows, read when the list that fills it has run.
            unsafe {
                self.device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut to).map_err(err("a buffer to read"))?;
                let to = to.ok_or("no buffer to read")?;
                let (_allocator, list) = self.list()?;
                for slice in 0..slices {
                    let part = from.part(level, slice).ok_or("a level it does not have")?;
                    let rows = r.footprint(from.desc.Format, step * u64::from(slice));
                    list.CopyTextureRegion(&of_rows(&to, rows), 0, 0, 0, &of_part(texture, part), None);
                }
                list.Close().map_err(err("a list that reads"))?;
                let value = self.execute(&list, made.place.ready)?;
                self.fence.SetEventOnCompletion(value, HANDLE::default()).map_err(err("the wait for a read"))?;
                let mut p = std::ptr::null_mut();
                to.Map(0, None, Some(&mut p)).map_err(err("the mapping of a read"))?;
                let mut all = Vec::with_capacity((u64::from(r.row) * u64::from(r.rows * r.depth * slices)) as usize);
                for slice in 0..slices as usize {
                    for row in 0..(r.rows * r.depth) as usize {
                        all.extend_from_slice(std::slice::from_raw_parts(p.cast::<u8>().add(slice * step as usize + row * r.pitch as usize), r.row as usize));
                    }
                }
                self.counts.read_back.fetch_add(1, Relaxed);
                Ok(all)
            }
        };
        read().map_err(|why| self.failed(&format!("read back: {why}"))).ok()
    }

    pub(super) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        let (all, free) = self.memory();
        let (heaps, small) = {
            let h = lock(&self.heaps);
            (h[1].iter().flatten().count(), h[0].iter().flatten().count())
        };
        let room = lock(&self.room).all.len();
        format!(
            "{} textures there with {} MiB in {heaps} heaps and {small} small ones ({} MiB, {} free); {} made in {:.0} ms ({} failed); {} lists copied {} MiB in {} parts and {} \
             from older textures; {room} buffers for rows, {} waits for room; {} read back; {} moved with {} MiB, {} heaps emptied so, {} not, {} left for want of room, {} kept for what came next; {} from before the card was full begun anew, {} MiB put away by Windows; {} heaps made in {:.0} ms, the longest {:.1}",
            n(&c.alive),
            n(&c.alive_bytes) >> 20,
            all >> 20,
            free >> 20,
            n(&c.made),
            n(&c.making) as f64 / 1000.0,
            c.failed.load(Relaxed),
            n(&c.lists),
            n(&c.uploaded) >> 20,
            n(&c.parts),
            n(&c.parts_kept),
            n(&c.waits),
            n(&c.read_back),
            n(&c.moved),
            n(&c.moved_bytes) >> 20,
            n(&c.emptied),
            n(&c.stubborn),
            n(&c.no_room),
            n(&c.stayed),
            n(&c.renewed),
            super::strayed::bytes() >> 20,
            n(&c.heaps),
            n(&c.heaps_took) as f64 / 1000.0,
            n(&c.heaps_most) as f64 / 1000.0,
        )
    }
}

fn of_part(texture: &ID3D12Resource, part: u32) -> D3D12_TEXTURE_COPY_LOCATION {
    location(texture, D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: part })
}
fn of_rows(buffer: &ID3D12Resource, rows: D3D12_PLACED_SUBRESOURCE_FOOTPRINT) -> D3D12_TEXTURE_COPY_LOCATION {
    location(buffer, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: rows })
}
fn location(resource: &ID3D12Resource, kind: D3D12_TEXTURE_COPY_TYPE, what: D3D12_TEXTURE_COPY_LOCATION_0) -> D3D12_TEXTURE_COPY_LOCATION {
    // SAFETY: the interface's own pointer, borrowed for a call during which the caller's lives.
    let borrowed = unsafe { std::mem::transmute::<usize, ManuallyDrop<Option<ID3D12Resource>>>(resource.as_raw() as usize) };
    D3D12_TEXTURE_COPY_LOCATION { pResource: borrowed, Type: kind, Anonymous: what }
}

/// What the card is through with.
pub(super) enum Done {
    Filled(Job),
    /// The texture lies elsewhere now: whoever shows it shows that.
    Moved(Arc<Tex>),
}

/// The jobs of a handle, and those before them that have to stay before them: whatever fills a texture they fill or copy from, and older ones of the same
/// handles. The last first. A job: its handle, the texture it fills, and the one it copies from.
fn with_all_before<T: PartialEq + Copy>(jobs: &[(u64, T, Option<T>)], handle: u64) -> Vec<usize> {
    let (mut handles, mut textures, mut these) = (vec![handle], Vec::new(), Vec::new());
    for (n, &(its, into, from)) in jobs.iter().enumerate().rev() {
        if handles.contains(&its) || textures.contains(&into) {
            handles.push(its);
            textures.push(into);
            textures.extend(from);
            these.push(n);
        }
    }
    these
}

/// A list on its way: the fence's value when it is done, what it does, what it was recorded with, and all it names.
struct Flight {
    value: u64,
    jobs: Vec<Job>,
    moves: Vec<(Arc<Tex>, Arc<Made>)>,
    recorded: Recorded,
    _held: Vec<Arc<Made>>,
}

type Recorded = (ID3D12CommandAllocator, ID3D12GraphicsCommandList7);

/// `LARP_PC_RENDER_RENEW=0`: what Windows put into ordinary memory stays there until it goes by itself.
fn renews() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_RENEW").map_or(true, |v| v.trim() != "0"))
}

/// `LARP_PC_RENDER_HEAPS_LATER=0`: who makes a heap waits until Windows has its memory.
fn heaps_later() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_HEAPS_LATER").map_or(true, |v| v.trim() != "0"))
}

/// `LARP_PC_RENDER_HEAPS_KEPT=0`: a full card gives every empty heap back at once, and heaps are emptied whether the others have room or not.
fn keeps_heaps() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_HEAPS_KEPT").map_or(true, |v| v.trim() != "0"))
}

/// When all of these have their memory ([`Card::resident`]).
fn last_ready<'a>(all: impl IntoIterator<Item = &'a Arc<Made>>) -> u64 {
    all.into_iter().map(|m| m.place.ready).max().unwrap_or(0)
}

/// Records the copies of some jobs; `held`: what lists that name it need to live.
fn fill(card: &Card, list: &ID3D12GraphicsCommandList7, jobs: &[Job], held: &mut Vec<Arc<Made>>) {
    let c = &card.counts;
    for job in jobs {
        let Some(into) = job.into.there() else { continue };
        // SAFETY: the list names textures and buffers the jobs and `held` hold, which are kept until it has run.
        unsafe {
            if let Some((old, parts)) = &job.kept
                && let Some(old) = old.there()
            {
                // (The older one may have been filled a moment ago, in this list.)
                let b = [D3D12_GLOBAL_BARRIER {
                    SyncBefore: D3D12_BARRIER_SYNC_COPY,
                    SyncAfter: D3D12_BARRIER_SYNC_COPY,
                    AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
                    AccessAfter: D3D12_BARRIER_ACCESS_COPY_SOURCE,
                }];
                list.Barrier(&[D3D12_BARRIER_GROUP {
                    Type: D3D12_BARRIER_TYPE_GLOBAL,
                    NumBarriers: 1,
                    Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: b.as_ptr() },
                }]);
                for &(from, to) in parts {
                    list.CopyTextureRegion(&of_part(&into.resource, to), 0, 0, 0, &of_part(&old.resource, from), None);
                }
                c.parts_kept.fetch_add(parts.len() as u64, Relaxed);
                held.push(old);
            }
            for u in &job.uploads {
                for (part, rows) in &u.parts {
                    list.CopyTextureRegion(&of_part(&into.resource, *part), 0, 0, 0, &of_rows(&u.chunk.resource, *rows), None);
                }
                c.parts.fetch_add(u.parts.len() as u64, Relaxed);
                c.uploaded.fetch_add(u.bytes, Relaxed);
            }
        }
        held.push(into);
    }
}

/// The thread that sends textures to the card and says when they are there.
#[derive(Default)]
pub(super) struct Worker {
    flights: VecDeque<Flight>,
    idle: Vec<Recorded>,
    tidied: Option<Instant>,
}

impl Worker {
    /// Sends what is to be sent, and gives `done` every job the card is through with, in their order. Whether it tidied up.
    pub(super) fn turn(&mut self, card: &Card, done: &mut dyn FnMut(Done)) -> bool {
        loop {
            let jobs = card.next();
            if jobs.is_empty() {
                break;
            }
            // (What cannot be sent is over as well: its handle must not wait for it.)
            let mut held = Vec::new();
            match self.record(card, |list| {
                fill(card, list, &jobs, &mut held);
                last_ready(&held)
            }) {
                Ok((value, recorded)) => self.flights.push_back(Flight { value, jobs, moves: Vec::new(), recorded, _held: held }),
                Err(why) => {
                    card.failed(&why);
                    self.land(card, u64::MAX, done);
                    jobs.into_iter().for_each(|j| done(Done::Filled(j)));
                }
            }
            // (Some may be there already while more are sent.)
            self.land(card, card.reached(), done);
        }
        if self.flights.len() < 2 {
            self.moves(card);
        }
        self.land(card, card.reached(), done);
        let graves = std::mem::take(&mut *lock(&card.graves));
        for (resource, place) in graves {
            drop(resource);
            card.give(place);
            card.counts.alive.fetch_sub(1, Relaxed);
            card.counts.alive_bytes.fetch_sub(place.bytes, Relaxed);
        }
        let tidy = self.tidied.is_none_or(|t| t.elapsed() >= TIDY);
        if tidy {
            self.tidied = Some(Instant::now());
            Self::tidy(card);
        }
        tidy
    }

    /// Whether the card has nothing to do for us.
    #[cfg(test)]
    pub(super) fn idle(&self, card: &Card) -> bool {
        self.flights.is_empty() && lock(&card.jobs).is_empty() && lock(&card.moves).is_empty()
    }

    /// Sends some textures to other places.
    fn moves(&mut self, card: &Card) {
        let some = card.next_moves();
        if some.is_empty() {
            return;
        }
        // (Copies of whole textures nobody writes. What was in their places before is of no interest.)
        let (mut moves, mut held) = (Vec::with_capacity(some.len()), Vec::with_capacity(some.len()));
        for t in some {
            if let Some((old, new)) = t.there().zip(t.make()) {
                held.push(old);
                moves.push((t, new));
            }
        }
        // SAFETY: two textures of one description each; both are held until the list has run.
        let copies = |list: &ID3D12GraphicsCommandList7| {
            held.iter().zip(&moves).for_each(|(old, (_, new))| unsafe { list.CopyResource(&new.resource, &old.resource) });
            last_ready(held.iter().chain(moves.iter().map(|(_, new)| new)))
        };
        match self.record(card, copies) {
            Ok((value, recorded)) => self.flights.push_back(Flight { value, jobs: Vec::new(), moves, recorded, _held: held }),
            Err(why) => card.failed(&why),
        }
    }

    /// Everything until the fence's value `reached` is done.
    fn land(&mut self, card: &Card, reached: u64, done: &mut dyn FnMut(Done)) {
        while let Some(f) = self.flights.front() {
            if f.value > reached {
                break;
            }
            if reached == u64::MAX {
                // SAFETY: our fence; without an event the call returns when it has come so far.
                let _ = unsafe { card.fence.SetEventOnCompletion(f.value, HANDLE::default()) };
            }
            let f = self.flights.pop_front().expect("just seen");
            f.jobs.into_iter().for_each(|j| done(Done::Filled(j)));
            for (t, new) in f.moves {
                card.counts.moved.fetch_add(1, Relaxed);
                card.counts.moved_bytes.fetch_add(new.place.bytes, Relaxed);
                *lock(&t.made) = Stand::There(new);
                done(Done::Moved(t));
            }
            self.idle.push(f.recorded);
        }
    }

    /// `what` records, and says for which value of [`Card::resident`] the list has to wait.
    fn record(&mut self, card: &Card, what: impl FnOnce(&ID3D12GraphicsCommandList7) -> u64) -> Result<(u64, Recorded), String> {
        // SAFETY: a list of our own whose last run is over.
        unsafe {
            let (allocator, list) = match self.idle.pop() {
                Some((a, l)) => {
                    a.Reset().map_err(err("the files' allocator again"))?;
                    l.Reset(&a, None).map_err(err("the files' list again"))?;
                    (a, l)
                }
                None => card.list()?,
            };
            let ready = what(&list);
            list.Close().map_err(err("the files' list"))?;
            Ok((card.execute(&list, ready)?, (allocator, list)))
        }
    }

    /// Gives back what nobody has used for a while.
    fn tidy(card: &Card) {
        let mut gone = Vec::new();
        let (short, came) = (card.short.load(Relaxed), card.came());
        let over = lock(&card.over).0;
        for (kind, heaps) in lock(&card.heaps).iter_mut().enumerate() {
            // On a full card one empty heap stays for what comes next, but none from before it was full. (Given back at once it had to be made again a
            // moment later, and Windows had to put something away for it: some 3 fps on a card with 8 GB, by Darner's 738fa445, after which this is.)
            let mut spare = short && keeps_heaps();
            for h in heaps {
                // (One whose memory is still on its way stays until that is there.)
                let Some((is, empty)) = h.as_mut().filter(|h| h.ready <= came).and_then(|h| h.empty.map(|e| (h, e))) else { continue };
                card.counts.emptied.fetch_add(u64::from(is.closing.is_some()), Relaxed);
                if spare && empty.elapsed() < KEPT && is.bytes == HEAP[kind] && Some(is.made) >= over {
                    spare = false;
                    card.counts.stayed.fetch_add(u64::from(is.closing.take().is_some()), Relaxed);
                } else if short || is.closing.is_some() || empty.elapsed() >= KEPT {
                    gone.extend(h.take());
                }
            }
        }
        // (What lies in ordinary memory comes first: that is what a picture waits for.)
        if renews() {
            card.renew();
        }
        card.choose();
        let chunks = {
            let mut room = lock(&card.room);
            if room.rush.is_some_and(|r| r.elapsed() >= KEPT) && room.all.len() > CHUNKS_KEPT {
                room.now = None;
                let (free, held): (Vec<_>, Vec<_>) = room.all.drain(..).partition(|c| Arc::strong_count(c) == 1);
                let mut free = free.into_iter();
                room.all = held;
                room.all.extend(free.by_ref().take(CHUNKS_KEPT));
                free.collect()
            } else {
                Vec::new()
            }
        };
        // (Outside the locks: it takes a while.)
        drop((gone, chunks));
    }

    /// Sleeps until there is something to do.
    pub(super) fn wait(&self, card: &Card) {
        if let Some(f) = self.flights.front() {
            // SAFETY: our fence and event.
            let _ = unsafe { card.fence.SetEventOnCompletion(f.value, card.woken[1].0) };
        }
        // SAFETY: our events.
        unsafe { WaitForMultipleObjects(&[card.woken[0].0, card.woken[1].0], false, NAP.as_millis() as u32) };
    }
}

#[cfg(test)]
mod tests {
    use super::super::files_tiles::tests::{described, painted};
    use super::super::testgpu::Gpu;
    use super::*;

    /// The one somebody waits for goes first, with all it is made of and what its handle got before, in their order.
    #[test]
    fn what_somebody_waits_for_goes_before_the_others() {
        // Handle, texture, the one it copies from.
        let jobs = [(1, 'a', None), (2, 'b', None), (3, 'c', Some('a')), (2, 'd', None), (4, 'e', Some('b')), (5, 'f', None), (3, 'g', None)];
        assert_eq!(with_all_before(&jobs, 5), [5]);
        assert_eq!(with_all_before(&jobs, 4), [4, 1]);
        assert_eq!(with_all_before(&jobs, 3), [6, 2, 0]);
        assert_eq!(with_all_before(&jobs, 2), [3, 1]);
        assert_eq!(with_all_before(&jobs, 9), [0usize; 0]);
    }

    #[test]
    fn stretches_are_dealt_out_the_shortest_first_and_join_again() {
        let mut s = Stretches::of(100);
        assert_eq!((s.take(30), s.take(10), s.take(40), s.take(30)), (Some(0), Some(30), Some(40), None));
        s.give(0, 30);
        s.give(40, 40);
        // 0..30, 40..100: the shortest that is long enough.
        assert_eq!((s.longest, s.take(25), s.take(5)), (60, Some(0), Some(25)));
        s.give(30, 10);
        assert_eq!((s.longest, s.free.clone()), (70, BTreeMap::from([(30, 70)])));
        s.give(25, 5);
        s.give(0, 25);
        assert_eq!((s.longest, s.free.clone()), (100, BTreeMap::from([(0, 100)])));
        assert_eq!(s.take(100), Some(0));
        assert_eq!((s.longest, s.take(1)), (0, None));
    }

    fn settle(card: &Card, worker: &mut Worker) -> Vec<u64> {
        let mut done = Vec::new();
        loop {
            worker.turn(card, &mut |d| {
                if let Done::Filled(j) = d {
                    done.push(j.handle);
                }
            });
            if worker.idle(card) {
                return done;
            }
            worker.wait(card);
        }
    }

    /// Textures of the kinds there are in the files: filled by the copying queue in the layout they stay in, with levels of an older one, read back
    /// byte for byte, and their memory dealt out again; and the debug layer has nothing to say.
    #[test]
    fn textures_are_filled_and_read_back_as_they_were_painted() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        for (n, k) in [
            described(3, 512, 256, 1, 10, 98),
            described(3, 256, 256, 3, 9, 71),
            described(3, 60, 36, 1, 1, 28),
            described(3, 128, 128, 6, 8, 95),
            described(4, 64, 64, 32, 7, 28),
            described(3, 2048, 2048, 1, 12, 98),
        ]
        .into_iter()
        .enumerate()
        {
            let l = tiles::layout(&k).expect("a layout");
            let (tiled, painted) = painted(&l, 77 + n as u32);
            let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
            // The levels from 2 on by themselves (of what has as many), then all, for which those are taken over.
            let first = if l.desc.mips > 4 && !tiles::volume(&l) { 2 } else { 0 };
            let old = Tex::new(&card, &k, &l, first);
            let (upload, done) = card.lay(&old, &read, &read.pieces((first, l.desc.mips)).0).expect("room");
            assert_eq!(done.len() as u32, (l.desc.mips - first) * tiles::slices(&l));
            let now = Instant::now();
            card.send(Job { handle: 1, into: old.clone(), uploads: vec![upload], kept: None, since: now });
            let new = Tex::new(&card, &k, &l, 0);
            let kept: Vec<(u32, u32)> = (first..l.desc.mips).flat_map(|m| (0..tiles::slices(&l)).map(move |s| (m, s))).filter_map(|(m, s)| Card::common(&old, &new, m, s)).collect();
            let uploads = if first > 0 { vec![card.lay(&new, &read, &read.pieces((0, first)).0).expect("room").0] } else { Vec::new() };
            card.send(Job { handle: 2, into: new.clone(), uploads, kept: Some((old.clone(), kept)), since: now });
            assert_eq!(settle(&card, &mut worker), [1, 2]);
            for level in 0..l.desc.mips {
                let want: Vec<u8> = (0..tiles::slices(&l)).flat_map(|s| painted[&(level, s)].clone()).collect();
                assert_eq!(card.read(&new, &l, level).expect("read"), want, "level {level} of {k:?}");
                assert_eq!(card.read(&old, &l, level), (level >= first).then_some(want), "level {level} of the older one");
            }
            // Views, with the file's levels.
            let mut view = [0u32; 10];
            (view[1], view[2], view[4], view[5]) = (if tiles::volume(&l) { 8 } else { 4 }, 0x1688, 1, l.desc.mips - 1);
            if l.desc.mips > 1 {
                let w = old.view(Some(&view)).expect("a view");
                assert_eq!((w[0], w[4], w[5]), (k[8], 1u32.max(first) - first, l.desc.mips - first.max(1)));
            }
            assert!(new.view(None).is_some());
            view[1] = if tiles::volume(&l) { 4 } else { 8 };
            assert!(new.view(Some(&view)).is_none(), "other dimensions");
            view[1] = 9;
            assert_eq!(new.view(Some(&view)).is_some(), l.slices == 6 && !tiles::volume(&l), "a cube");
        }
        println!("{}", card.line());
        let (all, _) = card.memory();
        settle(&card, &mut worker);
        assert_eq!(card.memory(), (all, all), "all of it is free again");
        // (Four of the older ones were asked for the two levels they do not have.)
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 4 * 2), "{:?}", lock(&card.failures));
        println!("{:?}", card.budget());
    }

    /// Many textures, most of which go again: those that are left move together, are the same as before, and the memory goes back.
    #[test]
    fn what_is_left_in_many_heaps_moves_into_few() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let kinds = [described(3, 1024, 1024, 1, 11, 98), described(3, 128, 128, 1, 8, 28)];
        let mut all = Vec::new();
        for n in 0..960u32 {
            let k = kinds[usize::from(n >= 160)];
            let l = tiles::layout(&k).expect("a layout");
            let t = Tex::new(&card, &k, &l, 0);
            // (A few are looked into later.)
            let shown = n % 40 == 7;
            let mut painted_ = BTreeMap::new();
            let mut uploads = Vec::new();
            if shown {
                let (tiled, pieces) = painted(&l, n);
                let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
                uploads.push(card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0);
                painted_ = pieces;
            }
            card.send(Job { handle: u64::from(n), into: t.clone(), uploads, kept: None, since: Instant::now() });
            all.push((t, l, painted_));
        }
        settle(&card, &mut worker);
        let (before, _) = card.memory();
        let was: Vec<Arc<Made>> = all.iter().filter(|(.., p)| !p.is_empty()).filter_map(|(t, ..)| t.there()).collect();
        // One of eight stays, among them those that are looked into.
        let mut n = 0;
        all.retain(|(.., p)| {
            n += 1;
            n % 8 == 0 || !p.is_empty()
        });
        let began = Instant::now();
        let mut moved = 0;
        while began.elapsed() < Duration::from_secs(8) {
            worker.turn(&card, &mut |d| moved += usize::from(matches!(d, Done::Moved(_))));
            worker.wait(&card);
            // (What was shown is held for some frames in the game.)
            let (all, free) = card.memory();
            if was.is_empty() && all < before / 3 && free < all / 2 {
                break;
            }
            if began.elapsed() > Duration::from_secs(1) && !was.is_empty() {
                break;
            }
        }
        drop(was);
        while began.elapsed() < Duration::from_secs(8) && card.memory().0 >= before / 3 {
            worker.turn(&card, &mut |d| moved += usize::from(matches!(d, Done::Moved(_))));
            worker.wait(&card);
        }
        println!("{} -> {} MiB, {moved} moved: {}", before >> 20, card.memory().0 >> 20, card.line());
        assert!(moved > 20 && card.memory().0 < before / 3, "{}", card.line());
        settle(&card, &mut worker);
        for (t, l, pieces) in all.iter().filter(|(.., p)| !p.is_empty()) {
            for level in 0..l.desc.mips {
                assert!(card.read(t, l, level).expect("read") == pieces[&(level, 0)], "level {level}");
            }
        }
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// The card was full: everything lies in new heaps soon after there is room again, with the same texels, and that is all.
    /// A texture of 5 MiB alone in a heap, and in the others holes of two: it stays where it is, until one of them has room.
    #[test]
    fn a_heap_is_only_emptied_when_the_others_have_a_stretch_for_all_of_it() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        card.short.store(true, Relaxed);
        let take = |mib: u64| card.take(1, mib << 20, &Weak::new()).expect("a place").1;
        let mut all: Vec<Place> = (0..9).flat_map(|_| [3, 2, 3, 2, 3, 3]).map(take).collect();
        assert_eq!(all.last().expect("some").heap, 8, "nine full heaps");
        all.iter().filter(|p| p.bytes == 2 << 20).for_each(|&p| card.give(p));
        all.retain(|p| p.bytes != 2 << 20);
        let alone = take(5);
        assert_eq!(alone.heap, 9);
        let closing = || lock(&card.heaps)[1].iter().flatten().filter(|h| h.closing.is_some()).count();
        card.choose();
        assert_eq!(closing(), 0, "there is no room for it");
        assert!(card.counts.no_room.load(Relaxed) >= 1);
        // (The first of a heap and the hole behind it: 5 MiB.)
        card.give(all[0]);
        lock(&card.heaps)[1].iter_mut().flatten().for_each(|h| h.no_room = None);
        card.choose();
        assert_eq!(closing(), 1);
        assert!(lock(&card.heaps)[1][alone.heap].as_ref().expect("the heap").closing.is_some());
        assert_eq!(take(5).heap, 0, "where it was to go");
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// On a full card one empty heap stays for a moment and is used again; the others go, and so does that one when nobody wanted it.
    #[test]
    fn a_full_card_keeps_one_empty_heap_for_a_moment() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let take = |mib: u64| card.take(1, mib << 20, &Weak::new()).expect("a place").1;
        // (One whose memory is still on its way does not go.)
        let tidy = || {
            // SAFETY: the card's fence; without an event the call returns when it has come so far.
            unsafe { card.resident.SetEventOnCompletion(*lock(&card.asked), HANDLE::default()) }.expect("the heaps' memory");
            Worker::tidy(&card);
        };
        let there = || lock(&card.heaps)[1].iter().map(Option::is_some).collect::<Vec<_>>();
        let two = [take(16), take(16)];
        two.into_iter().for_each(|p| card.give(p));
        lock(&card.heaps)[1][0].as_mut().expect("a heap").closing = Some(Instant::now());
        card.short.store(true, Relaxed);
        tidy();
        assert_eq!(there(), [true, false]);
        let again = take(4);
        assert_eq!((again.heap, there()), (0, vec![true, false]), "the one that stayed is used again");
        card.give(again);
        lock(&card.heaps)[1][0].as_mut().expect("the heap").empty = Instant::now().checked_sub(2 * KEPT);
        tidy();
        assert_eq!(there(), [false, false]);
        // None from before the card was full stays.
        card.give(take(4));
        lock(&card.over).0 = Some(Instant::now());
        tidy();
        assert_eq!(there(), [false, false]);
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    #[test]
    fn heaps_from_before_the_card_was_full_are_renewed_once() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let k = described(3, 1024, 1024, 1, 11, 98);
        let l = tiles::layout(&k).expect("a layout");
        let all: Vec<_> = (0..80u32)
            .map(|n| {
                let t = Tex::new(&card, &k, &l, 0);
                let (tiled, pieces) = painted(&l, n);
                let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
                let uploads = vec![card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0];
                card.send(Job { handle: u64::from(n), into: t.clone(), uploads, kept: None, since: Instant::now() });
                (t, pieces)
            })
            .collect();
        settle(&card, &mut worker);
        let heaps = lock(&card.heaps)[1].iter().flatten().count() as u64;
        assert!(heaps > 1);
        let play = |worker: &mut Worker, seconds: f32| {
            let began = Instant::now();
            while began.elapsed().as_secs_f32() < seconds {
                worker.turn(&card, &mut |_| ());
                worker.wait(&card);
            }
        };
        // Full a moment ago: not yet. Long enough ago, but without room: not either.
        let full = Instant::now();
        *lock(&card.over) = (Some(full), 1 << 30);
        play(&mut worker, 0.6);
        *lock(&card.over) = (Some(full - CALM), 0);
        play(&mut worker, 0.6);
        assert_eq!(card.counts.renewed.load(Relaxed), 0);
        // (The heaps are older than that by the books.)
        lock(&card.heaps).iter_mut().flatten().flatten().for_each(|h| h.made = full - 2 * CALM);
        *lock(&card.over) = (Some(full - CALM), 1 << 30);
        // One that is on its way for another reason keeps the others waiting only when there are enough of them.
        lock(&card.heaps)[1][0].as_mut().expect("a heap").closing = Some(Instant::now());
        (0..5).for_each(|_| card.renew());
        assert_eq!(card.counts.renewed.swap(0, Relaxed), (CLOSING as u64 - 1).min(heaps - 1));
        lock(&card.heaps).iter_mut().flatten().flatten().for_each(|h| h.closing = None);
        lock(&card.moves).clear();
        // What Windows put away unseen begins it as well, and what stays does not begin it again.
        *lock(&card.over) = (None, 1 << 30);
        card.strayed(OUTSIDE - 1);
        assert!(lock(&card.over).0.is_none());
        card.strayed(2 * OUTSIDE);
        assert!(lock(&card.over).0.take().is_some());
        card.strayed(2 * OUTSIDE);
        card.strayed(OUTSIDE);
        assert!(lock(&card.over).0.is_none());
        card.strayed(2 * OUTSIDE);
        assert!(lock(&card.over).0.is_some());
        *lock(&card.over) = (Some(full - CALM), 1 << 30);
        play(&mut worker, 4.0);
        assert_eq!(card.counts.renewed.load(Relaxed), heaps, "{}", card.line());
        assert!(lock(&card.heaps).iter().flatten().flatten().all(|h| h.made > full));
        play(&mut worker, 1.0);
        assert_eq!((card.counts.renewed.load(Relaxed), card.counts.stubborn.load(Relaxed)), (heaps, 0));
        for (t, pieces) in &all {
            assert!(card.read(t, &l, 0).expect("read") == pieces[&(0, 0)]);
        }
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0));
    }

    /// Of an sRGB texture and one without a kind of numbers, views of every kind its bits are read as.
    #[test]
    fn a_texture_shows_as_any_of_its_family() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        for (format, views, not) in [(99, vec![98, 99, 0], 71), (70, vec![71, 72], 0), (29, vec![28, 29, 30], 24)] {
            let k = described(3, 64, 64, 1, 7, format);
            let t = Tex::new(&card, &k, &tiles::layout(&k).expect("a layout"), 1);
            let made = t.there().expect("a texture");
            let heap: ID3D12DescriptorHeap = {
                let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 1, ..Default::default() };
                // SAFETY: a plain creation.
                unsafe { gpu.device.CreateDescriptorHeap(&desc) }.expect("a heap")
            };
            let view = |f: u32| t.view(Some(&[f, 4, 0x1688, 0, 0, 7, 0, 0, 0, 0]));
            for f in views {
                let w = view(f).unwrap_or_else(|| panic!("{format} as {f}"));
                assert_eq!((w[4], w[5]), (0, 6));
                let desc = super::super::textures::as_desc::<D3D12_SHADER_RESOURCE_VIEW_DESC, 10>(&w);
                // SAFETY: a view of a live texture in a heap of ours.
                unsafe { gpu.device.CreateShaderResourceView(&made.resource, Some(&desc), heap.GetCPUDescriptorHandleForHeapStart()) };
            }
            assert!(view(not).is_none(), "{format} as {not}");
        }
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// Eight threads that need room at once make as many heaps as that takes and no more, and get different places.
    #[test]
    fn who_finds_no_room_waits_for_the_heap_that_is_being_made() {
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let bytes = 2 << 20;
        let mut places: Vec<Place> = std::thread::scope(|s| {
            let one = || (0..16).map(|_| card.take(1, bytes, &Weak::new()).expect("a heap").1).collect::<Vec<_>>();
            let all: Vec<_> = (0..8).map(|_| s.spawn(one)).collect();
            all.into_iter().flat_map(|t| t.join().expect("a thread")).collect()
        });
        assert_eq!(lock(&card.heaps)[1].iter().flatten().count() as u64, (8 * 16 * bytes).div_ceil(HEAP[1]), "{}", card.line());
        places.sort_by_key(|p| (p.heap, p.at));
        assert!(places.windows(2).all(|p| (p[0].heap, p[0].at) != (p[1].heap, p[1].at)));
        assert!(!card.making[1].load(Relaxed) && *lock(&card.asked) > 0, "none had its memory later");
        places.into_iter().for_each(|p| card.give(p));
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }

    /// A heap whose memory is not there yet: what is to be written into it waits, and it does not go back before; then the texture is as painted.
    #[test]
    fn a_list_waits_for_the_memory_it_writes_to() {
        // (In a process of its own: Windows held a process's threads up for good when one ended a queue while another of its queues waited for a value
        // that only the processor signals. The heaps' values come from Windows itself.)
        const CHILD: &str = "LARP_TEST_HEAP_COMES";
        if std::env::var_os(CHILD).is_none() {
            let me = std::env::current_exe().expect("this program");
            let output = std::process::Command::new(me)
                .args(["--exact", std::thread::current().name().expect("a name"), "--nocapture"])
                .env(CHILD, "1")
                .output()
                .expect("the test by itself");
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success() && text.contains("1 passed;"), "{text}{}", String::from_utf8_lossy(&output.stderr));
            return;
        }
        let Some(gpu) = Gpu::get() else { return };
        let card = Card::new(&gpu.device).expect("a card");
        let mut worker = Worker::default();
        let k = described(3, 256, 256, 1, 9, 98);
        let l = tiles::layout(&k).expect("a layout");
        let (tiled, painted) = painted(&l, 7);
        let read = Read { bytes: &tiled, offset: 0, image: &l, shift: 0 };
        let send = |n: u64| {
            let t = Tex::new(&card, &k, &l, 0);
            let upload = card.lay(&t, &read, &read.pieces((0, l.desc.mips)).0).expect("room").0;
            card.send(Job { handle: n, into: t.clone(), uploads: vec![upload], kept: None, since: Instant::now() });
            t
        };
        let first = send(1);
        settle(&card, &mut worker);
        let place = first.there().expect("a place").place;
        // As if Windows were still looking for room. (A test that fails must not leave the card waiting for good.)
        struct Comes(ID3D12Fence, u64);
        impl Drop for Comes {
            fn drop(&mut self) {
                // SAFETY: a fence that lives as long as this does.
                let _ = unsafe { self.0.Signal(self.1) };
            }
        }
        let late = {
            let mut asked = lock(&card.asked);
            *asked += 1;
            lock(&card.heaps)[place.kind][place.heap].as_mut().expect("its heap").ready = *asked;
            Comes(card.resident.clone(), *asked)
        };
        let second = send(2);
        let mut filled = Vec::new();
        for _ in 0..20 {
            worker.turn(&card, &mut |d| filled.extend(if let Done::Filled(j) = d { Some(j.handle) } else { None }));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(second.there().expect("a place").place.heap, place.heap);
        assert!(filled.is_empty(), "it was written before its memory was there");
        // Nor does it go back, though it says that nobody has anything of it.
        let goes = |empty| lock(&card.heaps)[place.kind][place.heap].as_mut().expect("its heap").empty = empty;
        goes(Instant::now().checked_sub(2 * KEPT));
        Worker::tidy(&card);
        assert!(lock(&card.heaps)[place.kind][place.heap].is_some(), "it went back too early");
        goes(None);
        drop(late);
        assert_eq!(settle(&card, &mut worker), [2]);
        for t in [&first, &second] {
            assert_eq!(card.read(t, &l, 0).expect("read"), painted[&(0, 0)]);
        }
        assert_eq!((gpu.complaints(), card.counts.failed.load(Relaxed)), (Vec::new(), 0), "{:?}", lock(&card.failures));
    }
}
