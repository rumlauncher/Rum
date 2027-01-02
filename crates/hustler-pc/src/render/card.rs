//! The card this renderer draws with (`docs/PC_RENDER.md`, "The card"): which one, what it has to be able to do, its device.
//!
//! A console has one chip, and the game was built for it. A PC has any card or several, so what the game takes for granted is asked here, once and
//! before anything is made: a card that is not enough is named together with all it lacks.
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, PCSTR};

use super::{crash, driver_profile, sampler_places, tdr};
use crate::d3d::err;

/// What this renderer cannot do without, as far as a device says it can.
#[derive(Clone, Copy, Debug, Default)]
struct Can {
    /// Shader models, 0x66 and so on; the tiers of the rest.
    model: i32,
    binding: i32,
    tiles: i32,
    mesh: i32,
    rays: i32,
    barriers: bool,
    in_place: bool,
}

/// What the device says about one group of what it can; noughts if it does not know the group.
///
/// # Safety
/// `T` is the structure for `group`.
unsafe fn asked<T: Default>(device: &ID3D12Device, group: D3D12_FEATURE) -> T {
    let mut said = T::default();
    // SAFETY: the caller's: a structure of the size the query writes.
    let known = unsafe { device.CheckFeatureSupport(group, (&raw mut said).cast(), size_of::<T>() as u32) }.is_ok();
    if known { said } else { T::default() }
}

impl Can {
    fn of(device: &ID3D12Device) -> Can {
        // (This one says how much of what it is asked for there is.)
        let mut model = D3D12_FEATURE_DATA_SHADER_MODEL { HighestShaderModel: D3D_SHADER_MODEL_6_6 };
        // SAFETY: plain queries, each with the structure it is for.
        unsafe {
            let known = device.CheckFeatureSupport(D3D12_FEATURE_SHADER_MODEL, (&raw mut model).cast(), size_of_val(&model) as u32).is_ok();
            let plain: D3D12_FEATURE_DATA_D3D12_OPTIONS = asked(device, D3D12_FEATURE_D3D12_OPTIONS);
            Can {
                model: if known { model.HighestShaderModel.0 } else { 0 },
                binding: plain.ResourceBindingTier.0,
                tiles: plain.TiledResourcesTier.0,
                mesh: asked::<D3D12_FEATURE_DATA_D3D12_OPTIONS7>(device, D3D12_FEATURE_D3D12_OPTIONS7).MeshShaderTier.0,
                rays: asked::<D3D12_FEATURE_DATA_D3D12_OPTIONS5>(device, D3D12_FEATURE_D3D12_OPTIONS5).RaytracingTier.0,
                barriers: asked::<D3D12_FEATURE_DATA_D3D12_OPTIONS12>(device, D3D12_FEATURE_D3D12_OPTIONS12).EnhancedBarriersSupported.as_bool(),
                in_place: asked::<D3D12_FEATURE_DATA_D3D12_OPTIONS16>(device, D3D12_FEATURE_D3D12_OPTIONS16).GPUUploadHeapSupported.as_bool(),
            }
        }
    }

    fn lacks(&self) -> Vec<&'static str> {
        [
            (self.model >= D3D_SHADER_MODEL_6_6.0, "programs of shader model 6.6"),
            (self.binding >= D3D12_RESOURCE_BINDING_TIER_3.0, "room for a million views at once (resource binding tier 3)"),
            (self.tiles >= D3D12_TILED_RESOURCES_TIER_2.0, "memory filled in piece by piece (tiled resources tier 2)"),
            (self.mesh >= D3D12_MESH_SHADER_TIER_1.0, "mesh shaders"),
            (self.rays >= D3D12_RAYTRACING_TIER_1_1.0, "ray tracing out of ordinary programs (DXR 1.1)"),
            (self.barriers, "enhanced barriers"),
            (self.in_place, "Resizable BAR switched on (this is not about how much memory the card has: switch on Above 4G Decoding and Resizable BAR in the PC's BIOS; an early RTX 30 card may need its maker's BIOS update for it first; Windows has to be 11 24H2 or newer)"),
        ]
        .into_iter()
        .filter(|(can, _)| !can)
        .map(|(_, what)| what)
        .collect()
    }
}

