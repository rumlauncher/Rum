//! The list of what the views of a frame have: the engine sorts it by kind, here in one go and in place. (No rate changes by this. It goes with the
//! rest, since the materials of far things ([`super::distant`]) read the same list.)
use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
use std::cell::RefCell;

use super::{Call, Code, base, function, global, known, place, read};

const LIST: usize = 0x940_BFF0;
const LIST_END: usize = 0x957_F170;
const NEW_END: usize = 0x76B_8FA8;
const STARTS: usize = 0x957_F178;
const LAST: usize = 0x957_F180;
const KINDS: usize = 28;
const MANY: usize = 1 << 16;
const AHEAD: usize = 24;

const SORT: usize = 0x547_BE70;

#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Seen {
    entity: *const u8,
    pub(super) distance: f32,
    flags: u32,
    fade: u64,
    views: u64,
}

const _: () = assert!(size_of::<Seen>() == 32);

impl Seen {
    pub(super) fn entity(&self) -> Option<*const u8> {
        (self.flags & 1 != 0 && !self.entity.is_null()).then_some(self.entity)
    }

    pub(super) fn shown(&self, views: u64) -> bool {
        self.fade >> 8 & views != 0
    }

    pub(super) fn asked(&self) -> bool {
        self.views >> 48 & 1 != 0
    }

    /// [`KINDS`]: it goes behind the end.
    ///
    /// # Safety
    /// It is of the engine's list.
    unsafe fn kind(&self) -> usize {
        // SAFETY: by contract.
        let sorted = |entity: &*const u8| unsafe { !read::<*const u8>(*entity, 0x28).is_null() && read::<u8>(*entity, 0x95) & 1 != 0 };
        self.entity().filter(sorted).map_or(KINDS, |_| usize::from((self.flags >> 18) as u8))
    }
}

thread_local! {
    static PLACES: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

/// # Safety
/// The program at [`base`] runs, and nobody else has the list now.
unsafe fn listed<'a>() -> Option<&'a mut [Seen]> {
    // SAFETY: by contract.
    unsafe {
        let end = match global::<usize>(NEW_END) {
            0 => global::<usize>(LIST_END),
            end => end,
        };
        let first = base() + LIST;
        let count = end.wrapping_sub(first) / size_of::<Seen>();
        (2..=MANY).contains(&count).then(|| std::slice::from_raw_parts_mut(first as *mut Seen, count))
    }
}

/// Each goes to its place, and `places` counts from nought afterwards.
fn settle<T: Copy>(all: &mut [T], places: &mut [u16]) {
    for i in 0..all.len() {
        let mut to = usize::from(std::mem::replace(&mut places[i], i as u16));
        if to == i {
            continue;
        }
        let mut held = all[i];
        while to != i {
            std::mem::swap(&mut held, &mut all[to]);
            to = usize::from(std::mem::replace(&mut places[to], to as u16));
        }
        all[i] = held;
    }
}

/// From the kind of each to its place: by kind, and within one in the order they had. Where each kind begins.
fn arrange(kinds: &mut [u16], sizes: [u32; KINDS + 1]) -> [u32; KINDS + 1] {
    let (mut starts, mut next) = ([0u32; KINDS + 1], 0);
    for (start, size) in starts.iter_mut().zip(sizes) {
        *start = next;
        next += size;
    }
    let mut next = starts;
    for place in kinds {
        let next = &mut next[usize::from(*place)];
        *place = *next as u16;
        *next += 1;
    }
    starts
}

/// Whether it is done.
///
/// # Safety
/// See [`listed`].
unsafe fn sorted(places: &mut Vec<u16>) -> bool {
    let variable = |at: usize| (base() + at) as *mut usize;
    // SAFETY: by contract; what comes later in the list is only fetched.
    unsafe {
        let Some(seen) = listed() else {
            return false;
        };
        places.clear();
        let mut sizes = [0u32; KINDS + 1];
        for (i, at) in seen.iter().enumerate() {
            if let Some(entity) = seen.get(i + AHEAD).and_then(Seen::entity) {
                _mm_prefetch::<_MM_HINT_T0>(entity.wrapping_add(0x28).cast());
                _mm_prefetch::<_MM_HINT_T0>(entity.wrapping_add(0x95).cast());
            }
            let kind = at.kind();
            let Some(size) = sizes.get_mut(kind) else {
                return false;
            };
            *size += 1;
            places.push(kind as u16);
        }
        let starts = arrange(places, sizes);
        settle(seen, places);
        let kept = starts[KINDS] as usize;
        variable(LIST_END).write(seen.as_ptr().add(kept).addr());
        if kept != 0 {
            let table = variable(STARTS).read() as *mut u32;
            let lowest = sizes.iter().position(|size| *size != 0).unwrap_or(0);
            for (kind, start) in starts.iter().enumerate().take(KINDS).skip(lowest + 1) {
                table.add(kind).write(*start);
            }
            let last = table.add(KINDS - 1).read() as usize;
            variable(LAST).write(seen.as_ptr().add(last).addr());
        }
        true
    }
}

unsafe extern "system" fn sort() {
    // SAFETY: called as the engine's own, which does it where ours cannot.
    unsafe {
        if !PLACES.with_borrow_mut(|places| sorted(places)) {
            function::<unsafe extern "system" fn()>(SORT)();
        }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "order of what is seen";
    let code = [
        Code(SORT, 0x547_C10A, "5df9fdf55e6aa02e506b5e1f7fa8201b06f56ecacda8435a9da51cbcdb1f8772"),
        Code(0x547_C110, 0x547_CB65, "52ae5aa949b969c8007b7c516274b335050d937db4d8d2244ed5493179fc942e"),
        Code(0xB5_F960, 0xB5_F985, "b13151034884843b848c96c5b876130ae852b3e02cbd08cd9ed0dd03526e713b"),
    ];
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &[Call { at: 0xB5_F964, to: SORT, with: sort as *const () as usize }])? }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_there_once_by_kind_and_in_its_order() {
        let kinds: Vec<u16> = (0..5000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 20) as u16 % (KINDS as u16 + 1)).collect();
        let mut all: Vec<_> = kinds.iter().copied().enumerate().map(|(n, kind)| (kind, n)).collect();
        let mut want = all.clone();
        want.sort_by_key(|one| one.0);
        let mut sizes = [0; KINDS + 1];
        kinds.iter().for_each(|&kind| sizes[usize::from(kind)] += 1);
        let mut places = kinds;
        let starts = arrange(&mut places, sizes);
        settle(&mut all, &mut places);
        assert_eq!(all, want);
        assert!(starts.iter().enumerate().all(|(kind, &start)| want.iter().position(|one| usize::from(one.0) == kind) == Some(start as usize)));
    }
}
