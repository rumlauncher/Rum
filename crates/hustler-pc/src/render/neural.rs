//! NVIDIA's neural rendering (DLSS 5) on the finished picture, before the interface and the panels come over it.
//!
//! The model wants the picture as it is shown, and the depth and movements of its frame, which are copied behind the upscaler
//! ([`crate::streamline::keeps`]) and found again by the frame's number. Its answer goes into a texture of ours, which is shown in the picture's place;
//! the engine's stays as it is. Where the model works at a part of the size, or the picture's texture has no format of its own, it sees one of ours, and
//! its change is laid on the picture (`shaders/neural.hlsl`).
//!
//! It gives its memory back while the card has too little for the game, and makes no frame the game cannot: whatever is wrong, the picture is shown as
//! it is, and the log says why.
//!
//! From Tequila's `render/neural.rs` (GPL-3.0-or-later), which is after Darner's; what it does when memory is short is from Tequila's `nr.rs`.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::card;
use super::rr::guides::{texture, turn};
use crate::d3d::err;
use crate::dlss::{Neural, Work};
use crate::streamline::Kept;

const SHADER: &[u8] = include_bytes!("../../shaders/neural.dxil");
/// What the model reads and writes when it does not get the picture itself.
const PROXY: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;
/// So long without a frame it can work on, and its memory on the card is let go.
const IDLE: Duration = Duration::from_secs(60);
/// After such a gap the model's own past is of no use.
const GAP: Duration = Duration::from_millis(250);

static ASKED: AtomicBool = AtomicBool::new(false);
/// How much of the picture's width and height the model works at (bits of a float).
static PART: AtomicU32 = AtomicU32::new(1f32.to_bits());
/// How strongly it works on skin, 0 to 1; below 0 as the model likes (bits of a float).
static SKIN: AtomicU32 = AtomicU32::new((-1f32).to_bits());
/// Counts how often it was switched: what was refused before is tried again.
static EPOCH: AtomicU64 = AtomicU64::new(0);

/// The player switches it on or off; it counts from the next frame on.
pub(crate) fn ask(on: bool) {
    if ASKED.swap(on, Relaxed) != on {
        EPOCH.fetch_add(1, Relaxed);
    }
}

pub(crate) fn ask_part(part: f64) {
    PART.store((part as f32).clamp(0.25, 1.0).to_bits(), Relaxed);
}

/// Counts from the next picture on.
pub(crate) fn ask_skin(part: Option<f64>) {
    SKIN.store(part.map_or(-1.0, |part| (part as f32).clamp(-1.0, 1.0)).to_bits(), Relaxed);
}

pub(crate) fn skin() -> f32 {
    f32::from_bits(SKIN.load(Relaxed))
}

/// Whether frames are to be kept for it.
pub(crate) fn asked() -> bool {
    ASKED.load(Relaxed)
}

/// What it is made for. Anything else, and it is made anew.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Key {
    epoch: u64,
    size: [u32; 2],
    work: [u32; 2],
    format: i32,
}

pub(super) struct Made {
    key: Key,
    feature: Neural,
    /// What the model is shown and what it gives, where that is not the picture itself.
    between: Option<[ID3D12Resource; 2]>,
    out: ID3D12Resource,
}

struct Session {
    made: Option<Arc<Made>>,
    refused: Option<Key>,
    /// When the model last worked.
    last: Option<Instant>,
    room: Room,
    said: &'static str,
}

static SESSION: Mutex<Session> = Mutex::new(Session { made: None, refused: None, last: None, room: Room::NEW, said: "" });

fn session() -> MutexGuard<'static, Session> {
    SESSION.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Session {
    /// The log hears of each state once, when it begins.
    fn say(&mut self, state: &'static str) {
        if self.said != state {
            self.said = state;
            tracing::info!("neural rendering: {state}");
        }
    }
}

/// The card's device is gone, or the list [`over`] recorded into does not go to the card: what was made in it never was. Whether it had worked.
pub(super) fn not_run() -> bool {
    let mut s = session();
    s.made = None;
    s.last.is_some()
}

