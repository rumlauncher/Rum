use std::sync::atomic::AtomicBool;

use super::super::tests::bytes_of;
use super::*;
use crate::render::testgpu::Gpu;

/// So many MiB of granules, a street's worth, of which one in eight is left, and what each held.
fn after_a_street(space: &Space, a: u64, mib: u64) -> Vec<(u64, Vec<u8>)> {
    let n = (mib << 20) / GRANULE;
    let all: Vec<(u64, Vec<u8>)> = (0..n).map(|i| (a + i * GRANULE, bytes_of(i as usize, GRANULE as u32))).collect();
    for (at, bytes) in &all {
        space.hold(*at, GRANULE).expect("held");
        // SAFETY: our own vector.
        unsafe { space.write(*at, bytes.as_ptr(), GRANULE) }.expect("written");
    }
    all.into_iter()
        .enumerate()
        .filter_map(|(i, one)| {
            if i % 8 == 0 {
                return Some(one);
            }
            space.let_go(one.0, GRANULE);
            None
        })
        .collect()
}

/// Frames as the game has them: each with a list, and the thread behind it.
fn play(space: &Space, gpu: &Gpu, frames: u64) {
    for _ in 0..frames {
        space.frame();
        gpu.run(|_| {});
        while space.round(false).expect("a round") {}
    }
}

fn dealt(space: &Space) -> (usize, usize) {
    let b = space.lock();
    let of = b.heaps.iter().filter(|t| t.heap.is_some() && !t.shows.is_empty());
    of.fold((0, 0), |(heaps, used), t| (heaps + usize::from(t.used != 0), used + t.used as usize))
}

#[test]
fn what_a_heavy_scene_left_behind_goes_back_and_every_byte_stays() {
    let Some(gpu) = Gpu::get() else { return };
    let space = Space::new(&gpu.device).expect("the space");
    space.worker.store(true, Release);
    // (Over a seam between two windows, and with second addresses.)
    let a = (40u64 << 30) - (64 << 20);
    let left = after_a_street(&space, a, 192);
    let before = left[128].0;
    space.hold(before, 2 * GRANULE).expect("held");
    let short = space.short(before, 64).expect("a second address");
    // One is the card's to write, one is written again and again.
    let (by_card, busy) = (left[3].0, left[70].0);
    space.card_writes(by_card, 256);
    let was = space.pointer(by_card);
    play(&space, &gpu, FRAMES + 1);
    assert_eq!(dealt(&space).0 as u64 * HEAP, 192 << 20);
    let held = space.counts.heaps.load(Relaxed);
    for _ in 0..500 {
        play(&space, &gpu, 1);
        // SAFETY: our own vector.
        unsafe { space.write(busy, left[70].1.as_ptr(), 64) }.expect("written");
    }
    println!("{} -> {} MiB; {}", held >> 20, space.counts.heaps.load(Relaxed) >> 20, space.line());
    let (heaps, used) = dealt(&space);
    assert_eq!(used, left.len() + 1);
    assert!(heaps <= used / TILES + used / TILES / 8 + LOOSE / TILES + 1, "{heaps} heaps for {used} granules");
    assert!(space.counts.heaps.load(Relaxed) < held / 2);
    assert_eq!(space.pointer(by_card), was, "what the card writes stays");
    for (at, bytes) in &left {
        let (window, from) = space.place(*at).expect("a window");
        assert!(gpu.read_buffer(window, from, GRANULE) == *bytes, "{at:#x} on the card");
        let mut there = vec![0u8; 256];
        // SAFETY: as long as it is.
        assert!(unsafe { space.read(*at, there.as_mut_ptr(), 256) } && there == bytes[..256], "{at:#x} for the processor");
    }
    let (window, from) = space.place(short).expect("a window");
    assert!(gpu.read_buffer(window, from, 64) == left[128].1[..64], "the second address");
    // Everything goes in the end, and is used again.
    left.iter().for_each(|(at, _)| space.let_go(*at, GRANULE));
    space.let_go(before, 2 * GRANULE);
    play(&space, &gpu, FRAMES + KEPT + 2 * LOOK);
    assert_eq!(dealt(&space), (0, 0));
    let again = after_a_street(&space, a, 8);
    let (window, from) = space.place(again[5].0).expect("a window");
    assert!(gpu.read_buffer(window, from, GRANULE) == again[5].1);
    let said = gpu.complaints();
    assert!(said.is_empty(), "{said:?}");
}

