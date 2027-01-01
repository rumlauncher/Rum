//! The mods in the folder `mods` beside the launcher: what is there, one taken in from a file or an archive, turned on and
//! off, and taken out. The game loads every `.dll` and `.asi` of that folder (`crates\hustler-pc\src\mods.rs`); one that
//! is off has `.off` behind its name, as ViceHook's own installer does it.
//!
//! Nothing is deleted: what is replaced or taken out goes to a folder of its own under `launcher-data\removed-mods`.

use std::path::{Path, PathBuf};

use crate::more;

/// The plugin host that many `.asi` mods are made for.
pub(crate) const HOST: &str = "ViceHook.dll";
const OFF: &str = ".off";
/// Archives that Windows' tar reads.
const ARCHIVES: [&str; 3] = ["zip", "7z", "rar"];
/// What lies beside a mod in its archive and is not for the game's folder: files by their ending or name, folders by name.
const NOT_ENDINGS: [&str; 10] = ["bat", "cmd", "ps1", "sh", "exe", "md", "pdb", "lib", "url", "sha256"];
const NOT_NAMES: [&str; 8] = ["readme", "license", "changelog", "install", "third-party", "notice", "credits", "copying"];
const NOT_FOLDERS: [&str; 6] = ["src", "source", "sdk", "docs", "licenses", "__macosx"];

/// One mod of the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mod {
    /// Its file's name, without `.off`.
    pub file: String,
    pub on: bool,
    /// What it runs on (ViceHook, VISE) is not on.
    pub without_host: bool,
    /// VISE or a mod of its ([`crate::vise`]): the file that is there while it is on.
    pub at: Option<PathBuf>,
}

impl Mod {
    pub fn name(&self) -> &str {
        self.file.rsplit_once('.').filter(|_| self.at.is_none()).map_or(&self.file, |n| n.0)
    }

    pub fn on_disk(&self) -> String {
        if self.on { self.file.clone() } else { format!("{}{OFF}", self.file) }
    }
}

/// What [`install`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Installed {
    /// The mods' files.
    pub files: Vec<String>,
    /// The archive has a ViceHook too, and the one that was there stayed.
    pub kept_host: bool,
}

fn ending(name: &str) -> String {
    name.rsplit_once('.').map_or(String::new(), |n| n.1.to_ascii_lowercase())
}

fn is_plugin(name: &str) -> bool {
    ["dll", "asi"].contains(&ending(name).as_str())
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The mods in `dir`, by name.
pub fn list(dir: &Path) -> Vec<Mod> {
    let names = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned());
    let mut all: Vec<Mod> = names
        .filter_map(|name| {
            let off = name.to_ascii_lowercase().ends_with(OFF);
            let file = if off { name[..name.len() - OFF.len()].to_owned() } else { name };
            is_plugin(&file).then_some(Mod { file, on: !off, without_host: false, at: None })
        })
        .collect();
    all.sort_by_key(|m| (m.file.to_ascii_lowercase(), !m.on));
    let host = all.iter().any(|m| m.on && m.file.eq_ignore_ascii_case(HOST));
    for m in all.iter_mut().filter(|m| !host && !m.file.eq_ignore_ascii_case(HOST)) {
        m.without_host = more::says(&dir.join(m.on_disk()), HOST.as_bytes());
    }
    all
}

/// The version a program's file says it has, zeros without one. (Windows reads no more of the file than that: some are hundreds of MB.)
pub fn version_of(path: &Path) -> [u16; 4] {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW};
    use windows::core::{HSTRING, w};
    let name = HSTRING::from(path);
    // SAFETY: a block as large as Windows says, and what it points to lies in it for as long as it is read.
    unsafe {
        let mut block = vec![0u32; (GetFileVersionInfoSizeW(&name, None) as usize).div_ceil(4)];
        if block.is_empty() || GetFileVersionInfoW(&name, None, 4 * block.len() as u32, block.as_mut_ptr().cast()).is_err() {
            return [0; 4];
        }
        let (mut at, mut size) = (std::ptr::null_mut(), 0);
        if !VerQueryValueW(block.as_ptr().cast(), w!("\\"), &mut at, &mut size).as_bool() || (size as usize) < size_of::<VS_FIXEDFILEINFO>() {
            return [0; 4];
        }
        let info = at.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        [info.dwFileVersionMS >> 16, info.dwFileVersionMS, info.dwFileVersionLS >> 16, info.dwFileVersionLS].map(|n| n as u16)
    }
}