/// A picture it can work on: the format it is seen in, and the answer's.
fn seen_as(format: DXGI_FORMAT) -> Option<DXGI_FORMAT> {
    Some(match format.0 {
        27..=29 => DXGI_FORMAT_R8G8B8A8_UNORM,
        87 | 90 | 91 => DXGI_FORMAT_B8G8R8A8_UNORM,
        23 | 24 => DXGI_FORMAT_R10G10B10A2_UNORM,
        _ => return None,
    })
}

/// The size the model works at: even numbers.
fn worked_at(size: [u32; 2], part: f32) -> [u32; 2] {
    if part >= 1.0 { size } else { size.map(|n| ((n as f32 * part / 2.0).round() as u32 * 2).clamp(64.min(n), n)) }
}

/// A frame is shown by `list`, which is open: the model works on `picture`, with what was kept of the frame. What to show in its place, and the format to
/// see it in, and what has to live until the list has run; none: the picture itself.
///
/// # Safety
/// `picture` is at home (the layout `COMMON`) and lives until the list has run, and so does what is given back.
pub(super) unsafe fn over(device: &ID3D12Device, list: &ID3D12GraphicsCommandList7, picture: &ID3D12Resource, bright: bool, kept: Option<Kept>) -> Option<(Arc<Made>, Kept, DXGI_FORMAT)> {
    let mut s = session();
    if !asked() {
        if s.made.take().is_some() || !s.said.is_empty() {
            (s.refused, s.last, s.room) = (None, None, Room::NEW);
            s.say("switched off");
            s.said = "";
        }
        return None;
    }
    if bright {
        (s.made, s.last) = (None, None);
        s.say("rests: it has nothing for a picture in HDR here");
        return None;
    }
    // SAFETY: a plain question about a live texture.
    let desc = unsafe { picture.GetDesc() };
    let size = [desc.Width as u32, desc.Height];
    let key = Key { epoch: EPOCH.load(Relaxed), size, work: worked_at(size, f32::from_bits(PART.load(Relaxed))), format: desc.Format.0 };
    if s.refused == Some(key) {
        return None;
    }
    let there = s.made.is_some();
    if s.room.lacks(there, card::memory_used(), !card::short()) {
        (s.made, s.last) = (None, None);
        s.say("paused: the card's memory is full; it goes on by itself when there is room");
        return None;
    }
    let Some(kept) = kept else {
        // (A menu, a film, a load; or the engine's own upscaler.)
        if s.last.is_some_and(|last| last.elapsed() > IDLE) {
            (s.made, s.last) = (None, None);
        }
        return None;
    };
    let done = (|| {
        let seen = seen_as(desc.Format).filter(|_| desc.SampleDesc.Count == 1).ok_or_else(|| format!("it does not take a picture of format {}", desc.Format.0))?;
        let made = match s.made.clone().filter(|made| made.key == key) {
            Some(made) => made,
            None => {
                // (Lists on their way keep the old one.)
                s.made = None;
                let made = Arc::new(make(device, list, key, seen)?);
                s.made = Some(made.clone());
                made
            }
        };
        let reset = kept.reset || s.last.is_none_or(|last| last.elapsed() > GAP);
        // SAFETY: the caller's; what is ours is given back to be kept with the list.
        unsafe { made.work(device, list, picture, seen, &kept, reset) }?;
        Ok::<_, String>((made, seen))
    })();
    match done {
        Ok((made, seen)) => {
            s.last = Some(Instant::now());
            s.say("it works on the picture as shown");
            Some((made, kept, seen))
        }
        Err(why) => {
            (s.made, s.refused, s.last) = (None, Some(key), None);
            s.said = "";
            tracing::warn!("neural rendering: not used until it is switched off and on, the picture stays as it is: {why}");
            None
        }
    }
}

/// All it takes for such a picture; `list` is open.
fn make(device: &ID3D12Device, list: &ID3D12GraphicsCommandList7, key: Key, seen: DXGI_FORMAT) -> Result<Made, String> {
    let began = Instant::now();
    let written = |size, format: DXGI_FORMAT| texture(device, size, format.0 as u32, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, "texture for neural rendering");
    // (NGX has no views in a texture without a format of its own.)
    let between = if key.work != key.size || key.format != seen.0 { Some([written(key.work, PROXY)?, written(key.work, PROXY)?]) } else { None };
    let out = written(key.size, seen)?;
    let feature = crate::dlss::neural(list, key.work)?;
    tracing::info!("neural rendering: made for a picture of {:?} (format {}), the model works at {:?}; that took {:?}", key.size, key.format, key.work, began.elapsed());
    Ok(Made { key, feature, between, out })
}

