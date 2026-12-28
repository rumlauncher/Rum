//! Programs of the engine's that people wrote anew for the card (`shaders/native/`), in the place of the finished ones of `render.pack`. They give the same
//! picture with less work.
//!
//! All are Tequila's (recompdev and its contributors, 0.8.0, `shaders/native`, GPL-3.0-or-later), and so is the way they are let in: each says with a digest
//! what the finished program it was written against reads. Where the player's pack has another, the pack's own runs. Of Tequila's programs those are here
//! that read what this pack's read, from the same places; `shaders/native/README.md` says how they are made.
//!
//! On NVIDIA's cards alone: nobody tried them on another here. `LARP_PC_NATIVE=0` leaves all of them out, hashes with commas those.
use std::collections::HashSet;
use std::sync::{LazyLock, OnceLock};

use larp_shader::emit;

use super::desc::Stage;

const SWITCH: &str = "LARP_PC_NATIVE";
/// The signature of the tool that made a pack, at the end of what a program reads. It is another for each make.
const SIGNATURE: usize = 32;

/// One of them: the engine's program it stands for, what that one reads ([`reads`]), and the code.
struct Native {
    hash: u64,
    stage: Stage,
    reads: u64,
    code: &'static [u8],
}

include!("native_list.rs");

/// Names what a finished program reads: the first eight bytes of the BLAKE3 of its binding data, the maker's signature left out.
fn reads(bindings: &[u8]) -> u64 {
    let data = &bindings[..bindings.len().saturating_sub(SIGNATURE)];
    u64::from_be_bytes(*blake3::hash(data).as_bytes().first_chunk().expect("32 bytes"))
}

/// Which the switch leaves out: all (none), or these.
fn left_out() -> Option<&'static HashSet<u64>> {
    static LEFT: LazyLock<Option<HashSet<u64>>> = LazyLock::new(|| super::fidelity::left_out(std::env::var(SWITCH).ok().as_deref()));
    LEFT.as_ref()
}

/// The code that runs in the place of the pack's program `hash` of `stage`, whose binding data this is.
pub(super) fn program(hash: u64, stage: Stage, bindings: &[u8]) -> Option<&'static [u8]> {
    if !emit::host_nvidia() || left_out()?.contains(&hash) {
        return None;
    }
    of(hash, stage, bindings)
}

fn of(hash: u64, stage: Stage, bindings: &[u8]) -> Option<&'static [u8]> {
    let i = ALL.binary_search_by_key(&(hash, stage), |n| (n.hash, n.stage)).ok()?;
    (ALL[i].reads == reads(bindings)).then_some(ALL[i].code)
}

/// Names these programs and the switch. When it is another, a pipeline that was finished may not be any more.
pub(super) fn state() -> [u8; 32] {
    static STATE: OnceLock<[u8; 32]> = OnceLock::new();
    *STATE.get_or_init(|| {
        let mut all = blake3::Hasher::new();
        ALL.iter().for_each(|n| drop(all.update(&n.hash.to_le_bytes()).update(n.code)));
        *all.update(std::env::var(SWITCH).unwrap_or_default().as_bytes()).finalize().as_bytes()
    })
}

#[cfg(test)]
mod tests {
    use super::super::bindings::{Bindings, FIRST_SYSTEM};
    use super::super::pack::tests::real;
    use super::super::pack::Pack;
    use super::super::{rows, values};
    use super::*;

    #[test]
    fn they_stand_in_order_and_every_pixel_program_has_both_forms() {
        assert!(ALL.windows(2).all(|n| (n[0].hash, n[0].stage) < (n[1].hash, n[1].stage)));
        let has = |stage| ALL.iter().filter(|n| n.stage == stage).map(|n| n.hash).collect::<Vec<_>>();
        assert_eq!(has(Stage::Pixel), has(Stage::Quad));
        assert!(ALL.iter().all(|n| n.code.starts_with(b"DXBC") && n.code[4..20].iter().any(|&b| b != 0)), "signed");
    }

    #[test]
    fn one_that_reads_something_else_stays_the_packs() {
        assert!(of(ALL[0].hash, ALL[0].stage, &[7; 64]).is_none() && of(1, Stage::Compute, &[]).is_none());
    }

    /// With the pack of this PC: each is let in, hands on and takes the same values as the pack's, and goes through what is done to finished programs.
    #[test]
    fn each_fits_where_the_packs_stood() {
        let Ok(pack) = Pack::open(&real()) else { return };
        for n in ALL {
            let (theirs, bindings) = pack.in_file(n.hash, n.stage).expect("the pack has it");
            let what = format!("{:016x} {:?}", n.hash, n.stage);
            assert_eq!(of(n.hash, n.stage, bindings), Some(n.code), "{what}");
            let read = Bindings::read(bindings).unwrap();
            let used = |code| super::super::fidelity::written::used(code).unwrap();
            let known = used(theirs);
            for u in used(n.code) {
                // (The views all programs share are bound together, and what it declares is there whether or not the pack's program came to use it.)
                let shared = (FIRST_SYSTEM..=255).any(|t| u.names('t', 1, t.into())) && read.system;
                let view = read.srvs.iter().any(|v| u.names('t', 2, v.0.into())) || read.uavs.iter().any(|v| u.names('u', 2, v.0.into()));
                let sampler = (0..read.static_samplers.len() as u32).any(|n| u.names('s', 0, n));
                let words = u.names('b', 0, 0) && read.word_count() > 0;
                let taken = read.cbvs.iter().any(|c| u.names('b', 1, c.register.into())) || read.raw_srvs.iter().any(|b| u.names('t', 1, b.register.into()));
                assert!(words || taken || shared || view || sampler || known.iter().any(|k| k.covers(&u)), "{what} reads {u:?}, the pack's {known:?}");
            }
            match n.stage {
                Stage::Pixel | Stage::Quad => {
                    let (mine, packs) = (values::taken(n.code).unwrap(), values::taken(theirs).unwrap());
                    assert_eq!(format!("{mine:?}"), format!("{packs:?}"), "{what}");
                }
                Stage::Mesh => assert_eq!(format!("{:?}", values::handed_on(n.code).unwrap()), format!("{:?}", values::handed_on(theirs).unwrap()), "{what}"),
                _ => continue,
            }
            if rows::concern(&read) {
                assert_eq!(rows::steady(n.code, &read).1, Ok(()), "{what}");
            }
        }
    }
}
