//! Programs of the engine's that people wrote anew for the card (`shaders/native/`), in the place of the finished ones of `render.pack`. They give the same
//! picture with less work.
//!
//! All are Tequila's (recompdev and its contributors, up to 1.1.0, `shaders/native`, GPL-3.0-or-later), and so is the way they are let in: each says with a digest
//! what the finished program it was written against reads. Where the player's pack has another, the pack's own runs. Of Tequila's programs those are here
//! that read what this pack's read, from the same places; `shaders/native/README.md` says how they are made.
//!
//! The light of the lamps (`48e74d16cbfa45e3`) is Tequila 1.0.0's with its views at registers, by Mandy (b6400f46), for this pack has them there too.
//!
//! On NVIDIA's cards alone: nobody tried them on another here. `LARP_PC_NATIVE=0` leaves all of them out, hashes with commas those.
use std::collections::HashSet;
use std::sync::{LazyLock, OnceLock};

use larp_shader::emit;

use super::desc::Stage;

const SWITCH: &str = "LARP_PC_NATIVE";
/// The signature at the end of what a program reads. It is another for each program and each make of a pack.
const SIGNATURE: usize = 32;

/// One of them: the engine's program it stands for, what that one reads ([`reads`]), and the code.
struct Native {
    hash: u64,
    stage: Stage,
    reads: u64,
    code: &'static [u8],
}

include!("native_list.rs");

/// What a program reads, without the signature.
pub(super) fn unsigned(bindings: &[u8]) -> &[u8] {
    &bindings[..bindings.len().saturating_sub(SIGNATURE)]
}

