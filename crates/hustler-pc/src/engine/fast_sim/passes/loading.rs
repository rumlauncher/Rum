//! What is to be loaded is looked for in turns, but at once when the engine says that it is urgent.
use super::super::{Code, base, function, global, known};
use super::Turn;

static TURN: Turn = Turn::new(0);

const URGENT: usize = 0x745_5E70;
const WAITING: usize = 0xA02_DFB8;

const START: usize = 0xCA_33E0;
const CLEAR_PARTS: usize = 0x275_3410;
const RELEASE: usize = 0x3E8_1640;
/// The jump to [`START`].
const JUMP: (usize, [u8; 5]) = (0xCA_3390, [0xE9, 0x4B, 0, 0, 0]);

unsafe extern "system" fn start(pass: *mut u8) {
    // SAFETY: called as the engine's own.
    unsafe {
        if TURN.due() | (global::<u8>(URGENT) != 0) {
            function::<unsafe extern "system" fn(*mut u8)>(START)(pass);
        } else {
            // (What waits for the end of the pass must not wait for the next one.)
            function::<unsafe extern "system" fn()>(CLEAR_PARTS)();
            function::<unsafe extern "system" fn(*mut u8, *mut u8)>(RELEASE)(global(WAITING), std::ptr::null_mut());
        }
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) {
    const WHAT: &str = "search for what to load";
    let code = [
        Code(0xCA_3370, 0xCA_33D1, "0b9c3b9dd451257d18d01d2e378820b09710688e3590ecace12c255e8458c5e4"),
        Code(START, 0xCA_3535, "c90a6d4ed783bb99a93e7e03edceee75bcaf6e3290622cbda4af0cd02f8a356a"),
        Code(0x47_0A10, 0x47_0A3A, "79119067744c356aa267b4edeae41fa06958ee2075f1d2fd8469eb6c8f48c16a"),
        Code(0x5D_F580, 0x5D_F5EF, "8f76a81991a794b297320c96fdd61f86d1f7577d1644f1990e9306408a058c97"),
        Code(RELEASE, 0x3E8_168F, "65ec6663818f467fce02c27667f4821b6a6f9fc0589df30b35a04b53306891b8"),
        Code(0x22A_1B50, 0x22A_1B67, "5f8735d984856d9ea25c3376a37d96aaa5150de52080056a61cb8dc75e415f8e"),
        Code(0x4A_B570, 0x4A_B596, "fe242411c1951081a83946b2155a6f545afe2b2dda0d10f90d06bbbc03de96aa"),
        Code(CLEAR_PARTS, 0x275_345D, "e12ffdc9996626c262412686d576f6acd1067c4f45fbd2cee12be76c307d56ab"),
    ];
    // SAFETY: the caller's; the jump is all of an instruction, and ours goes on in the same way.
    let there = unsafe { known(WHAT, &code) }
        && match unsafe { larp_loader::replace(base() + JUMP.0, &JUMP.1, start as *const () as usize) } {
            Ok(()) => true,
            Err(why) => {
                tracing::warn!("faster simulation: {WHAT} stays the engine's own: {why}");
                false
            }
        };
    all.push((WHAT, there));
}