/// The card's device and the queue for graphics, once [`make`] has made them, and the bytes of memory it has.
pub(super) struct Card {
    pub(super) device: ID3D12Device,
    pub(super) graphics: ID3D12CommandQueue,
    pub(super) memory: u64,
    pub(super) name: String,
    /// (Kept, so that the samplers keep their places.)
    _samplers: Vec<ID3D12RootSignature>,
}

static CARD: OnceLock<Card> = OnceLock::new();

pub(super) fn get() -> Option<&'static Card> {
    CARD.get()
}

/// What this process has of the card's own memory, and how much of it Windows gives it (beyond that, some of it is put away elsewhere).
pub(super) fn memory_used() -> Option<[u64; 2]> {
    memory_of(DXGI_MEMORY_SEGMENT_GROUP_LOCAL).map(|[used, given]| [used, room(given)])
}

/// The same of ordinary memory that the card reads.
pub(super) fn memory_beside() -> Option<[u64; 2]> {
    memory_of(DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL)
}

/// Of what Windows gives us, what textures nobody shows leave free (`LARP_CARD_LEAVES_MB`): 1 GiB. (512 MiB on a card of 8 GB
/// reads a fifth less from the disk, but beside OBS it left 480 MiB free instead of 725, and Windows put memory of ours away: for who does not stream.)
pub(super) fn leaves() -> u64 {
    static LEAVES: OnceLock<u64> = OnceLock::new();
    *LEAVES.get_or_init(|| leaves_of(std::env::var("LARP_CARD_LEAVES_MB").ok().as_deref()))
}

fn leaves_of(asked: Option<&str>) -> u64 {
    match asked.and_then(|text| text.trim().parse::<u64>().ok()) {
        Some(mib) => mib.clamp(256, 4096) << 20,
        None => 1 << 30,
    }
}

/// The card's memory is short with less than this free. (Always less than [`leaves`], or what is kept would make it short by itself.)
pub(super) fn short_below() -> u64 {
    leaves() / 4 * 3
}