impl Made {
    /// What is shown.
    pub(super) fn out(&self) -> &ID3D12Resource {
        &self.out
    }

    /// # Safety
    /// As for [`over`].
    unsafe fn work(&self, device: &ID3D12Device, list: &ID3D12GraphicsCommandList7, picture: &ID3D12Resource, seen: DXGI_FORMAT, kept: &Kept, reset: bool) -> Result<(), String> {
        let Key { size, work, .. } = self.key;
        let (colour, answer) = self.between.as_ref().map_or((picture, &self.out), |[shown, given]| (shown, given));
        let of = Work { colour, answer, size: work, kept, reset };
        let Some([shown, given]) = &self.between else {
            turn(list, &[answer], true);
            let done = self.feature.evaluate(list, &of);
            turn(list, &[answer], false);
            return done;
        };
        let bridge = bridge(device)?;
        // SAFETY: the caller's; each is turned before it is written and back before it is read.
        unsafe {
            turn(list, &[shown], true);
            bridge.pass(list, &[(picture, seen)], (shown, PROXY), work, [0, 0, size[0], size[1], work[0], work[1]]);
            turn(list, &[shown], false);
            turn(list, &[given], true);
            let done = self.feature.evaluate(list, &of);
            turn(list, &[given], false);
            done?;
            turn(list, &[&self.out], true);
            bridge.pass(list, &[(picture, seen), (shown, PROXY), (given, PROXY)], (&self.out, seen), size, [1, 0, size[0], size[1], work[0], work[1]]);
            turn(list, &[&self.out], false);
        }
        Ok(())
    }
}

// ---- Our passes around the model -------------------------------------------------------------------------------------------------------------

/// Three views a pass reads through and one it writes through.
const VIEWS: u32 = 4;
/// Passes until a view is written again: two a present, and more presents than are ever on their way.
const PASSES: u32 = 64;
/// Words of `b0`; the second is where the views begin.
const WORDS: usize = 6;

struct Bridge {
    device: ID3D12Device,
    signature: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    next: AtomicU32,
}

fn bridge(device: &ID3D12Device) -> Result<&'static Bridge, String> {
    static BRIDGE: OnceLock<Result<Bridge, String>> = OnceLock::new();
    BRIDGE.get_or_init(|| Bridge::new(device)).as_ref().map_err(Clone::clone)
}

