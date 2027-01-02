//! Seven loops of the engine's jobs in fewer cycles, with the same results. From Tequila 1.1.0 (`native/crates/tequila-pc/src/engine/tick_*.rs`,
//! github.com/recompdev/tequila at 156812b6, GPL-3.0-or-later), by thefrizzynero. Each compares the code it replaces and leaves it alone where that
//! differs, and each has a switch of its own (`LARP_TICK_…=0`).
use super::change;

mod cscene_b;
mod image;
mod patch_pair;
#[cfg(test)]
pub(super) mod program_tests;
mod t2628;
mod t4da0;
mod t4dcd;
mod t63cd0;
mod t96f50;
mod title_code;
mod world;

/// On, unless the switch says no.
fn enabled(name: &str) -> bool {
    std::env::var_os(name).is_none() || larp_core::switch::on(name)
}

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub unsafe fn install(base: usize) -> Result<(), String> {
    use crate::title::BUILD;
    // SAFETY: by contract.
    unsafe {
        cscene_b::install(base)?;
        t96f50::install(BUILD, base);
        t2628::install(BUILD, base)?;
        t63cd0::install(base);
        world::install(base);
    }
    t4dcd::install(base);
    t4da0::install(base);
    Ok(())
}