/// While the card's memory is short less stays free in pieces, and every byte stays as well.
#[test]
fn less_is_left_over_while_memory_is_short() {
    let Some(gpu) = Gpu::get() else { return };
    let space = Space::new(&gpu.device).expect("the space");
    space.worker.store(true, Release);
    let left = after_a_street(&space, 3 << 30, 256);
    play(&space, &gpu, 500);
    let roomy = dealt(&space);
    space.lock().drain.tight = true;
    play(&space, &gpu, 500);
    let tight = dealt(&space);
    println!("{roomy:?} -> {tight:?} heaps and granules; {}", space.line());
    assert!(tight.0 < roomy.0 && tight.0 * TILES <= tight.1 + loose(tight.1, true) + TILES, "{roomy:?} -> {tight:?}");
    for (at, bytes) in &left {
        let (window, from) = space.place(*at).expect("a window");
        assert!(gpu.read_buffer(window, from, GRANULE) == *bytes, "{at:#x} on the card");
    }
    assert_eq!(gpu.complaints(), Vec::<String>::new());
}

/// Where the card wrote before it is taken to write again: those granules lie together, and the heaps of the others can run empty.
#[test]
fn what_the_card_writes_lies_together_the_second_time() {
    let Some(gpu) = Gpu::get() else { return };
    let space = Space::new(&gpu.device).expect("the space");
    let at = |i: u64| (3u64 << 30) + i * GRANULE;
    let n = 16 * TILES as u64;
    let by_card = |i: u64| i % 16 == 0;
    let heaps = |of: &dyn Fn(u64) -> bool| {
        let b = space.lock();
        (0..n).filter(|&i| of(i)).map(|i| b.places[&(at(i) / GRANULE)].0).collect::<BTreeSet<u32>>()
    };
    let hold = || (0..n).for_each(|i| _ = space.hold(at(i), GRANULE).expect("held"));
    hold();
    (0..n).filter(|&i| by_card(i)).for_each(|i| space.card_writes(at(i), 256));
    assert_eq!(heaps(&by_card).len(), 16);
    (0..n).for_each(|i| space.let_go(at(i), GRANULE));
    play(&space, &gpu, FRAMES + 1);
    hold();
    assert_eq!(heaps(&by_card).len(), 1);
    // (It is only where they lie: nobody wrote there yet, so they may move.)
    assert!(!space.written_by_card(at(0) / GRANULE));
    assert_eq!(gpu.complaints(), Vec::<String>::new());
}

/// Lists that run while granules get other tiles, and writers that never stop: nobody ever reads anything but what was written.
#[test]
fn lists_in_flight_read_the_same_while_it_moves() {
    let Some(gpu) = Gpu::get() else { return };
    let space = Space::new(&gpu.device).expect("the space");
    space.worker.store(true, Release);
    let left = after_a_street(&space, 3 << 30, 128);
    let stop = AtomicBool::new(false);
    let own = 5u64 << 30;
    std::thread::scope(|s| {
        for t in 0..2 {
            let (left, stop, space, gpu) = (&left, &stop, &space, &gpu);
            s.spawn(move || {
                let mut i = t;
                let mut looked = 0;
                while !stop.load(Relaxed) {
                    let (at, bytes) = &left[i * 7 % left.len()];
                    let (window, from) = space.place(*at).expect("a window");
                    assert!(gpu.read_buffer(window, from, GRANULE) == *bytes, "{at:#x} after {looked} looks");
                    (i, looked) = (i + 1, looked + 1);
                }
                println!("{looked} looks");
            });
        }
        let (stop, space, gpu) = (&stop, &space, &gpu);
        s.spawn(move || {
            space.hold(own, 8 * GRANULE).expect("held");
            let mut n = 0u64;
            while !stop.load(Relaxed) {
                n += 1;
                for i in 0..8 {
                    // SAFETY: our own number.
                    unsafe { space.write(own + i * GRANULE + 8, (&raw const n).cast(), 8) }.expect("written");
                }
                for i in 0..8 {
                    let mut there = 0u64;
                    // SAFETY: as long as it is.
                    assert!(unsafe { space.read(own + i * GRANULE + 8, (&raw mut there).cast(), 8) } && there == n, "what was written is there");
                }
                if n % 64 == 0 {
                    let (window, from) = space.place(own + 8).expect("a window");
                    assert!(gpu.read_buffer(window, from, 8) == n.to_le_bytes(), "the card sees the last write");
                }
            }
        });
        for _ in 0..400 {
            play(space, gpu, 1);
        }
        stop.store(true, Relaxed);
    });
    println!("{}", space.line());
    assert!(space.counts.drained.load(Relaxed) * HEAP >= 64 << 20, "{}", space.line());
    let said = gpu.complaints();
    assert!(said.is_empty(), "{said:?}");
}
