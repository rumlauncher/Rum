//! A texture that needed no other size when it was looked at last is not looked at again for some frames: more of them the farther the thing with it is.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::{Call, Code, FRAME, SECTOR, function, global, known, place, read};

const POOLS: usize = 0xABB_E7C0;
const NOBODY: u32 = 0x1_FFFF;
const KINDS: u32 = 1 << 1 | 1 << 4 | 1 << 9 | 1 << 10 | 1 << 12 | 1 << 13;
/// In frames.
const NEAR: u32 = 2;
const FAR: u32 = 6;
const METRES_A_FRAME: f32 = 25.0;
const SPREAD: u32 = 4;
/// So many milliseconds of a request's life for each frame it is not looked at.
const EXPIRY_A_FRAME: u32 = 50;
const KEPT: usize = 1 << 15;

const ASK: usize = 0x220_2280;

/// Whose it is (24 bits), and an [`Answer`].
static ANSWERS: [AtomicU64; KEPT] = [const { AtomicU64::new(0) }; KEPT];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Answer {
    /// The low twelve bits of its number.
    frame: u32,
    left: u32,
    marks: [u8; 3],
}

impl Answer {
    fn held(held: u64) -> Self {
        let [_, level, finest, sized] = (held as u32).to_be_bytes();
        Self { frame: (held >> 28) as u32 & 0xFFF, left: (held >> 24) as u32 & 0xF, marks: [level, finest, sized] }
    }

    fn with(&self, tag: u64) -> u64 {
        let [level, finest, sized] = self.marks;
        tag << 40 | u64::from(self.frame & 0xFFF) << 28 | u64::from(self.left) << 24 | u64::from(u32::from_be_bytes([0, level, finest, sized]))
    }
}

/// # Safety
/// `item` is a request of the engine's.
unsafe fn settles(item: *const u8) -> bool {
    // SAFETY: by contract.
    unsafe {
        let (kind, part) = (read::<u8>(item, 0x76), read::<u8>(item, 0x77));
        KINDS >> (kind & 31) & 1 != 0 && !(kind == 4 && matches!(part, 0x15 | 0x19)) && read::<u32>(item, 0x1C) == 0
    }
}

/// # Safety
/// Both are the engine's.
unsafe fn distance(item: *const u8, view: *const u8) -> f32 {
    // SAFETY: by contract.
    unsafe {
        let id = read::<u32>(item, 0x70);
        let pool = global::<*const u8>(POOLS + (id >> 17 & 31) as usize * 8);
        if id & NOBODY == NOBODY || pool.is_null() {
            return 0.0;
        }
        let first = read::<*const u8>(pool, 0);
        if first.is_null() {
            return 0.0;
        }
        let entity = first.add((id & NOBODY) as usize * read::<u32>(pool, 8) as usize);
        let [x, y, z] = read::<[f32; 3]>(entity, 0x70);
        let sector = read::<[i16; 2]>(entity, 0x7C).map(|cells| f32::from(cells) * SECTOR);
        let eye = read::<[f32; 3]>(view, 0xBE0);
        let away = [x + sector[0] - eye[0], y + sector[1] - eye[1], z - eye[2]];
        away.iter().map(|axis| axis * axis).sum::<f32>().sqrt()
    }
}

/// So many frames without another look. `expires`: the request's life (milliseconds).
fn rests(apart: f32, seed: u32, expires: u16) -> u32 {
    let calm = (apart / METRES_A_FRAME) as u32;
    (NEAR + calm.min(FAR - NEAR) + seed % SPREAD).min(u32::from(expires) / EXPIRY_A_FRAME)
}

/// Whether the texture is to have another size (a byte, nought for no).
unsafe extern "system" fn ask(item: *mut u8, view: *const u8) -> u8 {
    // SAFETY: called as the engine's own.
    unsafe {
        let real: unsafe extern "system" fn(*mut u8, *const u8) -> u8 = function(ASK);
        if !settles(item) {
            return real(item, view);
        }
        let frame: u32 = global(FRAME);
        let key = (read::<u64>(item, 0x70) ^ (view.addr() as u64).rotate_right(20)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let slot = &ANSWERS[(key >> 49) as usize];
        let tag = key >> 25 & 0xFF_FFFF;
        let held = slot.load(Relaxed);
        let same = held >> 40 == tag;
        let last = Answer::held(held);
        if same && last.left != 0 && frame.wrapping_sub(last.frame) & 0xFFF <= 1 {
            let [level, finest, sized] = last.marks;
            item.add(0x79).cast::<[u8; 4]>().write([level, finest, 0, sized]);
            slot.store(Answer { frame, left: last.left - 1, ..last }.with(tag), Relaxed);
            return 0;
        }
        let answer = real(item, view);
        if answer != 0 {
            if same {
                slot.store(0, Relaxed);
            }
            return answer;
        }
        let left = rests(distance(item, view), (key >> 8) as u32, read(item, 0x74));
        slot.store(Answer { frame, left, marks: [read(item, 0x79), read(item, 0x7A), read(item, 0x7C)] }.with(tag), Relaxed);
        0
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "requests for textures";
    let code = [
        Code(ASK, 0x220_234B, "ce8724059a4834547af8fc7d1dca1c97765249ae9ba26a7354ccf7a5c132b69d"),
        Code(0x62_B9E0, 0x62_BCCC, "11c53692356b74572bf21159da089023c7dd6d780eda3a949fdebbf185a3eda5"),
    ];
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &[Call { at: 0x220_2174, to: ASK, with: ask as *const () as usize }])? }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_rests_for_some_frames_and_never_longer_than_its_request_lives() {
        let answer = Answer { frame: 0xABC, left: 9, marks: [3, 250, 7] };
        assert_eq!(Answer::held(answer.with(0xFF_FFFF)), answer);
        assert_eq!(answer.with(0x12_3456) >> 40, 0x12_3456);
        assert_eq!([(0.0, 0), (0.0, 3), (60.0, 0), (9999.0, 3)].map(|(apart, seed)| rests(apart, seed, u16::MAX)), [2, 5, 4, 9]);
        assert_eq!([0, 49, 100, 200].map(|expires| rests(9999.0, 3, expires)), [0, 0, 2, 4]);
    }
}
