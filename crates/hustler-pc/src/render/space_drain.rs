//! What a heavy scene leaves behind goes back to the card (`docs/PC_RENDER.md`, "Memory").
//!
//! A heap goes back only when nothing is in it, and one granule in use keeps all of its megabyte. After a street full of things most heaps hold a few
//! granules each, for as long as the game runs. So when much of the heaps is free, the emptiest are closed: nobody is given anything in them, what is
//! left in them moves into the holes of fuller ones, and they go. (DXVK empties its chunks like this, D3D12 Memory Allocator its blocks, and PengVIn the
//! slabs of its pager.) Nothing is made coarser or left out: the same bytes lie at the same addresses, behind which is another tile.
//!
//! In steps, a few megabytes at a time, by the thread that makes and lets go of heaps ([`Space::work`]):
//! 1. The card copies the granules to their new tiles, on a queue of its own. Everything still reads the old ones.
//! 2. With all writers of the processor's held out for a moment ([`Space::gate`]), what was not written since gets its new place. Lists that still run
//!    read the old tile or the new one, with the same bytes in them. (What the engine writes from now on no list in flight reads.)
//! 3. When those lists are through, the old heap goes.
//!
//! What the card writes ([`Space::card_writes`]) stays where it is: it could write the old tile behind the copy. So that it does not keep a heap each,
//! granules it wrote once get their tiles from the other end ([`ONCE`]).
use std::sync::atomic::{Ordering::Acquire, Ordering::Relaxed};

use windows::core::Interface;

use super::*;

/// Tiles in a heap.
const TILES: usize = (HEAP / GRANULE) as usize;
/// Granules that move at a time, and heaps they come from.
const MOVES: usize = (8 << 20) / GRANULE as usize;
const FROM: usize = (64 << 20) / HEAP as usize;
/// Tiles that may be free in pieces beside an eighth of what is in use, and beside a 32nd while the card's memory is short: 32 and 16 MiB.
const LOOSE: usize = (32 << 20) / GRANULE as usize;
const LOOSE_SHORT: usize = LOOSE / 2;
/// Frames between two looks when there is nothing to do, between two rounds, and until a heap that did not run empty is tried again.
const LOOK: u64 = 60;
const PAUSE: u64 = 2;
const REST: u64 = 1800;

/// In [`Part::by_card`]: the card writes some of the granule; and it was named by its address alone, so all of the buffer was looked for.
const WRITTEN: u8 = 1;
const NAMED_ALONE: u8 = 2;
/// The card wrote there once. It stays when the granule goes: the engine has the same kind of thing at the same address again.
pub(super) const ONCE: u8 = 4;
/// The most granules that are taken for one buffer when only its address is known.
const ONE_BUFFER: u64 = 1024;

struct Move {
    g: u64,
    from: (u32, u32),
    to: (u32, u32),
    /// [`Part::written`] before the copy.
    written: u32,
}

/// A round that is under way.
pub(super) struct Round {
    heaps: Vec<u32>,
    moves: Vec<Move>,
    /// The copies are done when the fence says so.
    value: u64,
    /// The frame in which the granules got their new places.
    switched: Option<u64>,
}

/// Where the rounds are.
#[derive(Default)]
pub(super) struct Drain {
    round: Option<Round>,
    /// The frame of the next step. (Never: it did not work.)
    pub(super) next: u64,
    /// As if the card's memory were short.
    #[cfg(test)]
    pub(super) tight: bool,
}

/// The queue that copies.
pub(super) struct Copier {
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    value: u64,
}

// SAFETY: D3D12 objects, used under a mutex.
unsafe impl Send for Copier {}