/// Tests: as if Windows gave no more than so much of the card's memory (`LARP_CARD_ROOM_MB`). `room`: what it says.
pub(super) fn room(room: u64) -> u64 {
    static MOST: OnceLock<u64> = OnceLock::new();
    room.min(*MOST.get_or_init(|| std::env::var("LARP_CARD_ROOM_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).map_or(u64::MAX, |mib| mib.saturating_mul(1 << 20))))
}

#[test]
fn a_gib_is_left_free_unless_told_otherwise() {
    let mib = |asked| leaves_of(asked) >> 20;
    assert_eq!((mib(None), mib(Some("x")), mib(Some(" 512 ")), mib(Some("0"))), (1024, 1024, 512, 256));
    assert!(short_below() < leaves());
}

static IS_SHORT: AtomicBool = AtomicBool::new(false);

/// A frame ended: whether the card's memory is short is looked at anew.
pub(super) fn look() {
    let memory = memory_used();
    IS_SHORT.store(memory.is_some_and(|[used, room]| used + short_below() > room), Relaxed);
    memory.into_iter().for_each(crate::engine::pressure::frame);
}

/// Whether the card's memory is short: what is only kept for the next one who might want it goes back at once then.
pub(super) fn short() -> bool {
    IS_SHORT.load(Relaxed)
}

/// What is kept for so long with nothing in it is not wanted any more.
const KEPT: Duration = Duration::from_secs(5);

/// Whether memory nothing has been in since then goes back to the card. (By the clock and not by frames alone: those are longest when there is not
/// enough memory.)
pub(super) fn is_done_with(since: Instant) -> bool {
    short() || since.elapsed() >= KEPT
}

/// This memory of the card's is to stay there when there is not enough for everybody. Windows puts away what counts least, and what it put away lies
/// in ordinary memory then, which the card reads fifty times slower, long after there is room again. What a frame cannot do without comes to the textures
/// that are drawn to or above them (`above`), and the textures of the files are the first to go.
pub(super) fn stays(device: &ID3D12Device, heap: &ID3D12Heap, above: bool) {
    // SAFETY: a plain question.
    let bytes = unsafe { heap.GetDesc() }.SizeInBytes;
    // (The highest is not promised everywhere.)
    let _ = above && counts(device, heap, D3D12_RESIDENCY_PRIORITY_MAXIMUM) || counts(device, heap, high(bytes));
}

/// The same of a texture or a buffer that has memory of its own, by what is done with it ([`D3D12_RESOURCE_FLAGS`]): what is drawn to or written by
/// programs is not made again in the frame that finds it away. The rest counts as the textures of the files do.
pub(crate) fn stays_by(device: &ID3D12Device, resource: &ID3D12Resource, flags: D3D12_RESOURCE_FLAGS) {
    if written(flags) {
        counts(device, resource, high(size(device, resource)));
    }
}

/// A buffer that programs read in every frame counts as what is drawn to. (Whether Windows took it.)
pub(super) fn read_always(device: &ID3D12Device, buffer: &ID3D12Resource) -> bool {
    counts(device, buffer, high(size(device, buffer)))
}

/// One that nothing was done with for long counts no more than the textures of the files, until it is used again (`rests` is false). Otherwise Windows
/// puts away those first, which are on the screen, and keeps what nobody uses. (No less than they: that one is read is not always seen.)
pub(super) fn rests(device: &ID3D12Device, resource: &ID3D12Resource, flags: D3D12_RESOURCE_FLAGS, rests: bool) {
    if written(flags) {
        counts(device, resource, if rests { D3D12_RESIDENCY_PRIORITY_NORMAL } else { high(size(device, resource)) });
    }
}

/// Drawn to or written by programs. (Direct3D begins at `HIGH` with all three by itself. Between that and the rest is no place for any of them: it would
/// go before the engine's buffers.)
fn written(flags: D3D12_RESOURCE_FLAGS) -> bool {
    let written = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
    flags.0 & written.0 != 0
}

/// `HIGH`, and one more for each 10 MB, as Windows itself ranks what is written: of two that count the same, the large one stays. (Darner's pull request
/// 1180, by way of larp-more-better-6gb.)
fn high(bytes: u64) -> D3D12_RESIDENCY_PRIORITY {
    let more = if by_size() { (bytes / 10_000_000).min(0xFFFF) as i32 } else { 0 };
    D3D12_RESIDENCY_PRIORITY(D3D12_RESIDENCY_PRIORITY_HIGH.0 | more)
}

/// `LARP_PC_RENDER_RANK_BY_SIZE=0`: all that is written counts the same, whatever its size.
fn by_size() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_RANK_BY_SIZE").map_or(true, |v| v.trim() != "0"))
}

fn size(device: &ID3D12Device, resource: &ID3D12Resource) -> u64 {
    // SAFETY: plain questions about a live resource.
    unsafe { device.GetResourceAllocationInfo(0, &[resource.GetDesc()]) }.SizeInBytes
}

/// Whether Windows took it. (If not, it counts as others do.)
fn counts(device: &ID3D12Device, what: &impl Interface, how: D3D12_RESIDENCY_PRIORITY) -> bool {
    let Ok(what) = what.cast::<ID3D12Pageable>() else { return false };
    // SAFETY: a live thing of the device's; both lists live for the call.
    unsafe { device.cast::<ID3D12Device1>().and_then(|d| d.SetResidencyPriority(1, &Some(what), &how)) }.is_ok()
}

/// The bytes in the card's memory, how many there is room for, and how many lie beside it: ordinary memory the card reads, slowly. Some are there on
/// purpose, and what was put away for want of room comes on top.
pub(super) fn memory() -> Option<[u64; 3]> {
    let ([used, room], [beside, _]) = (memory_used()?, memory_of(DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL)?);
    Some([used, room, beside])
}

/// The same in a few words, for the log.
pub(super) fn memory_line([used, room, beside]: [u64; 3]) -> String {
    format!("{} of {} MiB on the card, {} beside it", used >> 20, room >> 20, beside >> 20)
}

/// What this process has of one kind of memory, and what Windows gives it.
fn memory_of(kind: DXGI_MEMORY_SEGMENT_GROUP) -> Option<[u64; 2]> {
    static ADAPTER: OnceLock<Option<IDXGIAdapter3>> = OnceLock::new();
    let device = &get()?.device;
    // SAFETY: plain creations and questions.
    let adapter = ADAPTER.get_or_init(|| unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).ok()?;
        factory.EnumAdapterByLuid(device.GetAdapterLuid()).ok()
    });
    let mut said = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    // SAFETY: as above.
    unsafe { adapter.as_ref()?.QueryVideoMemoryInfo(0, kind, &mut said) }.ok()?;
    Some([said.CurrentUsage, said.Budget])
}

