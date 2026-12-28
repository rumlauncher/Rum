//! Textures the game draws into that lie beside the card, in the PC's own memory, while nobody uses them (`docs/PC_RENDER.md`, "Textures").
//!
//! The way is Anachronic 1.0.2's (its `render/drawn_limit.rs`): what is in one is copied into another of the same kind over there, the views show that
//! one, and only then the old one goes. So a program that reads one without anybody's seeing it finds it, over the bus. Whoever is to write one has it
//! back on the card first.
use std::collections::VecDeque;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use crate::d3d::err;

/// What stays free of the PC's memory for everybody else.
const OTHERS: u64 = 4 << 30;

/// Memory of the PC's own that only the card uses.
pub(super) fn heap() -> D3D12_HEAP_PROPERTIES {
    D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_CUSTOM,
        CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE,
        MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
        ..Default::default()
    }
}

/// Whether the PC has so many bytes to spare.
pub(super) fn has(bytes: u64) -> bool {
    // SAFETY: a plain question with a structure that says how large it is.
    unsafe {
        let mut all: MEMORYSTATUSEX = std::mem::zeroed();
        all.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut all) != 0 && all.ullAvailPhys.min(all.ullAvailPageFile) >= bytes + OTHERS
    }
}

type Recorded = (ID3D12CommandAllocator, ID3D12GraphicsCommandList);

/// A queue of its own for the copies. (Not one that only copies: depth goes over a queue that computes.)
pub(super) struct Mover {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    /// Lists the card has, each with the fence's value when it is through, and all they name.
    sent: VecDeque<(u64, Recorded, Copies)>,
    free: Vec<Recorded>,
    value: u64,
}

/// Whole textures: from, to.
pub(super) type Copies = Vec<(ID3D12Resource, ID3D12Resource)>;

const KIND: D3D12_COMMAND_LIST_TYPE = D3D12_COMMAND_LIST_TYPE_COMPUTE;

impl Mover {
    pub(super) fn new(device: &ID3D12Device) -> Result<Mover, String> {
        // SAFETY: plain creations.
        unsafe {
            Ok(Mover {
                device: device.clone(),
                queue: device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: KIND, ..Default::default() }).map_err(err("a queue for moves"))?,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("a fence for moves"))?,
                sent: VecDeque::new(),
                free: Vec::new(),
                value: 0,
            })
        }
    }

    /// Has the card copy whole textures, all of them at home in the layout COMMON. They are held until it is through. What [`Self::reached`] is asked for.
    pub(super) fn copy(&mut self, these: Copies) -> Result<u64, String> {
        const WHAT: &str = "the moves' list";
        self.tidy();
        // SAFETY: a list of ours the card is through with, and live textures of the same kind.
        unsafe {
            let (allocator, list) = match self.free.pop() {
                Some((allocator, list)) => {
                    allocator.Reset().map_err(err(WHAT))?;
                    list.Reset(&allocator, None).map_err(err(WHAT))?;
                    (allocator, list)
                }
                None => {
                    let allocator: ID3D12CommandAllocator = self.device.CreateCommandAllocator(KIND).map_err(err("an allocator for moves"))?;
                    let list = self.device.CreateCommandList(0, KIND, &allocator, None).map_err(err("a list for moves"))?;
                    (allocator, list)
                }
            };
            these.iter().for_each(|(from, to)| list.CopyResource(to, from));
            list.Close().map_err(err(WHAT))?;
            self.queue.ExecuteCommandLists(&[Some(list.cast().map_err(err(WHAT))?)]);
            self.value += 1;
            self.sent.push_back((self.value, (allocator, list), these));
            self.queue.Signal(&self.fence, self.value).map_err(err("the end of a move"))?;
        }
        Ok(self.value)
    }

    /// Lets go of what the card is through with.
    pub(super) fn tidy(&mut self) {
        while self.sent.front().is_some_and(|s| self.reached(s.0)) {
            self.free.extend(self.sent.pop_front().map(|s| s.1));
        }
    }

    pub(super) fn reached(&self, value: u64) -> bool {
        // SAFETY: a plain query.
        unsafe { self.fence.GetCompletedValue() >= value }
    }

    /// Nothing that goes to one of these queues from now on begins before the card has come so far.
    pub(super) fn before(&self, queues: &[ID3D12CommandQueue], value: u64) -> Result<(), String> {
        // SAFETY: live queues and our fence.
        queues.iter().try_for_each(|queue| unsafe { queue.Wait(&self.fence, value) }).map_err(err("the queues' wait for a move"))
    }

    pub(super) fn wait(&self, value: u64) -> Result<(), String> {
        if !self.reached(value) {
            // SAFETY: our fence; without an event the call returns when it has come so far.
            unsafe { self.fence.SetEventOnCompletion(value, HANDLE::default()) }.map_err(err("the wait for a move"))?;
        }
        Ok(())
    }
}

impl Drop for Mover {
    fn drop(&mut self) {
        let _ = self.wait(self.value);
    }
}