impl Bridge {
    fn new(device: &ID3D12Device) -> Result<Bridge, String> {
        const WHAT: &str = "neural rendering's program";
        let parameters = [D3D12_ROOT_PARAMETER1 {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            Anonymous: D3D12_ROOT_PARAMETER1_0 { Constants: D3D12_ROOT_CONSTANTS { Num32BitValues: WORDS as u32, ..Default::default() } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        }];
        let stretch = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: D3D12_FLOAT32_MAX,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_VERSIONED_ROOT_SIGNATURE_DESC {
            Version: D3D_ROOT_SIGNATURE_VERSION_1_1,
            Anonymous: D3D12_VERSIONED_ROOT_SIGNATURE_DESC_0 {
                Desc_1_1: D3D12_ROOT_SIGNATURE_DESC1 {
                    NumParameters: 1,
                    pParameters: parameters.as_ptr(),
                    NumStaticSamplers: 1,
                    pStaticSamplers: &stretch,
                    Flags: D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED,
                },
            },
        };
        // SAFETY: descriptions that live for the calls, with a program of ours.
        unsafe {
            let mut blob = None;
            D3D12SerializeVersionedRootSignature(&desc, &mut blob, None).map_err(err(WHAT))?;
            let blob: ID3DBlob = blob.ok_or("no root signature")?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let signature: ID3D12RootSignature = device.CreateRootSignature(0, bytes).map_err(err(WHAT))?;
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                // (Borrowed for the call.)
                pRootSignature: std::mem::transmute_copy(&signature),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: SHADER.as_ptr().cast(), BytecodeLength: SHADER.len() },
                ..Default::default()
            };
            let heap = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: VIEWS * PASSES,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                ..Default::default()
            };
            Ok(Bridge {
                device: device.clone(),
                pipeline: device.CreateComputePipelineState(&desc).map_err(err(WHAT))?,
                views: device.CreateDescriptorHeap(&heap).map_err(err(WHAT))?,
                signature,
                next: AtomicU32::new(0),
            })
        }
    }

    /// Records one pass over `over` texels of `into`.
    ///
    /// # Safety
    /// An open list; what is read is at home, `into` is where shaders write it, and all live until it has run.
    unsafe fn pass(&self, list: &ID3D12GraphicsCommandList7, read: &[(&ID3D12Resource, DXGI_FORMAT)], into: (&ID3D12Resource, DXGI_FORMAT), over: [u32; 2], mut words: [u32; WORDS]) {
        let first = self.next.fetch_add(1, Relaxed) % PASSES * VIEWS;
        words[1] = first;
        // SAFETY: the caller's; the views are this pass's alone until the ring comes round.
        unsafe {
            let start = self.views.GetCPUDescriptorHandleForHeapStart().ptr;
            let step = self.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            let place = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start + step * (first + i) as usize };
            for (i, &(texture, format)) in read.iter().enumerate() {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: format,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                };
                self.device.CreateShaderResourceView(texture, Some(&desc), place(i as u32));
            }
            let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC { Format: into.1, ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D, ..Default::default() };
            self.device.CreateUnorderedAccessView(into.0, None, Some(&desc), place(VIEWS - 1));
            list.SetDescriptorHeaps(&[Some(self.views.clone())]);
            list.SetComputeRootSignature(&self.signature);
            list.SetPipelineState(&self.pipeline);
            list.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
            list.Dispatch(over[0].div_ceil(8), over[1].div_ceil(8), 1);
        }
    }
}

// ---- Where the card's memory is short ----------------------------------------------------------------------------------------------------------

/// Over its room by so much for so many frames in a row, or by much more once, and the model goes. (To open the phone takes some for a moment.)
const SLACK: u64 = 64 << 20;
const STRAINED: u32 = 12;
const FAR_OVER: u64 = 256 << 20;
/// What the model takes, about. It comes back when that and so much more has been free for so many frames: fewer if the card is not short at all, more if it
/// was far over, or if the model had just come back.
const NEED: u64 = 300 << 20;
const SPARE: u64 = 256 << 20;
const ROOMY_FRAMES: u32 = 75;
const FRAMES: u32 = 120;
const SLOW_FRAMES: u32 = 300;
const JUST: u64 = 1800;

struct Pause {
    good: u32,
    roomy: u32,
    slow: bool,
}

struct Room {
    frame: u64,
    strained: u32,
    pause: Option<Pause>,
    back: Option<u64>,
}

impl Room {
    const NEW: Room = Room { frame: 0, strained: 0, pause: None, back: None };

    /// Whether the model has to do without this frame. `there`: it is made. `memory`: what is used, and how much may be.
    fn lacks(&mut self, there: bool, memory: Option<[u64; 2]>, roomy: bool) -> bool {
        self.frame += 1;
        let over = |by: u64| memory.is_some_and(|[used, room]| room != 0 && used > room + by);
        self.strained = if over(SLACK) { self.strained + 1 } else { 0 };
        let Some(pause) = &mut self.pause else {
            // (One that is not made yet begins only where there is room.)
            if !(if there { over(FAR_OVER) || self.strained >= STRAINED } else { over(0) }) {
                return false;
            }
            let again = self.back.is_some_and(|at| self.frame - at <= JUST);
            self.pause = Some(Pause { good: 0, roomy: 0, slow: over(FAR_OVER) || again });
            return true;
        };
        let good = !there && memory.is_some_and(|[used, room]| used + NEED + SPARE <= room);
        pause.good = if good { pause.good + 1 } else { 0 };
        pause.roomy = if good && roomy { pause.roomy + 1 } else { 0 };
        let enough = if pause.slow { pause.good >= SLOW_FRAMES } else { pause.roomy >= ROOMY_FRAMES || pause.good >= FRAMES };
        if enough {
            (self.pause, self.back) = (None, Some(self.frame));
        }
        !enough
    }
}