/// The cards of this PC, the one Windows (or the player, in its settings) wants for a game first.
fn cards() -> Result<Vec<(IDXGIAdapter1, DXGI_ADAPTER_DESC1)>, String> {
    // SAFETY: plain creations and queries.
    unsafe {
        let factory: IDXGIFactory6 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).map_err(err("the list of graphics cards"))?;
        let all = (0..).map_while(|i| factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(i, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok());
        Ok(all
            .filter_map(|card| card.GetDesc1().ok().map(|said| (card, said)))
            // (Windows lists a program that draws on the processor among them.)
            .filter(|(_, said)| said.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
            .collect())
    }
}

/// The name of the card the game will draw with, before there is a device.
pub(crate) fn first_name() -> Option<String> {
    let (_, said) = cards().ok()?.into_iter().next()?;
    Some(String::from_utf16_lossy(&said.Description).trim_end_matches('\0').trim().to_owned())
}

/// Whether Direct3D's debug layer is asked (`LARP_D3D12_DEBUG=1`).
fn debugged() -> bool {
    std::env::var("LARP_D3D12_DEBUG").is_ok_and(|text| !["", "0", "off"].contains(&text.trim()))
}

/// What is to watch over the device has to be there before it: the debug layer (`LARP_D3D12_DEBUG`) and the record of what the card was at when
/// it stopped (`LARP_D3D12_DRED`, [`crash`]). Both cost speed.
fn watched() {
    // SAFETY: plain calls, before there is a device.
    unsafe {
        if debugged() {
            let mut layer: Option<ID3D12Debug> = None;
            match D3D12GetDebugInterface(&mut layer) {
                Ok(()) => layer.iter().for_each(|l| l.EnableDebugLayer()),
                Err(e) => tracing::warn!(error = %e, "PC renderer: there is no debug layer of Direct3D on this PC (LARP_D3D12_DEBUG)"),
            }
        }
        if crash::on() || crash::watched() {
            let mut record: Option<ID3D12DeviceRemovedExtendedDataSettings> = None;
            match D3D12GetDebugInterface(&mut record) {
                Ok(()) => record.iter().for_each(|r| {
                    // (A runtime that cannot keep the markers alone keeps nothing then: everything would cost too much.)
                    let light = crash::light().then(|| r.cast::<ID3D12DeviceRemovedExtendedDataSettings2>());
                    if let Some(Ok(r)) = &light {
                        r.UseMarkersOnlyAutoBreadcrumbs(true);
                    }
                    if crash::on() && !matches!(light, Some(Err(_))) {
                        r.SetAutoBreadcrumbsEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
                    }
                    if crash::watched() {
                        r.SetPageFaultEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
                    }
                }),
                Err(e) => tracing::warn!(error = %e, "PC renderer: there is no record of what the card does (LARP_D3D12_DRED)"),
            }
        }
    }
}

/// A message of the debug layer's without its numbers: one says the same of many objects.
fn kind(text: &str) -> String {
    let number = |word: &str| word.starts_with("0x") || word.bytes().all(|c| c.is_ascii_digit());
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !number(word)).collect::<Vec<_>>().join(" ")
}

