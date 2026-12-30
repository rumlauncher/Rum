//! A setting of NVIDIA's driver for this program: more room for programs on the card.
//!
//! The driver keeps settings by program ("profiles", which its control panel shows too). One of them has no name in NVIDIA's own list, [`SETTING`]:
//! the bytes the driver keeps programs in, 512 MiB if nothing is set. It has been seen to crash with that when a program has as many of them as this
//! game. It is read here once at the start, and written if it is less than [`enough`]. The driver lets only an administrator write it, so the line in
//! the log says what to do if it is too little; it stays when this program is gone.
use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{s, w};

pub(super) const NVIDIA: u32 = 0x10de;

const SETTING: u32 = 0x001a_bc0f;

/// The bytes for a card with so much memory: 1 GiB, and 2 with 11 GiB or more. (After Fidelity's `advisor.rs`, from Darner. The most the setting can say.)
fn enough(card: u64) -> u32 {
    if card >= 11 << 30 { 2 << 30 } else { 1 << 30 }
}

/// The profile a program without one gets.
const PROFILE: &str = "Hustler";

/// Answers of the driver's that mean something here.
const NO_SUCH_SETTING: i32 = -160;
const NO_SUCH_PROFILE: i32 = -163;
const NO_SUCH_PROGRAM: i32 = -166;
const ADMINISTRATORS_ONLY: i32 = -137;

type Text = [u16; 2048];
type Handle = *mut c_void;

#[repr(C)]
struct Profile {
    version: u32,
    name: Text,
    cards: u32,
    predefined: u32,
    programs: u32,
    settings: u32,
}

#[repr(C)]
struct Program {
    version: u32,
    predefined: u32,
    name: Text,
    friendly: Text,
    launcher: Text,
}

/// (Its values are a number, a text or bytes, whichever is longest.)
#[repr(C)]
struct Setting {
    version: u32,
    name: Text,
    id: u32,
    kind: u32,
    place: u32,
    predefined_now: u32,
    predefined_valid: u32,
    predefined: [u32; 1025],
    value: [u32; 1025],
}

const _: () = assert!(size_of::<Profile>() == 4116 && size_of::<Program>() == 12296 && size_of::<Setting>() == 12320);

/// A structure of the driver's: numbers throughout, with its version (which has its size in it).
fn empty<T>() -> Box<T> {
    // SAFETY: only the three above are made, for which noughts are fine; each begins with its version.
    unsafe {
        let mut new: Box<T> = Box::new(std::mem::zeroed());
        (&raw mut *new).cast::<u32>().write(size_of::<T>() as u32 | 1 << 16);
        new
    }
}

fn text(from: &str) -> Option<Text> {
    let mut to = [0; 2048];
    let mut n = 0;
    for c in from.encode_utf16() {
        *to[..2047].get_mut(n)? = c;
        n += 1;
    }
    Some(to)
}

/// Why it did not work, with the driver's answer if it gave one.
struct Refused(String, i32);

impl<T: Into<String>> From<T> for Refused {
    fn from(why: T) -> Refused {
        Refused(why.into(), 0)
    }
}

/// The driver's functions, by their numbers.
struct Driver(unsafe extern "C" fn(u32) -> *const c_void);

impl Driver {
    fn load() -> Result<Driver, Refused> {
        // SAFETY: the driver's library from Windows' folder, for good; its one export has this signature.
        unsafe {
            let library = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).map_err(|e| format!("nvapi64.dll: {e}"))?;
            let query = GetProcAddress(library, s!("nvapi_QueryInterface")).ok_or("nvapi64.dll has no nvapi_QueryInterface")?;
            let driver = Driver(std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(u32) -> *const c_void>(query));
            let begin: unsafe extern "C" fn() -> i32 = driver.get(0x0150_e828)?;
            good(begin(), "NvAPI_Initialize")?;
            Ok(driver)
        }
    }

    /// Function `id`.
    ///
    /// # Safety
    /// `F` is the type of a pointer to it.
    unsafe fn get<F: Copy>(&self, id: u32) -> Result<F, Refused> {
        const { assert!(size_of::<F>() == size_of::<*const c_void>()) };
        // SAFETY: the driver's question for its own functions, and the caller's word for the type.
        unsafe {
            let at = (self.0)(id);
            if at.is_null() { Err(format!("the driver has no function {id:#010x}").into()) } else { Ok(std::mem::transmute_copy(&at)) }
        }
    }
}

fn good(answer: i32, what: &str) -> Result<(), Refused> {
    if answer == 0 { Ok(()) } else { Err(Refused(format!("{what}: {answer}"), answer)) }
}

/// The driver, and the first of its cards. (One of the driver's is a place in memory.)
fn first_card() -> Option<(&'static Driver, Handle)> {
    static CARD: OnceLock<Option<(Driver, usize)>> = OnceLock::new();
    let card = || -> Result<(Driver, usize), Refused> {
        let driver = Driver::load()?;
        let (mut all, mut n) = ([std::ptr::null_mut(); 64], 0);
        // SAFETY: the driver's function as its header has it, with room for as many cards as there can be.
        unsafe {
            let cards: unsafe extern "C" fn(*mut [Handle; 64], *mut u32) -> i32 = driver.get(0xe5ac_921f)?;
            good(cards(&mut all, &mut n), "NvAPI_EnumPhysicalGPUs")?;
        }
        if n == 0 { Err("no card of NVIDIA's".into()) } else { Ok((driver, all[0] as usize)) }
    };
    CARD.get_or_init(|| card().ok()).as_ref().map(|(driver, card)| (driver, *card as Handle))
}