#[cfg(test)]
mod tests {
    use super::super::testgpu::Gpu;
    use super::*;

    #[test]
    fn it_works_at_even_sizes() {
        assert_eq!([1.0, 0.75, 0.5].map(|part| worked_at([1920, 1080], part)), [[1920, 1080], [1440, 810], [960, 540]]);
        assert_eq!(worked_at([1366, 768], 0.75), [1024, 576]);
        assert_eq!([28, 87, 24, 10].map(|f| seen_as(DXGI_FORMAT(f)).map(|f| f.0)), [Some(28), Some(87), Some(24), None]);
    }

    #[test]
    fn it_goes_when_the_card_is_full_and_comes_back() {
        const GB: u64 = 1 << 30;
        let mut room = Room::NEW;
        assert!(!room.lacks(false, Some([5 * GB, 7 * GB]), true));
        // A little over for a moment is nothing.
        let over = Some([7 * GB + SLACK + 1, 7 * GB]);
        assert!((1..STRAINED).all(|_| !room.lacks(true, over, false)));
        assert!(room.lacks(true, over, false));
        // It waits until there is room for it, and some frames more.
        assert!((0..500).all(|_| room.lacks(false, Some([7 * GB - NEED, 7 * GB]), false)));
        assert_eq!((0..).take_while(|_| room.lacks(false, Some([6 * GB, 7 * GB]), false)).count(), FRAMES as usize - 1);
        // Far over is enough at once, and it takes its time then.
        assert!(room.lacks(true, Some([8 * GB, 7 * GB]), false));
        assert_eq!((0..).take_while(|_| room.lacks(false, Some([5 * GB, 7 * GB]), true)).count(), SLOW_FRAMES as usize - 1);
        // One that is not there does not begin over the room.
        assert!(room.lacks(false, Some([7 * GB + 1, 7 * GB]), false));
        let mut room = Room::NEW;
        assert!(!room.lacks(true, None, false));
    }

    /// What the model leaves alone stays as it was, to the bit, and what it makes brighter gets brighter.
    #[test]
    fn its_change_is_laid_on_the_picture() {
        let Some(gpu) = Gpu::get() else { return };
        let (size, work) = ([64u32, 32u32], [32u32, 16u32]);
        let of = |size: [u32; 2]| texture(&gpu.device, size, PROXY.0 as u32, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, "texture").unwrap();
        let bytes: Vec<u8> = (0..size[0] * size[1]).flat_map(|i| [(i % 256) as u8, (i * 7 % 256) as u8, (i / 64 * 8) as u8, 255]).collect();
        for work in [size, work] {
            let (picture, shown, given, out) = (of(size), of(work), of(work), of(size));
            gpu.write_texture(&picture, PROXY.0 as u32, size, &bytes);
            let bridge = Bridge::new(&gpu.device).unwrap();
            let words = |mode| [mode, 0, size[0], size[1], work[0], work[1]];
            // SAFETY: textures that live until the list has run, turned as they are used.
            gpu.run(|list| unsafe {
                turn(list, &[&shown], true);
                bridge.pass(list, &[(&picture, PROXY)], (&shown, PROXY), work, words(0));
                turn(list, &[&shown], false);
            });
            let resolved = |given: &ID3D12Resource| {
                // SAFETY: as above.
                gpu.run(|list| unsafe {
                    turn(list, &[&out], true);
                    bridge.pass(list, &[(&picture, PROXY), (&shown, PROXY), (given, PROXY)], (&out, PROXY), size, words(1));
                    turn(list, &[&out], false);
                });
                gpu.read_texture(&out, PROXY.0 as u32, size, 4)
            };
            assert!(resolved(&shown) == bytes, "{work:?}: nothing changed");
            let brighter: Vec<u8> = gpu.read_texture(&shown, PROXY.0 as u32, work, 4).into_iter().map(|b| b.saturating_add(20)).collect();
            gpu.write_texture(&given, PROXY.0 as u32, work, &brighter);
            let sum = |of: &[u8]| of.iter().map(|&b| u64::from(b)).sum::<u64>();
            assert!(sum(&resolved(&given)) > sum(&bytes) + 5 * u64::from(size[0] * size[1]), "{work:?}");
        }
        assert_eq!(gpu.complaints(), Vec::<String>::new());
    }
}