/// Turns `m` on or off.
pub fn turn(dir: &Path, m: &Mod) -> Result<(), String> {
    let other = Mod { on: !m.on, ..m.clone() };
    let to = dir.join(other.on_disk());
    // (`rename` would replace it.)
    if to.exists() {
        return Err(format!("{} is there already", other.on_disk()));
    }
    std::fs::rename(dir.join(m.on_disk()), to).map_err(|e| e.to_string())
}

/// A new folder in `aside`, named by the time.
pub(crate) fn new_aside(aside: &Path) -> Result<PathBuf, String> {
    let now = more::now_secs();
    let to = (0..).map(|n| aside.join(if n == 0 { now.to_string() } else { format!("{now}-{n}") })).find(|p| !p.exists()).unwrap_or_default();
    std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(to)
}

/// Takes `m` out of `dir`: its file, and what has its name (`<name>.ini`, `<name>.log`, the folder `<name>`), into a new
/// folder in `aside`.
pub fn remove(dir: &Path, m: &Mod, aside: &Path) -> Result<PathBuf, String> {
    let to = new_aside(aside)?;
    // (The mod itself first: if the game holds it, nothing has moved.)
    std::fs::rename(dir.join(m.on_disk()), to.join(m.on_disk())).map_err(|e| e.to_string())?;
    let name = m.name().to_lowercase();
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let its = e.file_name().to_string_lossy().to_lowercase();
        let own = if e.path().is_dir() { its == name } else { its.starts_with(&format!("{name}.")) && !is_plugin(its.trim_end_matches(OFF)) };
        if own {
            std::fs::rename(e.path(), to.join(e.file_name())).map_err(|error| format!("{} stayed: {error}", e.file_name().to_string_lossy()))?;
        }
    }
    Ok(to)
}

/// Every file under `dir`, by its path from there.
pub(crate) fn files_under(dir: &Path, from: &Path, all: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let path = e?.path();
        if path.is_dir() {
            files_under(&path, from, all)?;
        } else if let Ok(rel) = path.strip_prefix(from) {
            all.push(rel.to_owned());
        }
    }
    Ok(())
}

/// Whether a file of a mod's archive (by its path from the mod's folder there) is for the game's folder.
fn wanted(rel: &Path) -> bool {
    let first = rel.iter().next().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if rel.iter().count() > 1 {
        return !NOT_FOLDERS.contains(&first.as_str());
    }
    is_plugin(&first) || !NOT_ENDINGS.contains(&ending(&first).as_str()) && !NOT_NAMES.iter().any(|n| first.starts_with(n))
}

/// The folder of an unpacked archive that is meant for `mods`: the one with the mod's files, the least deep.
fn mods_folder(files: &[PathBuf]) -> Result<PathBuf, String> {
    let plugins: Vec<&PathBuf> = files.iter().filter(|f| is_plugin(&name_of(f)) && f.iter().next().is_none_or(|first| !first.eq_ignore_ascii_case("__MACOSX"))).collect();
    if plugins.iter().any(|f| name_of(f).eq_ignore_ascii_case("vise_core.dll")) {
        return Err("this is VISE: the button on this page brings it".into());
    }
    let Some(depth) = plugins.iter().map(|f| f.iter().count()).min() else {
        let scripts = files.iter().any(|f| ["lua", "luau"].contains(&ending(&name_of(f)).as_str()));
        return Err(if scripts {
            "it has only scripts, which need a script loader's own folder".into()
        } else {
            "there is no .asi or .dll file in it. Mods that replace the game's files, and downloads of source code, cannot be installed here".into()
        });
    };
    let mut folders: Vec<PathBuf> = plugins.iter().filter(|f| f.iter().count() == depth).filter_map(|f| f.parent().map(Path::to_owned)).collect();
    folders.sort();
    folders.dedup();
    match &folders[..] {
        [one] => Ok(one.clone()),
        _ => {
            let names: Vec<String> = folders.iter().map(|f| f.display().to_string()).collect();
            Err(format!("it holds several versions ({}). Unpack it and choose the .asi or .dll file you want", names.join(", ")))
        }
    }
}