/// How busy the card was in the last moments, in percent: with everything that draws, not only the game.
pub(super) fn busy() -> Option<f32> {
    #[repr(C)]
    struct States {
        version: u32,
        flags: u32,
        /// For the card's parts, the one that draws first: whether there is a number, and the number.
        parts: [[u32; 2]; 8],
    }
    let (driver, card) = first_card()?;
    let mut states = States { version: size_of::<States>() as u32 | 1 << 16, flags: 0, parts: [[0; 2]; 8] };
    // SAFETY: the driver's function as its header has it (`NvAPI_GPU_GetDynamicPstatesInfoEx`); the structure says its size.
    let answer = unsafe { driver.get::<unsafe extern "C" fn(Handle, *mut States) -> i32>(0x60de_d2ed).ok()?(card, &mut states) };
    (answer == 0 && states.parts[0][0] & 1 != 0).then_some(states.parts[0][1] as f32)
}

/// How warm the card is, in degrees Celsius.
pub(super) fn warm() -> Option<i32> {
    #[repr(C)]
    struct Sensors {
        version: u32,
        count: u32,
        /// Who measures, the least and the most it can say, what it says, and of what.
        each: [[i32; 5]; 3],
    }
    const ALL: u32 = 15;
    /// Of the card's chip.
    const CHIP: i32 = 1;
    let (driver, card) = first_card()?;
    let mut sensors = Sensors { version: size_of::<Sensors>() as u32 | 2 << 16, count: 0, each: [[0; 5]; 3] };
    // SAFETY: the driver's function as its header has it (`NvAPI_GPU_GetThermalSettings`); the structure says its size.
    let answer = unsafe { driver.get::<unsafe extern "C" fn(Handle, u32, *mut Sensors) -> i32>(0xe364_0a56).ok()?(card, ALL, &mut sensors) };
    let chip = sensors.each.iter().take(sensors.count as usize).find(|s| s[4] == CHIP);
    chip.filter(|_| answer == 0).map(|s| s[3]).filter(|c| (1..=125).contains(c))
}

/// What Reflex is told, as NVIDIA's header has it.
#[repr(C)]
struct Sleep {
    version: u32,
    low_latency: u8,
    boost: u8,
    interval_us: u32,
    markers: u8,
    least_queue: u8,
    reserved: [u8; 30],
}

const _: () = assert!(size_of::<Sleep>() == 44);

/// Tells the driver of Reflex, which is on, once more: this time with its option that keeps the least work in front of the card and none of it too
/// little (`bUseMinQueueTime`), which Streamline has no word for. The driver's own word is what counts last, so it says the shortest frame again too
/// (`interval_us`; 0: any). (From larp-more-better 0.9.1, `reflex.rs`.)
pub(crate) fn least_queue(device: &windows::Win32::Graphics::Direct3D12::ID3D12Device, boost: bool, interval_us: u32) -> Result<(), String> {
    type Set = unsafe extern "C" fn(Handle, *mut Sleep) -> i32;
    static SET: OnceLock<Result<Set, String>> = OnceLock::new();
    // SAFETY: the driver's function by its number, as its header has it.
    let set = SET.get_or_init(|| Driver::load().and_then(|driver| unsafe { driver.get(0xac1c_a9e0) }).map_err(|Refused(why, _)| why)).clone()?;
    let tells = |least_queue| {
        let mut sleep =
            Sleep { version: size_of::<Sleep>() as u32 | 1 << 16, low_latency: 1, boost: boost.into(), interval_us, markers: 0, least_queue, reserved: [0; 30] };
        // SAFETY: a live device; the structure says its size and lives for the call.
        unsafe { set(windows::core::Interface::as_raw(device), &mut sleep) }
    };
    match tells(1) {
        0 => Ok(()),
        no => Err(format!("the driver says {no}, and {} without it", tells(0))),
    }
}

/// Sees to it that this program's profile has as much. The value there was, and the one there is now.
fn set(enough: u32) -> Result<(u32, u32), Refused> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut whole = path.to_str().and_then(text).ok_or("the program's path is too long for the driver")?;
    let name = path.file_name().and_then(|n| n.to_str()).and_then(text).ok_or("the program's name is too long for the driver")?;
    let driver = Driver::load()?;
    // SAFETY: the driver's functions as its header has them; every pointer is to a value of ours that lives through the call.
    unsafe {
        let open: unsafe extern "C" fn(*mut Handle) -> i32 = driver.get(0x0694_d52e)?;
        let close: unsafe extern "C" fn(Handle) -> i32 = driver.get(0xdad9_cff8)?;
        let mut all: Handle = std::ptr::null_mut();
        good(open(&mut all), "NvAPI_DRS_CreateSession")?;
        let done = in_session(&driver, all, &mut whole, name, enough);
        close(all);
        done
    }
}