/// What the debug layer says goes into the log: what it says of many objects for the first two of them, and so many different things at the most.
fn hear(device: &ID3D12Device) {
    const TIMES: usize = 2;
    const KINDS: usize = 500;
    unsafe extern "system" fn said(_: D3D12_MESSAGE_CATEGORY, severity: D3D12_MESSAGE_SEVERITY, id: D3D12_MESSAGE_ID, text: PCSTR, _: *mut c_void) {
        static HEARD: Mutex<BTreeMap<(i32, String), usize>> = Mutex::new(BTreeMap::new());
        if severity.0 > D3D12_MESSAGE_SEVERITY_WARNING.0 {
            return;
        }
        // SAFETY: the layer's text, there until this returns.
        let text = unsafe { text.to_string() }.unwrap_or_default();
        let mut heard = HEARD.lock().unwrap_or_else(PoisonError::into_inner);
        let kinds = heard.len();
        let times = heard.entry((id.0, kind(&text))).or_default();
        *times += 1;
        if *times <= TIMES && kinds < KINDS {
            drop(heard);
            // (It also has something to say while a thread goes, which can write no log any more.)
            let _ = std::panic::catch_unwind(|| tracing::warn!("PC renderer: Direct3D's debug layer ({}): {text}", id.0));
        }
    }
    if debugged()
        && let Ok(messages) = device.cast::<ID3D12InfoQueue1>()
    {
        let mut kept = 0;
        // SAFETY: a function that is always there.
        let heard = unsafe { messages.RegisterMessageCallback(Some(said), D3D12_MESSAGE_CALLBACK_FLAG_NONE, std::ptr::null_mut(), &mut kept) };
        tracing::info!("PC renderer: Direct3D's debug layer watches{}", if heard.is_ok() { "; what it says stands here" } else { "" });
    }
}

/// `D3D12_ERROR_INVALID_REDIST`: the runtime that the program names is not where it says.
const NO_RUNTIME: i32 = 0x887E_0003_u32 as i32;

fn device_of(card: &IDXGIAdapter1) -> Result<ID3D12Device, String> {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: a plain creation.
    unsafe { D3D12CreateDevice(card, D3D_FEATURE_LEVEL_12_0, &mut device) }.map_err(|e| {
        let why = err("no Direct3D 12 device")(e.clone());
        // (The program names the runtime it wants: `system::program`.)
        if e.code().0 == NO_RUNTIME { format!("{why} (the folder D3D12 with Microsoft's D3D12Core.dll belongs beside the program)") } else { why }
    })?;
    device.ok_or_else(|| "no Direct3D 12 device".into())
}

