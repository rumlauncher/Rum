//! VISE (letilav0, MIT), a mod host with a folder of its own: `vise` beside `START.cmd`. Its core is loaded after the mods
//! folder's and told where that is, as its own script hooks do it (`adapters/kelvaroq`); it finds a ViceHook that runs
//! already and leaves that one's mods alone. Off, its core has `.off` behind its name.
//!
//! A mod made for VISE lies whole in `vise\rum-mods\<name>\files`, as its archive had it. On (the file `on` beside that), its
//! files are linked into VISE's own folders before VISE starts; off (`on.off`), the links are taken away again. What was
//! linked is in `vise\rum-mods\<name>.links`: the mod's version, then a line for each file: its path, and its size and time as
//! it was linked. What has changed since is the player's: it goes back to the mod's own files, and `changed.txt` there names it
//! for the launcher, which takes it along to a newer version.
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

const CORE: &str = "vise_core.dll";
const STORE: &str = "rum-mods";

pub(crate) fn off(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".off");
    name.into()
}

/// VISE's core, on or off; none if VISE is not there.
pub(crate) fn core(folders: &[PathBuf]) -> Option<PathBuf> {
    folders.iter().map(|folder| folder.join("vise").join(CORE)).find(|core| core.is_file() || off(core).is_file())
}

/// The mods made for it, by name, each with the file that says it is on.
pub(crate) fn mods(vise: &Path) -> Vec<(String, PathBuf)> {
    let all = std::fs::read_dir(vise.join(STORE)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("files").is_dir());
    let mut all: Vec<_> = all.filter_map(|p| Some((p.file_name()?.to_str()?.to_owned(), p.join("on")))).collect();
    all.sort();
    all
}

fn files_under(dir: &Path, from: &Path, all: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let (path, kind) = entry.and_then(|e| Ok((e.path(), e.file_type()?)))?;
        if kind.is_dir() {
            files_under(&path, from, all)?;
        } else if let Ok(rel) = path.strip_prefix(from) {
            all.push(rel.to_owned());
        }
    }
    Ok(())
}

/// A file's size and time, to tell whether somebody wrote to it.
fn stamp(path: &Path) -> Option<String> {
    let its = std::fs::metadata(path).ok()?;
    let time = its.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(format!("{} {}", its.len(), time.as_nanos()))
}

/// Takes a mod's links away. What was changed since they were made goes back to the mod's own files (`own`) first; if those are of
/// another version by now (`same`: they are not), only what is no program.
fn unlink(vise: &Path, links: &str, own: &Path, same: bool) {
    let inside = |rel: &str| !rel.is_empty() && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)));
    let program = |rel: &str| Path::new(rel).extension().is_some_and(|e| ["asi", "dll", "exe", "luau"].iter().any(|p| e.eq_ignore_ascii_case(p)));
    let mut changed: BTreeSet<String> = std::fs::read_to_string(own.join("changed.txt")).unwrap_or_default().lines().map(str::to_owned).collect();
    for (rel, was) in links.lines().skip(1).filter_map(|line| line.split_once('\t')).filter(|l| inside(l.0)) {
        let (link, its) = (vise.join(rel), own.join("files").join(rel));
        let now = stamp(&link);
        if now.is_some() && now.as_deref() != Some(was) && its.is_file() && (same || !program(rel)) {
            // (Written in place, the two are one file still.)
            if stamp(&its) != now && std::fs::copy(&link, &its).is_err() {
                continue;
            }
            changed.insert(rel.to_owned());
        }
        let _ = std::fs::remove_file(&link);
    }
    if !changed.is_empty() && own.is_dir() {
        let _ = std::fs::write(own.join("changed.txt"), changed.into_iter().collect::<Vec<_>>().join("\n"));
    }
}

/// Each mod's files into VISE's folders if it is on, out of them if it is not; what could not be done.
fn settle(vise: &Path) -> Vec<String> {
    let store = vise.join(STORE);
    let mut said = Vec::new();
    let now = mods(vise);
    let version = |on: &Path| std::fs::read_to_string(on.with_file_name("version.txt")).unwrap_or_default().trim().to_owned();
    let wanted = |name: &str| now.iter().find(|(its, on)| its == name && on.is_file()).map(|(_, on)| version(on));
    // Out first: a mod that is gone, off or another version by now.
    for record in std::fs::read_dir(&store).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "links")) {
        let name = record.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let links = std::fs::read_to_string(&record).unwrap_or_default();
        if wanted(&name).as_deref() != Some(links.lines().next().unwrap_or_default()) {
            let own = store.join(&name);
            unlink(vise, &links, &own, version(&own.join("on")) == links.lines().next().unwrap_or_default());
            let _ = std::fs::remove_file(&record);
        }
    }
    for (name, on) in now.iter().filter(|(_, on)| on.is_file()) {
        let record = store.join(format!("{name}.links"));
        if record.is_file() {
            continue;
        }
        let files = on.with_file_name("files");
        let mut all = Vec::new();
        if let Err(e) = files_under(&files, &files, &mut all) {
            said.push(format!("{name}: {e}"));
            continue;
        }
        let mut links = version(on);
        for rel in &all {
            let to = vise.join(rel);
            if to.exists() {
                said.push(format!("{name}: {} is there already and stays", rel.display()));
                continue;
            }
            let _ = to.parent().map(std::fs::create_dir_all);
            // (A drive without links gets a copy.)
            match std::fs::hard_link(files.join(rel), &to).or_else(|_| std::fs::copy(files.join(rel), &to).map(drop)) {
                Ok(()) => links += &format!("\n{}\t{}", rel.display(), stamp(&to).unwrap_or_default()),
                Err(e) => said.push(format!("{name}: {}: {e}", rel.display())),
            }
        }
        if let Err(e) = std::fs::write(&record, links) {
            said.push(format!("{name}: {e}"));
        }
    }
    said
}

