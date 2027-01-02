//! The moving parts of vehicles and objects: what is small in the picture, far or out of sight takes turns.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use super::distant::FAR_AWAY;
use super::{Call, Code, camera, distance_squared, function, known, owner, periods, place, pool, rate_of, read, scaled, step, view, viewed, zoom};

/// Parts of the picture's height.
const SMALL: f32 = 0.05;
const FAINT_SIZE: f32 = 0.02;
/// Metres.
const FAINT_RADIUS: f32 = 10.0;
const NEAR_OBJECT: f32 = 20.0;
const NEAR_VEHICLE: f32 = 25.0;
const FAR_HERTZ: f32 = 20.0;
const FARTHER_HERTZ: f32 = 8.0;
const FAINT_HERTZ: f32 = 15.0;
/// The views that count for that.
const CAMERAS: u32 = 0b1001;

const VEHICLES: usize = 0x99A_AD80;
const OBJECTS: usize = 0x99A_AF30;
const VEHICLE_PASS: usize = 0x3A_D8B0;
const OBJECT_PASS: usize = 0x3A_D9B0;
const PINNED: usize = 0x4ED_A390;

#[repr(C, align(16))]
struct Centre([f32; 4]);

struct Look {
    camera: *const u8,
    zoom: f32,
    view: f32,
    step: f32,
    every: u32,
    far: f32,
    farther: f32,
    faint: f32,
}

static FRAMES: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];

impl Look {
    /// `game`: the step in the game's own time.
    fn of(camera: *const u8, step: f32, game: f32, view: f32) -> Option<Look> {
        if step <= 0.0 || !(1.0..179.0).contains(&view) {
            return None;
        }
        let every = |hertz: f32| (1.0 / (step * hertz)).round() * game;
        Some(Look {
            camera,
            zoom: zoom(view),
            view,
            step: game,
            every: u32::from(periods(step)[0]),
            far: every(FAR_HERTZ),
            farther: every(FARTHER_HERTZ),
            faint: every(FAINT_HERTZ),
        })
    }

    /// # Safety
    /// The program at [`super::base`] runs.
    unsafe fn now() -> Option<Look> {
        let step = step();
        // SAFETY: by contract.
        unsafe { Look::of(camera(), step, scaled(step), view()) }
    }

    fn waits(&self, turn: u32, waited: f32) -> bool {
        !turn.is_multiple_of(self.every) && waited < (self.every as f32 + 1.25) * self.step
    }

    /// Not yet as long as this.
    fn before(&self, waited: f32, long: f32) -> bool {
        waited < long - self.step * 0.5
    }

    /// Of the picture's.
    fn height(&self, radius: f32, apart: f32) -> f32 {
        (2.0 * radius / apart).to_degrees() / self.view
    }
}

/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn radius(entity: *const u8) -> f32 {
    // SAFETY: by contract; one of its own functions.
    unsafe {
        let radius: unsafe extern "system" fn(*const u8, *mut Centre) -> f32 = read(read(entity, 0), 0x218);
        radius(entity, &mut Centre([0.0; 4])).max(0.0)
    }
}

/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn small(look: &Look, entity: *const u8) -> bool {
    // SAFETY: by contract.
    unsafe {
        let apart = distance_squared(entity, look.camera).sqrt();
        apart > NEAR_OBJECT * look.zoom && look.height(radius(entity), apart) < SMALL
    }
}

/// # Safety
/// `entity` is a thing of the engine's.
unsafe fn faint(look: &Look, entity: *const u8) -> bool {
    // SAFETY: by contract.
    unsafe {
        let apart = distance_squared(entity, look.camera).sqrt();
        apart > NEAR_OBJECT * look.zoom && {
            let radius = radius(entity);
            radius < FAINT_RADIUS && (look.height(radius, apart) < FAINT_SIZE || !viewed(entity, CAMERAS))
        }
    }
}