/// Takes the mod in `from` (a `.asi` or `.dll` file, or an archive with one) into `dir`. `work`: a folder to unpack in,
/// made and taken away here. What is replaced goes to `aside`; the player's `.ini` files stay as they are, and so does a
/// ViceHook that is there, unless the archive's is newer. All of it or nothing.
pub fn install(from: &Path, dir: &Path, work: &Path, aside: &Path) -> Result<Installed, String> {
    let name = name_of(from);
    if is_plugin(&name) {
        if name.eq_ignore_ascii_case("vise_core.dll") {
            return mods_folder(&[PathBuf::from(name)]).map(|_| Installed::default());
        }
        let folder = from.parent().unwrap_or(Path::new("")).to_owned();
        return take_in(&folder, &[PathBuf::from(&name)], dir, aside, false);
    }
    if !ARCHIVES.contains(&ending(&name).as_str()) {
        return Err("choose a .zip, .7z, .rar, .asi or .dll file".into());
    }
    let _ = std::fs::remove_dir_all(work);
    std::fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
    let done = unpack(from, work).and_then(|()| {
        let mut files = Vec::new();
        files_under(work, work, &mut files).map_err(|e| e.to_string())?;
        let base = mods_folder(&files)?;
        let its: Vec<PathBuf> = files.iter().filter_map(|f| f.strip_prefix(&base).ok()).filter(|f| wanted(f)).map(Path::to_owned).collect();
        take_in(&work.join(&base), &its, dir, aside, true)
    });
    let _ = std::fs::remove_dir_all(work);
    done
}

// shortcut: for a mod of the mods folder the window waits for this, fine for a few hundred MB; for larger ones it has to become a `Job`.
pub(crate) fn unpack(archive: &Path, to: &Path) -> Result<(), String> {
    // (`m`: without the files' times, as in prepare.rs. tar itself refuses paths that lead out of the folder.)
    let out = crate::prepare::windows("tar.exe").arg("-xmf").arg(archive).arg("-C").arg(to).output().map_err(|e| format!("Windows' tar.exe could not be started: {e}"))?;
    if out.status.success() { Ok(()) } else { Err("the archive could not be unpacked: is the download whole, or does it have a password?".into()) }
}

