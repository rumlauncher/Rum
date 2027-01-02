//! What is done for people after the physics and after the camera is left out for those whom nobody has seen for some frames.
use super::{DUE, FORCED, FRAME, HIDDEN, PED, VIEWS, last_seen};
use super::super::{Call, Code, fighting, function, global, known, place, player, rate_of, read};

const AFTER_PHYSICS: u8 = 0x4;
const GROUPS: usize = 0xAB7_EF10;

const PHYSICS: usize = 0x506_4F50;
const CAMERA: usize = 0x500_1B40;
const GROUP_OF: usize = 0x4EC_A8C0;

/// People who are posed together wait for each other's update: one that is left out would stop the frame for good.
///
/// # Safety
/// The program at [`super::super::base`] runs.
unsafe fn grouped(id: u32) -> bool {
    // SAFETY: by contract.
    unsafe {
        let groups: *const u8 = global(GROUPS);
        !groups.is_null() && shared(function::<unsafe extern "system" fn(*const u8, u32) -> *const u8>(GROUP_OF)(groups.add(0x280), id))
    }
}

/// # Safety
/// `group` is the engine's, or nothing.
unsafe fn shared(group: *const u8) -> bool {
    // SAFETY: by contract.
    unsafe { !group.is_null() && read::<u32>(group, 4) > 1 }
}

/// # Safety
/// Both are the engine's.
unsafe fn unwatched(director: *const u8, rate: *const u8, frame: u32) -> bool {
    // SAFETY: by contract.
    unsafe {
        let entity: *const u8 = read(director, 0);
        !rate.is_null()
            && read::<u8>(entity, 0x30) == PED
            && entity != player()
            && read::<u8>(rate, 0xE8) & VIEWS == 0
            && read::<u8>(rate, 0x119) & FORCED == 0
            && last_seen(read(entity, 0x9C)).is_some_and(|last| frame.wrapping_sub(last) > HIDDEN)
            && !grouped(read(entity, 0x9C))
            && !fighting(entity)
    }
}

unsafe extern "system" fn after_physics(part: *const u8, second: usize, third: usize, counter: usize) -> u64 {
    // SAFETY: called as the engine's own.
    unsafe {
        let director: *const u8 = read(part, 0x30);
        let rate = rate_of(director);
        if !unwatched(director, rate, global(FRAME)) {
            return function::<unsafe extern "system" fn(*const u8, usize, usize, usize) -> u64>(PHYSICS)(part, second, third, counter);
        }
        let marks: u8 = read(rate, 0x119);
        if marks & DUE != 0 || read::<u8>(rate, 0x116) == 0 && read::<u8>(rate, 0x11A) & DUE != 0 {
            rate.add(0x119).write(marks | AFTER_PHYSICS);
        }
        1
    }
}

unsafe extern "system" fn after_camera(director: *mut u8, step: f32, counter: usize) -> u64 {
    // SAFETY: called as the engine's own.
    unsafe {
        let frame: u32 = global(FRAME);
        if !unwatched(director, rate_of(director), frame) {
            return function::<unsafe extern "system" fn(*mut u8, f32, usize) -> u64>(CAMERA)(director, step, counter);
        }
        if read::<u32>(director, 0x408) == frame || read::<u32>(director, 0x418) == 1 {
            director.add(0x40C).cast::<u32>().write_unaligned(frame);
        }
        1
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "poses nobody sees";
    let code = [
        Code(PHYSICS, 0x506_502D, "fc26e0c9d445cf72eb75cc68605b14b2b01813688a607d7609adcbf7bbb8970c"),
        Code(CAMERA, 0x500_1CAB, "85775994050069c31343b4feb3dd52de67f4c236af213a74b07ef8b9ed797779"),
        Code(0x4EC_A690, 0x4EC_A72F, "1e42eccef081453658741f1edb9fdd4d7f2b767caab5a5db079d99622d1a20fa"),
        Code(GROUP_OF, 0x4EC_AA05, "1a3eef293eaea2056edc964f213bf414d5671a79f5c365f66966dccaf7ebb6cb"),
    ];
    let calls = [
        Call { at: 0x506_4F30, to: PHYSICS, with: after_physics as *const () as usize },
        Call { at: 0x399_458D, to: CAMERA, with: after_camera as *const () as usize },
    ];
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &calls)? }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_is_posed_with_others_is_not_left_out() {
        let of = |many: u32| {
            let group = [7u32, many, 0, 0];
            // SAFETY: it has its number where the engine's have it.
            unsafe { shared(group.as_ptr().cast()) }
        };
        // SAFETY: nothing is no group.
        assert!(!of(0) && !of(1) && of(2) && of(5) && !unsafe { shared(std::ptr::null()) });
    }
}