/// # Safety
/// `all` is an open session.
unsafe fn in_session(driver: &Driver, all: Handle, whole: &mut Text, name: Text, enough: u32) -> Result<(u32, u32), Refused> {
    // SAFETY: as in `set`.
    unsafe {
        let load: unsafe extern "C" fn(Handle) -> i32 = driver.get(0x375d_bd6b)?;
        let save: unsafe extern "C" fn(Handle) -> i32 = driver.get(0xfcbc_7e14)?;
        let find: unsafe extern "C" fn(Handle, *mut u16, *mut Handle, *mut Program) -> i32 = driver.get(0xeee5_66b2)?;
        let by_name: unsafe extern "C" fn(Handle, *mut u16, *mut Handle) -> i32 = driver.get(0x7e4a_9a0b)?;
        let new_profile: unsafe extern "C" fn(Handle, *mut Profile, *mut Handle) -> i32 = driver.get(0xcc17_6068)?;
        let new_program: unsafe extern "C" fn(Handle, Handle, *mut Program) -> i32 = driver.get(0x4347_a9de)?;
        let read: unsafe extern "C" fn(Handle, Handle, u32, *mut Setting) -> i32 = driver.get(0x73bf_8338)?;
        let write: unsafe extern "C" fn(Handle, Handle, *mut Setting) -> i32 = driver.get(0x577d_d202)?;
        good(load(all), "NvAPI_DRS_LoadSettings")?;
        let mut profile: Handle = std::ptr::null_mut();
        let found = find(all, whole.as_mut_ptr(), &mut profile, &mut *empty::<Program>());
        let new = found == NO_SUCH_PROGRAM;
        if new {
            let mut ours = text(PROFILE).ok_or("a name")?;
            let there = by_name(all, ours.as_mut_ptr(), &mut profile);
            if there == NO_SUCH_PROFILE {
                let mut made = empty::<Profile>();
                made.name = ours;
                good(new_profile(all, &mut *made, &mut profile), "NvAPI_DRS_CreateProfile")?;
            } else {
                good(there, "NvAPI_DRS_FindProfileByName")?;
            }
            let mut program = empty::<Program>();
            program.name = name;
            good(new_program(all, profile, &mut *program), "NvAPI_DRS_CreateApplication")?;
        } else {
            good(found, "NvAPI_DRS_FindApplicationByName")?;
        }
        let mut setting = empty::<Setting>();
        let before = match read(all, profile, SETTING, &mut *setting) {
            NO_SUCH_SETTING => 0,
            answer => {
                good(answer, "NvAPI_DRS_GetSetting")?;
                setting.value[0]
            }
        };
        let now = before.max(enough);
        if now != before {
            let mut setting = empty::<Setting>();
            (setting.id, setting.value[0]) = (SETTING, now);
            good(write(all, profile, &mut *setting), "NvAPI_DRS_SetSetting")?;
        }
        if new || now != before {
            good(save(all), "NvAPI_DRS_SaveSettings")?;
        }
        Ok((before, now))
    }
}

/// Before the device is made: the setting is there from here on. If it cannot be, the game runs all the same, and the log says what to do. (Test
/// programs leave the driver's settings alone.)
pub(super) fn ask_for_room(card: u64) {
    if cfg!(test) {
        return;
    }
    let enough = enough(card);
    let there = set(enough);
    if let Ok((before, _)) = &there {
        crate::session::room_for_programs(*before);
    }
    match there {
        Ok((before, now)) if before == now => tracing::info!("PC renderer: the driver keeps {} MiB for this program's programs", now >> 20),
        Ok((before, now)) => {
            tracing::info!("PC renderer: the driver is to keep {} MiB for this program's programs ({} MiB before); from the next start on for certain", now >> 20, before >> 20);
        }
        Err(Refused(why, ADMINISTRATORS_ONLY)) => tracing::warn!(
            "PC renderer: the driver should keep more room for this program's programs, and only an administrator may say so ({why}): start it as administrator once, or put \
             {enough:#010x} into setting {SETTING:#010x} of its profile"
        ),
        Err(Refused(why, _)) => tracing::warn!("PC renderer: the driver could not be asked to keep more room for this program's programs: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drivers_structures_say_their_size_and_names_end() {
        assert_eq!((empty::<Profile>().version, empty::<Program>().version, empty::<Setting>().version), (0x1_1014, 0x1_3008, 0x1_3020));
        assert_eq!(text("ab").unwrap()[..3], [97, 98, 0]);
        assert_eq!(text(&"x".repeat(2047)).unwrap()[2045..], [120, 120, 0]);
        assert!(text(&"x".repeat(2048)).is_none());
    }

    #[test]
    fn a_large_card_has_more_room() {
        assert_eq!([0, 8 << 30, 10 << 30].map(enough), [1 << 30; 3]);
        assert_eq!([12 << 30, (24 << 30) - (1 << 28)].map(enough), [0x8000_0000; 2]);
    }
}