/// The names of an archive's files, a line each.
pub(crate) fn names_in(archive: &Path) -> String {
    let out = crate::prepare::windows("tar.exe").arg("-tf").arg(archive).output();
    out.map_or(String::new(), |out| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Copies `files` (paths from `folder`) into `dir`; undone if one of them fails.
fn take_in(folder: &Path, files: &[PathBuf], dir: &Path, aside: &Path, archive: bool) -> Result<Installed, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if std::fs::canonicalize(folder).ok() == std::fs::canonicalize(dir).ok() {
        return Err("it is in the mods folder already".into());
    }
    let mut did = Installed::default();
    let mut old: Option<PathBuf> = None;
    let mut made: Vec<PathBuf> = Vec::new();
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut all = || -> Result<(), String> {
        for rel in files {
            let to = dir.join(rel);
            let plugin = rel.iter().count() == 1 && is_plugin(&name_of(rel));
            let off = dir.join(format!("{}{OFF}", rel.display()));
            // (A mod is made for the ViceHook it comes with, or a newer one.)
            let newer_host = version_of(&folder.join(rel)) > version_of(&to).max(version_of(&off));
            if archive && plugin && name_of(rel).eq_ignore_ascii_case(HOST) && (to.exists() || off.exists()) && !newer_host {
                did.kept_host = true;
                continue;
            }
            if to.exists() && ending(&name_of(rel)) == "ini" {
                continue;
            }
            for was in [Some(to.clone()), plugin.then_some(off)].into_iter().flatten().filter(|p| p.exists()) {
                let kept = match &old {
                    Some(kept) => kept.clone(),
                    None => old.insert(new_aside(aside)?).clone(),
                };
                let at = kept.join(was.strip_prefix(dir).unwrap_or(rel));
                let _ = at.parent().map(std::fs::create_dir_all);
                std::fs::rename(&was, &at).map_err(|e| format!("{}: {e}", was.display()))?;
                moved.push((was, at));
            }
            let _ = to.parent().map(std::fs::create_dir_all);
            made.push(to.clone());
            std::fs::copy(folder.join(rel), &to).map_err(|e| format!("{}: {e}", to.display()))?;
            if plugin {
                did.files.push(name_of(rel));
            }
        }
        Ok(())
    };
    let done = all();
    if let Err(why) = done {
        for file in &made {
            let _ = std::fs::remove_file(file);
        }
        for (was, at) in moved.iter().rev() {
            let _ = std::fs::rename(at, was);
        }
        return Err(why);
    }
    Ok(did)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Place(PathBuf);

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Place {
        fn new(tag: &str) -> Self {
            let root = std::env::temp_dir().join(format!("rum-launcher-mods-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("mods")).unwrap();
            Self(root)
        }

        fn write(&self, at: &str, text: &str) -> PathBuf {
            let at = self.0.join(at);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(&at, text).unwrap();
            at
        }

        fn read(&self, at: &str) -> Option<String> {
            std::fs::read_to_string(self.0.join(at)).ok()
        }

        fn mods(&self) -> PathBuf {
            self.0.join("mods")
        }

        /// An archive of `files` (name, text).
        fn zip(&self, files: &[(&str, &str)]) -> PathBuf {
            let _ = std::fs::remove_dir_all(self.0.join("pack"));
            for (name, text) in files {
                self.write(&format!("pack/{name}"), text);
            }
            let zip = self.0.join("mod.zip");
            let _ = std::fs::remove_file(&zip);
            assert!(crate::prepare::windows("tar.exe").args(["-a", "-cf"]).arg(&zip).arg("-C").arg(self.0.join("pack")).arg(".").status().unwrap().success());
            zip
        }

        fn install(&self, from: &Path) -> Result<Installed, String> {
            let done = install(from, &self.mods(), &self.0.join("work"), &self.0.join("aside"));
            assert!(!self.0.join("work").exists(), "the unpacked files are taken away");
            done
        }

        fn all(&self) -> Vec<(String, bool, bool)> {
            list(&self.mods()).into_iter().map(|m| (m.file, m.on, m.without_host)).collect()
        }

        /// The texts of a file of that name wherever it was put aside.
        fn aside(&self, name: &str) -> Vec<String> {
            let mut all = Vec::new();
            let aside = self.0.join("aside");
            let _ = files_under(&aside, &aside, &mut all);
            all.iter().filter(|f| name_of(f) == name).map(|f| std::fs::read_to_string(aside.join(f)).unwrap()).collect()
        }
    }

    #[test]
    fn a_programs_version_is_read_and_a_file_without_one_has_none() {
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        assert!(version_of(&windows.join("kernel32.dll"))[0] >= 6);
        assert_eq!((version_of(&windows.join("drivers/etc/hosts")), version_of(Path::new("Z:/nowhere.dll"))), ([0; 4], [0; 4]));
    }

    #[test]
    fn an_archives_mod_goes_in_without_what_is_beside_it() {
        let p = Place::new("zip");
        let zip = p.zip(&[("README.md", "x"), ("install.bat", "x"), ("asi/More.asi", "uses ViceHook.dll"), ("asi/More/items.txt", "items"), ("asi/LICENSE", "x"), ("asi/src/a.cpp", "x")]);
        assert_eq!(p.install(&zip).unwrap().files, ["More.asi"]);
        assert_eq!(p.read("mods/More/items.txt").as_deref(), Some("items"));
        let mut there = Vec::new();
        files_under(&p.mods(), &p.mods(), &mut there).unwrap();
        assert_eq!(there.len(), 2, "{there:?}");
        // It says that ViceHook is missing, until it is there and on.
        assert_eq!(p.all(), [("More.asi".into(), true, true)]);
        p.write("mods/vicehook.dll", "host");
        assert_eq!(p.all(), [("More.asi".into(), true, false), ("vicehook.dll".into(), true, false)]);
    }

    #[test]
    fn an_update_keeps_the_settings_the_host_and_the_old_files() {
        let p = Place::new("update");
        p.write("mods/ViceHook.dll", "my host");
        p.write("mods/A.asi.off", "old");
        p.write("mods/A.ini", "mine");
        p.write("mods/A/data.txt", "old data");
        let zip = p.zip(&[("A.asi", "new"), ("A.ini", "theirs"), ("A/data.txt", "new data"), ("ViceHook.dll", "another host")]);
        assert_eq!(p.install(&zip).unwrap(), Installed { files: vec!["A.asi".into()], kept_host: true });
        assert_eq!(p.all().iter().map(|m| (m.0.as_str(), m.1)).collect::<Vec<_>>(), [("A.asi", true), ("ViceHook.dll", true)]);
        assert_eq!(["A.asi", "A.ini", "A/data.txt", "ViceHook.dll"].map(|f| p.read(&format!("mods/{f}")).unwrap()), ["new", "mine", "new data", "my host"]);
        assert_eq!((p.aside("A.asi.off"), p.aside("data.txt")), (vec!["old".into()], vec!["old data".into()]));
    }

    #[test]
    fn a_failed_install_leaves_everything_as_it_was() {
        let p = Place::new("undo");
        p.write("mods/A.asi", "old");
        // A folder stands where the second file should go, with something in it that is held.
        let held = more::held(&p.write("mods/B.asi/inside", ""));
        let zip = p.zip(&[("A.asi", "new"), ("B.asi", "new")]);
        assert!(p.install(&zip).is_err());
        assert_eq!(p.read("mods/A.asi").as_deref(), Some("old"));
        drop(held);
    }

    #[test]
    fn what_is_no_mod_for_here_is_refused() {
        let p = Place::new("refused");
        let why = |files: &[(&str, &str)]| p.install(&p.zip(files)).unwrap_err();
        assert!(why(&[("a.rpf", "x")]).contains("no .asi or .dll"));
        assert!(why(&[("scripts/a.luau", "x")]).contains("only scripts"));
        assert!(why(&[("one/A.asi", "x"), ("two/A.asi", "x")]).contains("several versions"));
        assert!(why(&[("vise_core.dll", "x"), ("plugins/A.asi", "x")]).contains("VISE"));
        assert!(p.install(&p.write("broken.zip", "no archive")).unwrap_err().contains("unpacked"));
        assert!(p.install(&p.write("a.txt", "")).unwrap_err().contains("choose"));
        assert!(p.install(&p.write("vise_core.dll", "")).unwrap_err().contains("VISE"));
        assert!(p.all().is_empty());
        let inside = p.write("mods/A.asi", "mine");
        assert!(p.install(&inside).unwrap_err().contains("already"));
        assert_eq!(p.read("mods/A.asi").as_deref(), Some("mine"));
    }

    #[test]
    fn a_mod_is_turned_off_and_on_and_taken_out() {
        let p = Place::new("turn");
        p.install(&p.write("downloads/A.asi", "a")).unwrap();
        for file in ["A.ini", "A.log", "A/data.txt", "AB.asi", "AB.ini", "names.txt"] {
            p.write(&format!("mods/{file}"), "x");
        }
        turn(&p.mods(), &list(&p.mods())[0]).unwrap();
        assert!(p.read("mods/A.asi").is_none() && !p.all()[0].1);
        // Not over another file of that name.
        p.write("mods/A.asi", "another");
        let off = list(&p.mods()).into_iter().find(|m| !m.on).unwrap();
        assert!(turn(&p.mods(), &off).is_err());
        assert_eq!(p.read("mods/A.asi").as_deref(), Some("another"));
        std::fs::remove_file(p.mods().join("A.asi")).unwrap();
        turn(&p.mods(), &off).unwrap();
        let on = list(&p.mods())[0].clone();
        assert!(on.on && on.name() == "A");
        remove(&p.mods(), &on, &p.0.join("aside")).unwrap();
        assert_eq!(["A.asi", "A.ini", "A.log", "A/data.txt"].map(|f| p.read(&format!("mods/{f}"))), [None, None, None, None]);
        assert_eq!(["AB.asi", "AB.ini", "names.txt"].map(|f| p.read(&format!("mods/{f}")).is_some()), [true, true, true]);
        assert_eq!((p.aside("A.asi"), p.aside("data.txt").len()), (vec!["a".into()], 1));
    }
}