/// Loads the core and starts it for its folder.
#[cfg(windows)]
fn begin(core: &Path, vise: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    let wide = |path: &Path| path.as_os_str().encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
    // SAFETY: NUL-terminated paths, a function of the signature VISE documents, called once; the library stays for good.
    unsafe {
        let library = LoadLibraryExW(wide(core).as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let start = GetProcAddress(library, c"vise_core_bootstrap".as_ptr().cast()).ok_or("it has no vise_core_bootstrap")?;
        let start: unsafe extern "C" fn(*const u16) -> i32 = std::mem::transmute(start);
        match start(wide(vise).as_ptr()) {
            1 => Ok(()),
            said => Err(format!("it did not start ({said})")),
        }
    }
}

#[cfg(not(windows))]
fn begin(_core: &Path, _vise: &Path) -> Result<(), String> {
    Err("Windows only".into())
}

/// Starts VISE with its mods, if it is there and on.
pub(crate) fn start(folders: &[PathBuf]) {
    let Some(core) = core(folders).filter(|core| core.is_file()) else { return };
    let Some(vise) = core.parent() else { return };
    let said = settle(vise);
    for line in said.iter().take(20) {
        tracing::warn!("vise: {line}");
    }
    match begin(&core, vise) {
        Ok(()) => tracing::info!(path = %core.display(), "vise: started; {} of its mods on, {} file(s) not as wanted", mods(vise).iter().filter(|m| m.1.is_file()).count(), said.len()),
        Err(why) => tracing::warn!(path = %core.display(), "vise: not started: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_is_linked_in_while_it_is_on_and_leaves_nothing_behind() {
        let root = std::env::temp_dir().join(format!("rum-vise-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let vise = root.join("bin").join("vise");
        let write = |at: &str, text: &str| {
            let at = vise.join(at);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        };
        let read = |at: &str| std::fs::read_to_string(vise.join(at)).ok();
        let folders = [root.clone(), root.join("bin")];
        assert_eq!(core(&folders), None);
        write("vise_core.dll.off", "core");
        assert_eq!(core(&folders), Some(vise.join(CORE)));
        write("scripts/lib/theirs.luau", "VISE's");
        write("rum-mods/Look/files/scripts/look.luau", "one");
        write("rum-mods/Look/files/scripts/lib/theirs.luau", "the mod's");
        write("rum-mods/Look/files/plugins/look.ini", "bright=1");
        write("rum-mods/Look/version.txt", "1.0\n");
        write("rum-mods/Look/on.off", "");
        assert_eq!((settle(&vise), read("scripts/look.luau")), (vec![], None));
        let on = &mods(&vise)[0].1;
        std::fs::rename(off(on), on).unwrap();
        // On: in, but not over what is there.
        assert_eq!((settle(&vise).len(), read("scripts/look.luau").as_deref(), read("scripts/lib/theirs.luau").as_deref()), (1, Some("one"), Some("VISE's")));
        assert_eq!(settle(&vise), Vec::<String>::new());
        // Its settings, written anew as a program does it, are kept as it goes off.
        std::fs::remove_file(vise.join("plugins/look.ini")).unwrap();
        write("plugins/look.ini", "bright=22");
        std::fs::rename(on, off(on)).unwrap();
        settle(&vise);
        assert_eq!((read("scripts/look.luau"), read("plugins/look.ini"), read("scripts/lib/theirs.luau").as_deref()), (None, None, Some("VISE's")));
        assert_eq!((read("rum-mods/Look/files/plugins/look.ini").as_deref(), read("rum-mods/Look/changed.txt").as_deref()), (Some("bright=22"), Some("plugins\\look.ini")));
        // Another version, then gone altogether; a path that leads out is not followed.
        std::fs::rename(off(on), on).unwrap();
        settle(&vise);
        write("plugins/look.ini", "bright=333");
        // (As the launcher does it: a new folder, whose files are others.)
        std::fs::remove_dir_all(vise.join("rum-mods/Look/files")).unwrap();
        write("rum-mods/Look/files/plugins/look.ini", "new");
        write("rum-mods/Look/version.txt", "2.0");
        write("rum-mods/Look/files/scripts/new.luau", "two");
        settle(&vise);
        assert_eq!((read("scripts/new.luau").as_deref(), read("scripts/look.luau"), read("plugins/look.ini").as_deref()), (Some("two"), None, Some("bright=333")));
        std::fs::remove_dir_all(vise.join("rum-mods/Look")).unwrap();
        std::fs::write(root.join("outside.txt"), "stays").unwrap();
        let record = vise.join("rum-mods/Look.links");
        std::fs::write(&record, format!("{}\n../../outside.txt\t1 1", std::fs::read_to_string(&record).unwrap())).unwrap();
        settle(&vise);
        assert_eq!((read("scripts/new.luau"), read("scripts/look.luau"), record.exists(), root.join("outside.txt").exists()), (None, None, false, true));
        let _ = std::fs::remove_dir_all(&root);
    }
}
