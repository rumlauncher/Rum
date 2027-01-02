//! The effects of a vehicle the camera does not see come every fourth frame.
use super::{CAMERA, Call, Code, TURN, function, global, known, owner, place, read, viewed};

const TURNS: u32 = 4;
const UPDATE: usize = 0x4EC_11E0;

unsafe extern "system" fn update(effects: *const u8) {
    // SAFETY: called as the engine's own.
    unsafe {
        let entity = owner(effects);
        let waits = !entity.is_null()
            && !global::<u32>(TURN).wrapping_add(read(entity, 0xF8)).is_multiple_of(TURNS)
            && !viewed(entity, CAMERA);
        if !waits {
            function::<unsafe extern "system" fn(*const u8)>(UPDATE)(effects);
        }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "effects of vehicles";
    let code = [Code(0x4EC_12D0, 0x4EC_12FD, "da348628d61b4c6abcaa610928acaf4cbb2b429ff5996d3fe8a06710d11afaf0")];
    let calls = [0x3D9_0AA8, 0x3D9_0AF9, 0x3D9_0C81, 0x3D9_0CCB, 0x3D9_0E2A, 0x3D9_0E7A]
        .map(|at| Call { at, to: UPDATE, with: update as *const () as usize });
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &calls)? }));
    Ok(())
}
