//! The engine's pools of components.

#[repr(C)]
struct Pool {
    items: *mut u8,
    stride: u32,
    capacity: u32,
    _used: [u8; 0x18],
    states: *const u32,
    live: u32,
}

const _: () = {
    assert!(std::mem::offset_of!(Pool, capacity) == 0xC);
    assert!(std::mem::offset_of!(Pool, states) == 0x28);
    assert!(std::mem::offset_of!(Pool, live) == 0x30);
};

/// Everything that lives in the pool the variable at `rva` points to, with its number.
///
/// # Safety
/// The variable is of this kind, and nothing comes or goes meanwhile.
pub(super) unsafe fn each(rva: usize, mut visit: impl FnMut(u32, *mut u8)) {
    // SAFETY: by contract.
    unsafe {
        let pool = super::global::<*const Pool>(rva);
        if pool.is_null() || (*pool).items.is_null() || (*pool).states.is_null() {
            return;
        }
        let pool = &*pool;
        for slot in 0..pool.capacity.min(0x1_FFFF) {
            if !pool.states.add(slot as usize).read() & pool.live == 0 {
                visit(slot, pool.items.add(slot as usize * pool.stride as usize));
            }
        }
    }
}
