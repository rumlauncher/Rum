//! Native mods: every `.dll` and `.asi` in the `mods` folders beside
//! `START.cmd` and beside the program (and in `LARP_MODS_DIR`, when set) is
//! loaded before the title starts. Ported from LarpCity's `apps/larp/src/mods.rs` (the `mods\`
//! loader; its MFG Unlocker, `winmm.dll` and host-name parts are not part of
//! this port). `LARP_NO_MODS=1` turns it off.
//!
//! The `.asi` files beside a plugin host ([`ASI_HOSTS`], ViceHook) are left
//! to that host, which loads them itself once it has loaded; if it fails to
//! load, they are loaded here as without it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::vise::{self, off};

/// Plugin hosts that load the `.asi` files beside them themselves.
const ASI_HOSTS: &[&str] = &["vicehook.dll"];

/// What happened to one mod file in [`load_folders`].
#[derive(Debug, PartialEq, Eq)]
enum ModEvent {
    /// Loaded.
    Loaded(PathBuf),
    /// `LoadLibraryW` failed with this Windows error.
    Failed(PathBuf, u32),
    /// An `.asi` beside a plugin host that loaded: the host loads it. Loaded
    /// here as well, it would run twice, or fail with error 126 when it sorts
    /// before the host DLL it imports.
    LeftToHost { asi: PathBuf, host: PathBuf },
}