impl Copier {
    fn new(device: &ID3D12Device) -> Result<Copier, String> {
        // SAFETY: plain creations.
        unsafe {
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_COPY, ..Default::default() };
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY).map_err(err("an allocator"))?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &allocator, None).map_err(err("a list"))?;
            list.Close().map_err(err("a list"))?;
            Ok(Copier {
                queue: device.CreateCommandQueue(&desc).map_err(err("a queue for copies"))?,
                allocator,
                list,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("a fence"))?,
                value: 0,
            })
        }
    }

    /// Copies tiles from heap to heap: when the fence has the value that is returned, they are there. (The last ones are through.)
    fn copy(&mut self, tiles: &[(ID3D12Resource, u32, ID3D12Resource, u32)]) -> Result<u64, String> {
        // SAFETY: a list of our own that the card is through with, and buffers over heaps that stay until the copies are done (a round closes them).
        unsafe {
            self.allocator.Reset().map_err(err("an allocator"))?;
            self.list.Reset(&self.allocator, None).map_err(err("a list"))?;
            for (from, a, to, b) in tiles {
                self.list.CopyBufferRegion(to, u64::from(*b) * GRANULE, from, u64::from(*a) * GRANULE, GRANULE);
            }
            self.list.Close().map_err(err("the copies' list"))?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().map_err(err("a list"))?)]);
            self.value += 1;
            self.queue.Signal(&self.fence, self.value).map_err(err("the copies' signal"))?;
        }
        Ok(self.value)
    }

    fn done(&self) -> u64 {
        // SAFETY: a plain query.
        unsafe { self.fence.GetCompletedValue() }
    }
}

impl Drop for Copier {
    fn drop(&mut self) {
        if self.done() < self.value {
            // SAFETY: our fence; without an event the call returns when it has come so far.
            let _ = unsafe { self.fence.SetEventOnCompletion(self.value, Default::default()) };
        }
    }
}

/// `LARP_PC_RENDER_DRAIN=0`: heaps go only when they run empty by themselves.
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_RENDER_DRAIN").map_or(true, |v| v.trim() != "0"))
}

/// The tiles that may be free in heaps with something in them.
fn loose(used: usize, short: bool) -> usize {
    if short { used / 32 + LOOSE_SHORT } else { used / 8 + LOOSE }
}

impl Space {
    /// The card writes these bytes from a list that is being recorded, or may through a view: what is there stays where it is.
    pub(crate) fn card_writes(&self, address: u64, len: u64) {
        if !Self::holds(address, len) || self.in_arena(address) {
            return;
        }
        let new = |(g, _): (u64, bool)| self.part_of(g / PER).by_card[(g % PER) as usize].load(Acquire) & WRITTEN == 0;
        if !Self::touched(address, len).any(new) {
            return;
        }
        // (No round gives anything another place meanwhile: it sees this, or the list finds what it did.)
        let _here = self.gate.read().unwrap_or_else(PoisonError::into_inner);
        self.mark(address, len, WRITTEN | ONCE);
    }

    /// Likewise, where nobody says how many bytes.
    pub(crate) fn card_writes_from(&self, address: u64) {
        let g = address / GRANULE;
        if !Self::holds(address, 4) || self.in_arena(address) || self.part_of(g / PER).by_card[(g % PER) as usize].load(Acquire) & NAMED_ALONE != 0 {
            return;
        }
        let _here = self.gate.read().unwrap_or_else(PoisonError::into_inner);
        let more = (g..g + ONE_BUFFER).take_while(|&g| self.granule(g) != 0).count().max(1) as u64;
        self.mark(address, (more * GRANULE) - address % GRANULE, WRITTEN | ONCE);
        self.mark(address, 4, WRITTEN | NAMED_ALONE);
    }

    pub(super) fn mark(&self, address: u64, len: u64, bits: u8) {
        for (g, _) in Self::touched(address, len) {
            if g < SPAN / GRANULE {
                self.part_of(g / PER).by_card[(g % PER) as usize].fetch_or(bits, Release);
            }
        }
    }

    fn written_by_card(&self, g: u64) -> bool {
        self.part(g / PER).is_none_or(|p| p.by_card[(g % PER) as usize].load(Acquire) & (WRITTEN | NAMED_ALONE) != 0)
    }