unsafe extern "system" fn vehicles() {
    let frame = FRAMES[0].fetch_add(1, Relaxed);
    // SAFETY: called as the engine's own.
    unsafe {
        function::<unsafe extern "system" fn()>(VEHICLE_PASS)();
        let Some(look) = Look::now() else { return };
        pool::each(VEHICLES, |slot, vehicle| {
            let entity = owner(vehicle);
            let director: *const u8 = read(vehicle, 0x30);
            if entity.is_null() || director.is_null() {
                return;
            }
            let rate = rate_of(director);
            if rate.is_null() {
                return;
            }
            let forced = read::<u8>(rate, 0x119) & 0x18 != 0;
            if forced || read::<u8>(rate, 0x116) != 0 || read::<u8>(rate, 0x11A) & 8 == 0 {
                return;
            }
            let waited = read::<f32>(rate, 0x10C);
            let beyond = |metres: f32| distance_squared(entity, look.camera) > (metres * look.zoom) * (metres * look.zoom);
            let wait = if read::<u8>(rate, 0x114) > 1 {
                look.before(waited, look.far) || look.before(waited, look.farther) && beyond(FAR_AWAY)
            } else {
                look.waits(frame.wrapping_add(slot), waited) && beyond(NEAR_VEHICLE)
            };
            if !wait {
                return;
            }
            let pinned = function::<unsafe extern "system" fn(u32) -> *const u8>(PINNED)(read(entity, 0x9C));
            if pinned.is_null() || read::<u32>(pinned, 0x24) == 0 {
                rate.add(0x116).write(1);
            }
        });
    }
}

unsafe extern "system" fn objects() {
    let frame = FRAMES[1].fetch_add(1, Relaxed);
    // SAFETY: called as the engine's own.
    unsafe {
        function::<unsafe extern "system" fn()>(OBJECT_PASS)();
        let Some(look) = Look::now() else { return };
        pool::each(OBJECTS, |slot, object| {
            let entity = owner(object);
            if entity.is_null() || read::<*const u8>(object, 0x30).is_null() {
                return;
            }
            let flags = read::<u8>(object, 0x1DA);
            if flags & 1 != 0 || flags & 2 == 0 || read::<u8>(object, 0x1D9) != 0 {
                return;
            }
            let waited = read::<f32>(object, 0x1D4);
            let wait = if read::<u8>(object, 0x1D8) > 1 {
                look.before(waited, look.far)
            } else {
                look.waits(frame.wrapping_add(slot), waited) && small(&look, entity)
            };
            if wait || look.before(waited, look.faint) && faint(&look, entity) {
                object.add(0x1D9).write(1);
            }
        });
    }
}

pub(super) unsafe fn install(all: &mut Vec<(&'static str, bool)>) -> Result<(), String> {
    const WHAT: &str = "parts of vehicles and objects";
    let code = [
        Code(0x10A_C500, 0x10A_C9E7, "d230a080de39253e63de6532bab9b8ebf8b68d735335a03c63f1f10b1bdb6c76"),
        Code(0x111_3390, 0x111_3931, "d7985feb4b042b90a9262d723f6d70906abe84a2d5bdcae0c8e8cca96cfc9391"),
        Code(0x3D1_5BC0, 0x3D1_5EA4, "701edd2bf93b21ca820d28ce28a9eaf58e1b0534ced78fcbd39efdd25067097d"),
        Code(0x3AE_2100, 0x3AE_21BE, "3a782dea38146bdcc716947db29d5d64259335bc5b79d882cfbfeef911b4ce90"),
        Code(0x4F2_B0E0, 0x4F2_B108, "0931422d6b9f09d049373fe8e4e6cfa1a709e1ee2ec6af0dd9a76892c15c9ca0"),
        Code(0x53D_3CD0, 0x53D_3CD9, "5a3c06e3b463f7655f7562e2fdf18c37ab396c467e94b7c45ebd6fd80ffc6ec6"),
        Code(PINNED, 0x4ED_A3F5, "f8a4238d592edcc798a054f67caaf713cafbe3e866defca44b9e58bd58219e6a"),
    ];
    let calls = [
        Call { at: 0x3A_D8A4, to: VEHICLE_PASS, with: vehicles as *const () as usize },
        Call { at: 0x3A_D9A4, to: OBJECT_PASS, with: objects as *const () as usize },
    ];
    // SAFETY: the caller's.
    all.push((WHAT, unsafe { known(WHAT, &code) && place(WHAT, &calls)? }));
    Ok(())
}