#[cfg(windows)]
fn load_library(path: &Path) -> Result<(), u32> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: a NUL-terminated UTF-16 path; the module stays loaded for the process.
    let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
    if handle.is_null() {
        // SAFETY: plain query of this thread's last error.
        Err(unsafe { GetLastError() })
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn load_library(_path: &Path) -> Result<(), u32> {
    Err(0)
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn file_stem(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Loads the mods of `folders` (each one's `.dll` and `.asi` files, the
/// folders in search order) with `load`, by file name within a folder, a file
/// name already seen in an earlier folder skipped, and tells `event` what
/// happened to each. In a folder with a plugin host, the `.asi` files wait
/// for the host's result: left to the host once it has loaded, else loaded
/// after it, as without a host.
fn load_folders(folders: Vec<Vec<PathBuf>>, mut load: impl FnMut(&Path) -> Result<(), u32>, mut event: impl FnMut(ModEvent)) {
    let lower = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase());
    let mut seen: HashSet<String> = HashSet::new();
    let mut load_one = |path: PathBuf, event: &mut dyn FnMut(ModEvent)| -> bool {
        match load(&path) {
            Ok(()) => {
                event(ModEvent::Loaded(path));
                true
            }
            Err(code) => {
                event(ModEvent::Failed(path, code));
                false
            }
        }
    };
    for mut files in folders {
        files.sort();
        let host = files
            .iter()
            .find(|p| lower(p).is_some_and(|n| ASI_HOSTS.contains(&n.as_str()) && !seen.contains(&n)))
            .cloned();
        let mut waiting: Vec<PathBuf> = Vec::new();
        let mut host_loaded = false;
        for path in files {
            let Some(name) = lower(&path) else { continue };
            if !seen.insert(name) {
                continue;
            }
            if host.is_some() && has_ext(&path, "asi") {
                waiting.push(path);
            } else if host.as_ref() == Some(&path) {
                host_loaded = load_one(path, &mut event);
            } else {
                load_one(path, &mut event);
            }
        }
        for asi in waiting {
            match &host {
                Some(host) if host_loaded => event(ModEvent::LeftToHost { asi, host: host.clone() }),
                _ => {
                    load_one(asi, &mut event);
                }
            }
        }
    }
}

/// The folders mods are read from, in order: `LARP_MODS_DIR` when set, then
/// `mods` beside `START.cmd`, then `mods` beside the executable.
fn mod_dirs() -> Vec<PathBuf> {
    let named = std::env::var_os("LARP_MODS_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut dirs = Vec::new();
    for dir in named.into_iter().chain(crate::switches::folders().into_iter().map(|folder| folder.join("mods"))) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// Loads the `.dll` and `.asi` mods ([`mod_dirs`], [`load_folders`]), unless
/// `LARP_NO_MODS=1`.
pub fn load_mods() {
    if std::env::var("LARP_ULTRAWIDE").is_ok_and(|v| v.trim() == "1") {
        tracing::warn!("mods: LARP_ULTRAWIDE=1 is nothing here: a picture wider than 16:9 is a setting (resolution = 3440x1440)");
    }
    if none_wanted() {
        tracing::info!("mods: off (LARP_NO_MODS=1)");
        return;
    }
    let folders: Vec<Vec<PathBuf>> = mod_dirs()
        .iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && (has_ext(p, "dll") || has_ext(p, "asi")))
                .collect()
        })
        .collect();
    load_folders(folders, load_library, |event| match event {
        ModEvent::Loaded(dll) => {
            let name = file_stem(&dll);
            tracing::info!(mod_name = %name, path = %dll.display(), "mod loaded");
                    }
        ModEvent::Failed(dll, code) => {
            let name = file_stem(&dll);
            tracing::warn!(mod_name = %name, path = %dll.display(), error = code, "mod failed to load");
        }
        ModEvent::LeftToHost { asi, host } => {
            let name = file_stem(&asi);
            tracing::info!(mod_name = %name, path = %asi.display(), host = %host.display(), "mod left to its plugin host");
        }
    });
    vise::start(&crate::switches::folders());
}

/// A mod of the menu's page, on or off. (Off, `.off` is behind its files' names, as the launcher has it.)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) name: String,
    /// Where its files are, without `.off`.
    files: Vec<PathBuf>,
    pub(crate) on: bool,
}

/// What several files make together, and what it is called.
const TOGETHER: [(&str, &[&str]); 1] = [("Multiplayer (FasterMP)", &["sixm.dll", "sixm_host.dll"])];

/// The mods in these folders, by name.
fn kept_in(dirs: &[PathBuf]) -> Vec<Kept> {
    let mut all: Vec<Kept> = Vec::new();
    for path in dirs.iter().filter_map(|dir| std::fs::read_dir(dir).ok()).flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        let on = !has_ext(&path, "off");
        let file = if on { path } else { path.with_extension("") };
        let its = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        // (Both there: the one that is on is the one that counts.)
        if !(has_ext(&file, "dll") || has_ext(&file, "asi")) || !on && file.exists() {
            continue;
        }
        let name = TOGETHER.iter().find(|(_, files)| files.iter().any(|f| f.eq_ignore_ascii_case(&its))).map_or_else(|| file_stem(&file), |(name, _)| (*name).to_owned());
        match all.iter_mut().find(|k| k.name == name && k.files[0].parent() == file.parent() && TOGETHER.iter().any(|(of, _)| *of == name)) {
            Some(k) => {
                k.on &= on;
                k.files.push(file);
            }
            None => all.push(Kept { name, files: vec![file], on }),
        }
    }
    all.sort_by_key(|k| k.name.to_lowercase());
    all
}

pub(crate) fn kept() -> Vec<Kept> {
    let mut all = kept_in(&mod_dirs());
    if let Some(core) = vise::core(&crate::switches::folders()) {
        let its = core.parent().map(vise::mods).unwrap_or_default();
        all.extend(std::iter::once(("VISE".to_owned(), core)).chain(its).map(|(name, file)| Kept { name, on: file.is_file(), files: vec![file] }));
    }
    all
}

/// On or off from the next start on. What a mod runs on goes on with it: ViceHook for Kerosene, VISE for its own.
fn turn_of(all: &[Kept], name: &str, on: bool) -> std::io::Result<()> {
    let of_vise = all.iter().any(|k| k.name == name && k.files.iter().any(|f| f.ends_with("on")));
    let host = |k: &Kept| on && (name.eq_ignore_ascii_case("kerosene") && k.name.eq_ignore_ascii_case("vicehook") || of_vise && k.name == "VISE");
    for file in all.iter().filter(|k| k.name == name || host(k)).flat_map(|k| &k.files) {
        // (Windows lets a library that is loaded have another name.)
        let (from, to) = if on { (off(file), file.clone()) } else { (file.clone(), off(file)) };
        if from.exists() {
            if to.exists() {
                return Err(std::io::Error::other(format!("{} is there already", to.display())));
            }
            std::fs::rename(from, to)?;
        }
    }
    Ok(())
}