/// Makes the device of the first card that can do all it takes. An error says what each card lacks. Call once.
pub(super) fn make() -> Result<(), String> {
    watched();
    tdr::say();
    let mut refused = Vec::new();
    for (card, said) in cards()? {
        let name = String::from_utf16_lossy(&said.Description).trim_end_matches('\0').to_owned();
        if said.VendorId == driver_profile::NVIDIA {
            driver_profile::ask_for_room(said.DedicatedVideoMemory as u64);
        }
        let device = match device_of(&card) {
            Ok(device) => device,
            Err(why) => {
                refused.push(format!("{name}: {why}"));
                continue;
            }
        };
        let can = Can::of(&device);
        let lacks = can.lacks();
        if !lacks.is_empty() {
            refused.push(format!("{name} does not have {}", lacks.join(", ")));
            continue;
        }
        hear(&device);
        // (What the game's heaps are made of is opened from here on, before the game has it.)
        crate::system::pieces::open_with(&device)?;
        // (Before anything else is made with the device.)
        let samplers = sampler_places::take(&device)?;
        // SAFETY: plain creations and queries.
        let (graphics, driver) = unsafe {
            let graphics: ID3D12CommandQueue = match crate::streamline::device_made(&device) {
                Some(queue) => queue,
                None => device
                    .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                    .map_err(err("the queue for graphics"))?,
            };
            (graphics, card.CheckInterfaceSupport(&IDXGIDevice::IID).unwrap_or(0) as u64)
        };
        let version: Vec<_> = (0..4).rev().map(|i| (driver >> (16 * i) & 0xffff).to_string()).collect();
        tracing::info!("PC renderer: the card: {name}, {} MiB, driver {}; {can:x?}", said.DedicatedVideoMemory >> 20, version.join("."));
        let _ = CARD.set(Card { device, graphics, memory: said.DedicatedVideoMemory as u64, name, _samplers: samplers });
        return Ok(());
    }
    Err(if refused.is_empty() { "this PC has no graphics card".into() } else { refused.join("; ") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_that_is_not_enough_is_told_all_it_lacks() {
        assert_eq!(Can::default().lacks().len(), 7);
        let enough = Can { model: 0x66, binding: 3, tiles: 2, mesh: 10, rays: 11, barriers: true, in_place: true };
        assert_eq!(enough.lacks(), Vec::<&str>::new());
        assert_eq!(Can { rays: 10, in_place: false, ..enough }.lacks().iter().map(|l| &l[..6]).collect::<Vec<_>>(), ["ray tr", "Resiza"]);
    }

    /// What Windows does with memory that counts little once the card was full: how fast 1 GiB in heaps like the files' textures is read before, while
    /// it is full, after there is room again, and from new heaps.
    #[test]
    #[ignore = "fills the card's memory (LARP_ALONE=1)"]
    fn what_was_put_away_stays_slow_until_it_lies_in_a_new_heap() {
        use super::super::testgpu::{Gpu, committed};
        const HEAPS: usize = 32;
        const BYTES: u64 = 32 << 20;
        let gpu = Gpu::get().expect("a card");
        // SAFETY: plain creations and questions.
        let adapter: IDXGIAdapter3 = unsafe {
            CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)).and_then(|f| f.EnumAdapterByLuid(gpu.device.GetAdapterLuid())).expect("the adapter")
        };
        let used = || {
            let mut said = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            // SAFETY: as above.
            unsafe { adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut said) }.expect("the card's memory");
            (said.CurrentUsage >> 20, said.Budget >> 20)
        };
        let made = || committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, BYTES, D3D12_RESOURCE_FLAG_NONE);
        let all = || (0..HEAPS).map(|_| made()).collect::<Vec<_>>();
        let to = made();
        assert!(counts(&gpu.device, &to, D3D12_RESIDENCY_PRIORITY_HIGH));
        let copy = |from: &[ID3D12Resource], to: &dyn Fn(usize) -> ID3D12Resource| {
            let began = Instant::now();
            // SAFETY: buffers of one size, which live until the list has run.
            gpu.run(|l| from.iter().enumerate().for_each(|(i, f)| unsafe { l.CopyBufferRegion(&to(i), 0, f, 0, BYTES) }));
            began.elapsed().as_secs_f64() * 1000.0
        };
        let speed = |what: &str, from: &[ID3D12Resource]| {
            let mut each: Vec<f64> = (0..15).map(|_| copy(from, &|_| to.clone())).collect();
            each.sort_by(f64::total_cmp);
            println!("{what}: 1 GiB in {:.1} ms; {:?} MiB of the card's", each[7], used());
            each[7]
        };
        let old = all();
        let before = speed("before", &old);
        // (MiB more than Windows gives: `LARP_TEST_OVER`.)
        let over = std::env::var("LARP_TEST_OVER").ok().and_then(|v| v.parse().ok()).unwrap_or(2048);
        let mut crowd = Vec::new();
        while used().0 < used().1 + over && crowd.len() < 400 {
            let more = made();
            counts(&gpu.device, &more, D3D12_RESIDENCY_PRIORITY_HIGH);
            crowd.push(more);
            if crowd.len() % 16 == 0 {
                copy(&crowd, &|_| to.clone());
            }
        }
        for _ in 0..20 {
            copy(&crowd, &|_| to.clone());
        }
        let full = speed("while it is full", &old);
        drop(crowd);
        let mut after = 0.0;
        for wait in [1, 9, 20] {
            std::thread::sleep(Duration::from_secs(wait));
            after = speed(&format!("room again, {wait} s more"), &old);
        }
        let new = all();
        copy(&old, &|i| new[i].clone());
        let anew = speed("in new heaps", &new);
        println!("before {before:.1}, full {full:.1}, after {after:.1}, new {anew:.1}");
    }

    /// How fast eight large targets are read each round while the card is over-full with small heaps that count as high, and how often it was slow.
    /// (Run with `LARP_PC_RENDER_RANK_BY_SIZE=0` too, to compare.)
    #[test]
    #[ignore = "fills the card's memory (LARP_ALONE=1)"]
    fn large_targets_on_a_full_card() {
        use super::super::testgpu::{Gpu, committed};
        const LARGE: u64 = 64 << 20;
        const SMALL: u64 = 4 << 20;
        let gpu = Gpu::get().expect("a card");
        let make = |bytes| {
            let made = committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            stays_by(&gpu.device, &made, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            made
        };
        // SAFETY: plain creations and questions.
        let adapter: IDXGIAdapter3 = unsafe {
            CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)).and_then(|f| f.EnumAdapterByLuid(gpu.device.GetAdapterLuid())).expect("the adapter")
        };
        let mut said = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        // SAFETY: as above.
        unsafe { adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut said) }.expect("the card's memory");
        let copy = |from: &[ID3D12Resource], to: &ID3D12Resource, bytes| {
            let began = Instant::now();
            // SAFETY: buffers of that size at least, which live until the list has run.
            gpu.run(|l| from.iter().for_each(|f| unsafe { l.CopyBufferRegion(to, 0, f, 0, bytes) }));
            began.elapsed().as_secs_f64() * 1000.0
        };
        let to = make(LARGE);
        let targets: Vec<_> = (0..8).map(|_| make(LARGE)).collect();
        let before = (0..5).map(|_| copy(&targets, &to, LARGE)).fold(f64::MAX, f64::min);
        // (MiB more than Windows gives: `LARP_TEST_OVER`.)
        let over: u64 = std::env::var("LARP_TEST_OVER").ok().and_then(|v| v.parse().ok()).unwrap_or(1024);
        let crowd: Vec<_> = (0..(said.Budget - said.CurrentUsage + (over << 20)) / SMALL).map(|_| make(SMALL)).collect();
        let mut each = Vec::new();
        for _ in 0..60 {
            copy(&crowd, &to, SMALL);
            each.push(copy(&targets, &to, LARGE));
        }
        each.sort_by(f64::total_cmp);
        let slow = each.iter().filter(|&&ms| ms > 2.0 * before).count();
        println!("by size: {}; 512 MiB of targets in {before:.1} ms alone; full: median {:.1}, worst {:.1}, slow in {slow} of 60", by_size(), each[30], each[59]);
    }

    #[test]
    fn what_a_frame_writes_counts_more_than_what_it_reads() {
        use D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL as DEPTH;
        use D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET as TARGET;
        use D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS as WRITTEN;
        use D3D12_RESOURCE_FLAG_NONE as NONE;
        assert_eq!([NONE, D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE].map(written), [false; 2]);
        assert_eq!([TARGET, DEPTH, WRITTEN, TARGET | WRITTEN, DEPTH | WRITTEN].map(written), [true; 5]);
        // One more for each 10 MB, where Direct3D begins with them, and never as high as what may not go at all.
        let more = |bytes| high(bytes).0 - D3D12_RESIDENCY_PRIORITY_HIGH.0;
        assert_eq!([0, 9_999_999, 10_000_000, 64 << 20, u64::MAX].map(more), [0, 0, 1, 6, 0xFFFF]);
        assert!((high(u64::MAX).0 as u32) < D3D12_RESIDENCY_PRIORITY_MAXIMUM.0 as u32);
    }

    #[test]
    fn windows_takes_the_rank_of_what_every_frame_reads() {
        let Some(gpu) = crate::render::testgpu::Gpu::get() else { return };
        let buffer = crate::render::views::Mapped::new(&gpu.device, 65536).expect("a buffer");
        assert!(read_always(&gpu.device, &buffer.resource));
        assert!(crate::d3d::tests::complaints(&gpu.device).is_empty());
    }

    #[test]
    fn what_is_said_of_many_objects_is_one_kind() {
        let said = |object, slot| kind(&format!("ID3D12Device::CreateView: Resource (0x{object:016X}:'window {object:#x}') in slot {slot} is no 2D texture"));
        assert_eq!(said(0x255_B8B8_5D10_u64, 7), said(0x9, 341_573));
        assert_ne!(said(9, 7), kind("ID3D12Device::CreateView: Resource (0x9:'window 0x9') in slot 7 is no 3D texture"));
    }

    #[test]
    fn the_card_the_tests_draw_with_is_enough() {
        if crate::render::testgpu::Gpu::get().is_none() {
            return;
        }
        let all = cards().unwrap();
        let enough = all.iter().any(|(card, _)| device_of(card).is_ok_and(|device| Can::of(&device).lacks().is_empty()));
        assert!(enough, "{:?}", all.iter().map(|(card, _)| device_of(card).map(|d| Can::of(&d))).collect::<Vec<_>>());
    }
}