/// Names what a finished program reads: the first eight bytes of the BLAKE3 of its binding data, the maker's signature left out.
fn reads(bindings: &[u8]) -> u64 {
    u64::from_be_bytes(*blake3::hash(unsigned(bindings)).as_bytes().first_chunk().expect("32 bytes"))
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

/// Whether the switch leaves this one out.
pub(super) fn is_left_out(hash: u64) -> bool {
    left_out().is_none_or(|l| l.contains(&hash))
}

/// The mesh programs among them, for those that are the same under another hash ([`super::pack`]).
pub(super) fn meshes() -> impl Iterator<Item = u64> {
    ALL.iter().filter(|n| n.stage == Stage::Mesh).map(|n| n.hash)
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
        all.update(b"mesh twins");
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
    fn they_stand_in_order_and_pixel_programs_have_both_forms() {
        assert!(ALL.windows(2).all(|n| (n[0].hash, n[0].stage) < (n[1].hash, n[1].stage)));
        let has = |stage| ALL.iter().filter(|n| n.stage == stage).map(|n| n.hash).collect::<Vec<_>>();
        // (Of the lamps' light, one draw over the whole picture, the form that fades stays the pack's.)
        assert_eq!(has(Stage::Pixel).into_iter().filter(|h| *h != 0x48e7_4d16_cbfa_45e3).collect::<Vec<_>>(), has(Stage::Quad));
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
            fits(n.stage, n.code, theirs, bindings, &what);
        }
    }

    /// The code hands on and takes the same values as the pack's, reads nothing else, and goes through what is done to finished programs.
    fn fits(stage: Stage, code: &[u8], theirs: &[u8], bindings: &[u8], what: &str) {
        let read = Bindings::read(bindings).unwrap();
        let used = |of| super::super::fidelity::written::used(of).unwrap();
        let known = used(theirs);
        for u in used(code) {
            // (The views all programs share are bound together, and what it declares is there whether or not the pack's program came to use it.)
            let shared = (FIRST_SYSTEM..=255).any(|t| u.names('t', 1, t.into())) && read.system;
            let view = read.srvs.iter().any(|v| u.names('t', 2, v.0.into())) || read.uavs.iter().any(|v| u.names('u', 2, v.0.into()));
            let sampler = (0..read.static_samplers.len() as u32).any(|n| u.names('s', 0, n));
            let words = u.names('b', 0, 0) && read.word_count() > 0;
            let taken = read.cbvs.iter().any(|c| u.names('b', 1, c.register.into())) || read.raw_srvs.iter().any(|b| u.names('t', 1, b.register.into()));
            assert!(words || taken || shared || view || sampler || known.iter().any(|k| k.covers(&u)), "{what} reads {u:?}, the pack's {known:?}");
        }
        match stage {
            Stage::Pixel | Stage::Quad => {
                let (mine, packs) = (values::taken(code).unwrap(), values::taken(theirs).unwrap());
                assert_eq!(format!("{mine:?}"), format!("{packs:?}"), "{what}");
            }
            Stage::Mesh => assert_eq!(format!("{:?}", values::handed_on(code).unwrap()), format!("{:?}", values::handed_on(theirs).unwrap()), "{what}"),
            _ => return,
        }
        if rows::concern(&read) {
            assert_eq!(rows::steady(code, &read).1, Ok(()), "{what}");
        }
    }

    #[test]
    #[ignore = "looks at a folder of programs: which could stand in for the pack's"]
    fn which_of_these_fit() {
        let pack = Pack::open(&real()).unwrap();
        let mut files: Vec<_> = std::fs::read_dir(std::env::var("RUM_MADE").unwrap()).unwrap().map(|f| f.unwrap().path()).collect();
        files.sort();
        for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "dxil")) {
            let name = f.file_stem().unwrap().to_str().unwrap();
            let (hash, stage) = name.split_once('.').unwrap();
            let stage = match stage { "compute" => Stage::Compute, "mesh" => Stage::Mesh, "quad-mask-pixel" => Stage::Quad, "pixel" => Stage::Pixel, _ => continue };
            let Some((theirs, bindings)) = pack.in_file(u64::from_str_radix(hash, 16).unwrap(), stage) else {
                println!("FIT {name} - not in the pack");
                continue;
            };
            let code = std::fs::read(f).unwrap();
            let why = std::panic::catch_unwind(|| fits(stage, &code, theirs, bindings, name)).err();
            let why = why.map(|w| w.downcast_ref::<String>().map_or("?", |s| s.as_str()).replace('\n', " ").chars().take(300).collect::<String>());
            println!("FIT {name} {:016x} {:016x} {}", reads(bindings), u64::from_be_bytes(*blake3::hash(bindings).as_bytes().first_chunk().unwrap()), why.as_deref().unwrap_or("ok"));
        }
    }

    /// (What stands in for one mesh program does for all that are the same.)
    #[test]
    fn a_mesh_program_stands_in_for_its_twins() {
        let Ok(pack) = Pack::open(&real()) else { return };
        let of: std::collections::HashMap<Vec<u8>, &[u8]> = ALL.iter().filter(|n| n.stage == Stage::Mesh).map(|n| {
            let (code, bindings) = pack.in_file(n.hash, n.stage).unwrap();
            ([unsigned(bindings), code].concat(), n.code)
        }).collect();
        let mut stood = 0;
        for (hash, stage) in pack.programs().filter(|p| p.1 == Stage::Mesh) {
            let (code, bindings) = pack.in_file(hash, stage).unwrap();
            if let Some(ours) = of.get(&[unsigned(bindings), code].concat()) {
                stood += 1;
                assert_eq!(pack.finished(hash, stage).unwrap().code[..] == **ours, emit::host_nvidia(), "{hash:016x}");
            }
        }
        println!("{} mesh programs stand in for {stood}", meshes().count());
        assert!(stood >= meshes().count());
    }

    #[test]
    #[ignore = "writes what the pack's program reads"]
    fn write_what_one_reads() {
        let pack = Pack::open(&real()).unwrap();
        for h in std::env::var("RUM_READS").unwrap().split(',') {
            let (hash, stage) = h.split_once('.').unwrap();
            let hash = u64::from_str_radix(hash, 16).unwrap();
            let stage = match stage { "compute" => Stage::Compute, "mesh" => Stage::Mesh, "quad" => Stage::Quad, _ => Stage::Pixel };
            match pack.in_file(hash, stage) {
                Some((code, b)) => println!("READS {h} {:016x} code {} {:?}", reads(b), code.len(), Bindings::read(b).unwrap()),
                None => println!("READS {h} none"),
            }
        }
    }
}