pub(crate) fn turn(name: &str, on: bool) -> Result<(), String> {
    turn_of(&kept(), name, on).map_err(|e| e.to_string())
}

/// Whether `LARP_NO_MODS=1` keeps all of them out.
pub(crate) fn none_wanted() -> bool {
    std::env::var("LARP_NO_MODS").is_ok_and(|v| v.trim() == "1")
}

#[cfg(test)]
mod tests {
    use super::{Kept, ModEvent, kept_in, load_folders, turn_of};
    use std::path::PathBuf;

    #[test]
    fn mods_go_off_and_on_with_what_belongs_to_them() {
        let dir = std::env::temp_dir().join(format!("rum-mods-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for file in ["Kerosene.asi.off", "ViceHook.dll.off", "sixm.dll", "sixm_host.dll", "readme.txt"] {
            std::fs::write(dir.join(file), file).unwrap();
        }
        let dirs = [dir.clone()];
        let now = || kept_in(&dirs).into_iter().map(|Kept { name, on, .. }| (name, on)).collect::<Vec<_>>();
        let says = |menu, others, host| [("Kerosene".to_owned(), menu), ("Multiplayer (FasterMP)".to_owned(), others), ("ViceHook".to_owned(), host)];
        assert_eq!(now(), says(false, true, false));
        turn_of(&kept_in(&dirs), "Kerosene", true).unwrap();
        turn_of(&kept_in(&dirs), "Multiplayer (FasterMP)", false).unwrap();
        assert_eq!(now(), says(true, false, true));
        assert!(dir.join("sixm_host.dll.off").is_file() && dir.join("Kerosene.asi").is_file());
        // (The host stays for the others.)
        turn_of(&kept_in(&dirs), "Kerosene", false).unwrap();
        assert_eq!(now(), says(false, false, true));
        // One of that name is there already: neither is lost.
        std::fs::write(dir.join("ViceHook.dll.off"), "older").unwrap();
        assert!(turn_of(&kept_in(&dirs), "ViceHook", false).is_err() && dir.join("ViceHook.dll").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn run(folders: Vec<Vec<&str>>, fail: &[&str]) -> Vec<ModEvent> {
        let folders = folders.into_iter().map(|f| f.into_iter().map(PathBuf::from).collect()).collect();
        let mut events = Vec::new();
        load_folders(
            folders,
            |p| if fail.iter().any(|f| p.ends_with(f)) { Err(126) } else { Ok(()) },
            |e| events.push(e),
        );
        events
    }

    #[test]
    fn loads_dlls_and_asis_and_skips_duplicate_names() {
        let events = run(vec![vec!["a/menu.dll", "a/trainer.asi"], vec!["b/MENU.dll", "b/other.dll"]], &[]);
        assert_eq!(
            events,
            vec![
                ModEvent::Loaded("a/menu.dll".into()),
                ModEvent::Loaded("a/trainer.asi".into()),
                ModEvent::Loaded("b/other.dll".into()),
            ]
        );
    }

    #[test]
    fn asis_beside_vicehook_are_left_to_it_unless_it_fails() {
        let events = run(vec![vec!["m/x.asi", "m/ViceHook.dll"]], &[]);
        assert_eq!(
            events,
            vec![
                ModEvent::Loaded("m/ViceHook.dll".into()),
                ModEvent::LeftToHost { asi: "m/x.asi".into(), host: "m/ViceHook.dll".into() },
            ]
        );
        let events = run(vec![vec!["m/x.asi", "m/ViceHook.dll"]], &["ViceHook.dll"]);
        assert_eq!(
            events,
            vec![ModEvent::Failed("m/ViceHook.dll".into(), 126), ModEvent::Loaded("m/x.asi".into())]
        );
    }
}