    /// Whether the card wrote there, now or when something else lay there.
    pub(super) fn once_by_card(&self, g: u64) -> bool {
        self.part(g / PER).is_some_and(|p| p.by_card[(g % PER) as usize].load(Acquire) & ONCE != 0)
    }

    fn writes_of(&self, g: u64) -> u32 {
        self.part(g / PER).map_or(0, |p| p.written[(g % PER) as usize].load(Acquire))
    }

    /// Whether a step of a round is to be done.
    pub(super) fn drain_due(&self, b: &Backing) -> bool {
        b.drain.next <= self.frame.load(Relaxed) && on()
    }

    /// The next step.
    pub(super) fn drain(&self) {
        let now = self.frame.load(Relaxed);
        let mut copier = self.copier.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(round) = self.lock().drain.round.take() else {
            if let Err(why) = self.begin_round(&mut copier, now) {
                tracing::warn!(why, "PC renderer: what heavy scenes leave behind stays in the card's memory");
                self.lock().drain.next = u64::MAX;
            }
            return;
        };
        let (round, next) = match round.switched {
            None if copier.as_ref().is_some_and(|c| c.done() < round.value) => (Some(round), now + 1),
            None => (Some(self.switch(round, now)), now + FRAMES),
            Some(at) if at + FRAMES > now => (Some(round), at + FRAMES),
            Some(_) => {
                self.end_round(round, now);
                (None, now + PAUSE)
            }
        };
        let mut b = self.lock();
        (b.drain.round, b.drain.next) = (round, next);
    }

    /// Closes the emptiest heaps, if much is free, and has the card copy what is left in them.
    fn begin_round(&self, copier: &mut Option<Copier>, now: u64) -> Result<(), String> {
        let (round, copies) = {
            let mut b = self.lock();
            let b = &mut *b;
            b.drain.next = now + LOOK;
            let there = |t: &Tiles| t.heap.is_some() && !t.shows.is_empty() && t.used != 0;
            let mut order: Vec<(u32, u32)> = b.heaps.iter().zip(0..).filter(|(t, _)| there(t)).map(|(t, n)| (t.used, n)).collect();
            let used: usize = order.iter().map(|o| o.0 as usize).sum();
            // (Memory is wanted right now: what is free is about to be used.)
            let short = card::short();
            #[cfg(test)]
            let short = short || b.drain.tight;
            if order.len() * TILES <= used + loose(used, short) || b.free.len() < LOW {
                return Ok(());
            }
            order.sort_unstable();
            let mut room = order.len() * TILES - used;
            let (mut heaps, mut left): (Vec<u32>, Vec<(u64, (u32, u32))>) = (Vec::new(), Vec::new());
            for &(used, n) in &order {
                // (What moves has to fit into the holes of those that stay.)
                let fits = left.len() + used as usize <= room - (TILES - used as usize);
                if heaps.len() == FROM || left.len() + used as usize > MOVES || used as usize > TILES * 3 / 4 || !fits {
                    break;
                }
                let t = &mut b.heaps[n as usize];
                if t.rests > now {
                    continue;
                }
                let of: Vec<(u64, (u32, u32))> = t.holds.iter().zip(0..).filter(|(g, _)| **g != 0).map(|(&g, i)| (g, (n, i))).collect();
                if of.iter().any(|(g, _)| self.written_by_card(*g) || !b.held.contains_key(g)) {
                    t.rests = now + REST;
                    self.counts.stuck.fetch_add(1, Relaxed);
                    continue;
                }
                room -= TILES - used as usize;
                heaps.push(n);
                left.extend(of);
            }
            // The holes of the fullest first, and of those that cannot run empty before all others.
            let mut into: Vec<(bool, u32, u32)> =
                order.iter().filter(|(_, n)| !heaps.contains(n)).map(|&(used, n)| (b.heaps[n as usize].rests > now, used, n)).collect();
            into.sort_unstable_by(|a, b| b.cmp(a));
            let holes: Vec<(u32, u32)> = into.iter().flat_map(|&(.., n)| b.free.range((n, 0)..(n + 1, 0)).copied()).take(left.len()).collect();
            if heaps.is_empty() || holes.len() < left.len() {
                return Ok(());
            }
            for &n in &heaps {
                b.heaps[n as usize].closed = true;
                (0..TILES as u32).for_each(|i| _ = b.free.remove(&(n, i)));
            }
            let mut moves = Vec::with_capacity(left.len());
            let mut copies = Vec::with_capacity(left.len());
            for ((g, from), to) in left.into_iter().zip(holes) {
                b.free.remove(&to);
                b.heaps[to.0 as usize].used += 1;
                let whole = |n: u32| b.heaps[n as usize].there()._whole.clone();
                copies.push((whole(from.0), from.1, whole(to.0), to.1));
                moves.push(Move { g, from, to, written: self.writes_of(g) });
            }
            b.drain.next = now + 1;
            (Round { heaps, moves, value: 0, switched: None }, copies)
        };
        let done = (|| {
            if copier.is_none() {
                *copier = Some(Copier::new(&self.device)?);
            }
            copier.as_mut().expect("just made").copy(&copies)
        })();
        match done {
            Ok(value) => {
                self.lock().drain.round = Some(Round { value, ..round });
                Ok(())
            }
            Err(why) => {
                // (The heaps stay closed, the tiles taken: whatever ran before the error may still write there.)
                Err(why)
            }
        }
    }

