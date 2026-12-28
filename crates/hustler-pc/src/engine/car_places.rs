//! A car's list of places is cut to the room its reader has.
//!
//! The engine works out how far a car is, for its detail, from a list of places kept with the car, and empties the list when it has. The list grows
//! without an end, as after a long pause beside a car, and the reader has room for 256 numbers on its stack and does not look: past that it writes over
//! its caller's registers and its way back, and the game ends. Here the list is cut to what fits before it is read; the engine's function does the rest.
//!
//! From Vilocity (Voidopcode, `adee6029`, `gamefixes.rs`; GPL-3.0-or-later). `LARP_CAR_PLACES_FIX=0`: the list stays as long as it is.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

/// The reader: `push r15; push r14; push r13`, with the car's part in `rcx`.
const READER: usize = 0x3D4_3BD0;
const READER_HAS: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
/// How many places there are, in the car's part (32 bits); how many further views the engine has, six at the most (32 bits).
const PLACES: usize = 0x4CC;
const VIEWS: usize = 0xAB5_6FA4;
/// The numbers the reader has room for.
const ROOM: u32 = 256;

static BASE: AtomicUsize = AtomicUsize::new(0);
static OWN: AtomicUsize = AtomicUsize::new(0);

/// So many of the places are read: for the car and for each of them there is a number for the camera and one for every further view (or for the one the
/// engine has in their stead).
fn fits(places: u32, views: u32) -> u32 {
    places.min(ROOM / (1 + views.clamp(1, 6)) - 1)
}

extern "system" fn read(car: usize) {
    // SAFETY: the engine's own count of its views, and the car's of its places, which the function called here empties itself.
    let (views, places) = unsafe { (((BASE.load(Relaxed) + VIEWS) as *const u32).read_volatile(), &mut *((car + PLACES) as *mut u32)) };
    let most = fits(*places, views);
    if most < *places {
        static TIMES: AtomicU64 = AtomicU64::new(0);
        let n = TIMES.fetch_add(1, Relaxed) + 1;
        if n.is_power_of_two() {
            tracing::info!("the engine: a car had {} places where {most} can be read, for the {n}th time; the rest is left out", *places);
        }
        *places = most;
    }
    // SAFETY: the engine's function, with its own argument.
    unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(usize)>(OWN.load(Relaxed))(car) }
}

/// # Safety
/// See [`super::install`].
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("LARP_CAR_PLACES_FIX").is_ok_and(|v| v.trim() == "0") {
        tracing::info!("the engine: a car's list of places stays as long as it is (LARP_CAR_PLACES_FIX=0)");
        return Ok(());
    }
    BASE.store(base, Relaxed);
    // SAFETY: by contract. Three whole instructions without an address in them, and ours takes what the function takes.
    unsafe { larp_loader::detour(base + READER, &READER_HAS, &[], read as *const () as usize, &OWN) }.map_err(|e| format!("the engine: a car's list of places at +{READER:#x}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_read_fits_the_room_and_what_fits_stays() {
        for (views, most) in [127, 127, 84, 63, 50, 41, 35, 35].into_iter().enumerate() {
            let views = views as u32;
            assert!((1 + most) * (1 + views.clamp(1, 6)) <= ROOM);
            assert_eq!([0, most, most + 1, u32::MAX].map(|places| fits(places, views)), [0, most, most, most], "{views} views");
        }
    }

    /// The list is cut before the engine's function sees it.
    #[test]
    fn the_engines_function_gets_the_cut_list() {
        static SAW: AtomicUsize = AtomicUsize::new(usize::MAX);
        extern "system" fn engines(car: usize) {
            // SAFETY: the memory below.
            SAW.store(unsafe { ((car + PLACES) as *const u32).read() } as usize, Relaxed);
        }
        let views = 3u32;
        BASE.store((&raw const views as usize).wrapping_sub(VIEWS), Relaxed);
        OWN.store(engines as *const () as usize, Relaxed);
        for (had, left) in [(0, 0), (63, 63), (64, 63), (70_000, 63)] {
            let mut car = vec![0u32; PLACES / 4 + 1];
            car[PLACES / 4] = had;
            read(car.as_mut_ptr() as usize);
            assert_eq!(SAW.load(Relaxed), left);
        }
    }

    #[test]
    #[ignore = "needs the game's program"]
    fn the_games_program_is_the_one_this_goes_by() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let s = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(READER as u32))).unwrap();
        let code = &file[s.file_offset as usize + READER - s.rva as usize..][..0xD00];
        assert!(code.starts_with(&READER_HAS));
        // Room for 256 numbers from rsp+1C0h on, with what it saved for its caller behind them: mov qword ptr [rsp+1B8h], 100h.
        assert!(code.windows(12).any(|w| w == [0x48, 0xC7, 0x84, 0x24, 0xB8, 0x01, 0, 0, 0x00, 0x01, 0, 0]));
        // It names the count of the views and that of the places.
        assert!((0..code.len() - 4).any(|n| READER.wrapping_add(n + 4).wrapping_add_signed(i32::from_le_bytes(code[n..n + 4].try_into().unwrap()) as isize) == VIEWS));
        assert!(code.windows(4).any(|w| w == (PLACES as u32).to_le_bytes()));
    }
}