    /// Gives the granules nobody wrote meanwhile their new places.
    fn switch(&self, mut round: Round, now: u64) -> Round {
        let _alone = self.gate.write().unwrap_or_else(PoisonError::into_inner);
        let mut b = self.lock();
        let b = &mut *b;
        let mut runs = Runs::default();
        let stays = |b: &Backing, m: &Move| b.places.get(&m.g) != Some(&m.from) || !b.held.contains_key(&m.g) || self.written_by_card(m.g) || self.writes_of(m.g) != m.written;
        let (stay, go): (Vec<Move>, Vec<Move>) = round.moves.into_iter().partition(|m| stays(b, m));
        for m in &go {
            self.places_of(b, m.g, |step, earlier, to| runs.add(step, earlier, to, m.to));
        }
        let done = self.map(b, runs.0);
        // (That fails only where a window is missing, and all of these are there.)
        debug_assert!(done.is_ok());
        for m in &stay {
            self.free_tile(b, m.to, now);
        }
        for m in &go {
            b.heaps[m.from.0 as usize].holds[m.from.1 as usize] = 0;
            b.heaps[m.to.0 as usize].holds[m.to.1 as usize] = m.g;
            b.places.insert(m.g, m.to);
            self.set_granule(m.g, b.heaps[m.to.0 as usize].there().cpu + m.to.1 as usize * GRANULE as usize);
        }
        self.counts.moved.fetch_add(go.len() as u64, Relaxed);
        self.counts.not_moved.fetch_add(stay.len() as u64, Relaxed);
        round.moves = go;
        round.switched = Some(now);
        round
    }

    /// No list reads the old tiles any more.
    fn end_round(&self, round: Round, now: u64) {
        let mut b = self.lock();
        let b = &mut *b;
        for m in &round.moves {
            b.heaps[m.from.0 as usize].used -= 1;
        }
        let mut going = Vec::new();
        for n in round.heaps {
            let t = &mut b.heaps[n as usize];
            if t.used == 0 {
                going.extend(self.nothing_leads_to(b, n));
                continue;
            }
            // (Something in it was written meanwhile. It is as any other for a while.)
            (t.closed, t.rests) = (false, now + LOOK);
            let free: Vec<(u32, u32)> = t.holds.iter().zip(0..).filter(|(g, _)| **g == 0).map(|(_, i)| (n, i)).collect();
            b.free.extend(free);
        }
        self.counts.drained.fetch_add(going.len() as u64, Relaxed);
        let after = self.mapper.sent();
        b.gone.extend(going.into_iter().map(|h| (after, h)));
    }
}

#[cfg(test)]
#[path = "space_drain_tests.rs"]
mod tests;
