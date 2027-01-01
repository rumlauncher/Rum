//! VISE beside the launcher, in `vise`, and the mods made for it. Each lies whole in `vise\rum-mods\<name>`: its files, its
//! version and `on` or `on.off`. The game links those that are on into VISE's folders before it starts it, and takes the
//! others' links away (`crates\hustler-pc\src\vise.rs`).

use std::path::{Component, Path, PathBuf};

use crate::extras::Extra;
use crate::mods::{self, Mod};

const CORE: &str = "vise_core.dll";
/// What is the player's, and stays when VISE is updated (`preserved_user_files` of its `vise-bundle.json`).
const THEIRS: [&str; 3] = ["vise.ini", "plugins/vise-menu-settings.json", "plugins/vise-mnk.ini"];
/// Its own installers and what is for makers of mods; its other way in, beside the game's program, is not used here.
const NOT_TAKEN: [&str; 9] = ["tools", "sdk", "optional", "docs", "xinput1_4.dll", "install-vise.cmd", "install-vise.ps1", "install-vise.sh", "sha256sums.txt"];
/// The folders of VISE's that a mod's archive has.
const FOLDERS: [&str; 4] = ["scripts", "plugins", "packages", "mods"];

fn off(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".off");
    name.into()
}

/// VISE and its mods, if it is there: it first, they by name.
pub fn list(vise: &Path) -> Vec<Mod> {
    let one = |file: &str, at: PathBuf| Mod { file: file.to_owned(), on: at.is_file(), without_host: false, at: Some(at) };
    let core = one("VISE", vise.join(CORE));
    if !core.on && !off(&vise.join(CORE)).is_file() {
        return Vec::new();
    }
    let its = std::fs::read_dir(vise.join("rum-mods")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("files").is_dir());
    let mut its: Vec<Mod> = its.filter_map(|p| Some(Mod { without_host: !core.on, ..one(p.file_name()?.to_str()?, p.join("on")) })).collect();
    its.sort_by_key(|m| m.file.to_lowercase());
    std::iter::once(core).chain(its).collect()
}

/// On or off, for the next start. VISE goes on with a mod of its.
pub fn turn(vise: &Path, at: &Path, on: bool) -> Result<(), String> {
    let core = vise.join(CORE);
    for file in std::iter::once(at).chain((on && at != core).then_some(core.as_path())).filter(|file| file.is_file() != on) {
        let (from, to) = if on { (off(file), file.to_owned()) } else { (file.to_owned(), off(file)) };
        if to.exists() {
            return Err(format!("{} is there already", to.display()));
        }
        std::fs::rename(from, to).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Takes it out: VISE with all that is in its folder, or one mod of its. Into a new folder in `aside`.
pub fn remove(vise: &Path, at: &Path, aside: &Path) -> Result<(), String> {
    let folder = at.parent().ok_or("it has no folder")?;
    let name = if folder == vise { "vise".as_ref() } else { folder.file_name().ok_or("it has no name")? };
    std::fs::rename(folder, mods::new_aside(aside)?.join(name)).map_err(|e| e.to_string())
}

/// The version of VISE, or of a mod of its, as its own file says it.
pub fn version(at: &Path) -> Option<String> {
    if at.file_name().is_some_and(|n| n == CORE) {
        let said = std::fs::read_to_string(at.with_file_name("vise-bundle.json")).ok()?;
        return Some(said.split_once("\"version\"")?.1.split('"').nth(1)?.to_owned());
    }
    let said = std::fs::read_to_string(at.with_file_name("version.txt")).ok()?;
    Some(said.split_whitespace().next()?.to_owned()).filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
}

/// Where in an unpacked archive (its files' paths) the folder is that has VISE's folders; none: it is not a mod for VISE.
fn base(files: &[PathBuf]) -> Option<PathBuf> {
    let of = |file: &PathBuf| {
        let parts: Vec<String> = file.iter().map(|p| p.to_string_lossy().to_lowercase()).collect();
        let at = parts.iter().position(|p| FOLDERS.contains(&p.as_str()))?;
        let made = match parts[at].as_str() {
            "scripts" | "packages" => parts.last()?.ends_with(".luau"),
            "plugins" => parts.last()?.ends_with(".asi"),
            _ => false,
        };
        (made && at <= 2).then(|| file.iter().take(at).collect::<PathBuf>())
    };
    files.iter().filter_map(of).min_by_key(|b| b.iter().count())
}

/// Whether the archive's list of files is that of a mod for VISE (of VISE itself: no).
pub fn is_for_it(names: &str) -> bool {
    let files: Vec<PathBuf> = names.lines().map(|l| l.trim().trim_start_matches("./").into()).collect();
    !files.iter().any(|f| f.ends_with(CORE)) && base(&files).is_some()
}

/// What a mod is called and which version it is, from its archive's name: `kziox-real-3-3-2_1798676406_713383.zip`.
fn named(zip: &Path) -> (String, String) {
    let stem = zip.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    // (LibertyCity puts the time and a number behind each file's name; browsers a ` (1)`.)
    let stem = stem.split(" (").next().unwrap_or_default();
    let mut stem = stem.to_owned();
    while let Some((before, last)) = stem.rsplit_once('_').filter(|(_, last)| last.len() >= 5 && last.bytes().all(|b| b.is_ascii_digit())) {
        let _ = last;
        stem = before.to_owned();
    }
    let parts: Vec<&str> = stem.split(['-', '_', ' ']).filter(|p| !p.is_empty()).collect();
    let number = |p: &&&str| p.trim_start_matches(['v', 'V']).bytes().all(|b| b.is_ascii_digit() || b == b'.') && p.bytes().any(|b| b.is_ascii_digit());
    let numbers = parts.iter().rev().take_while(number).count();
    let (name, version) = parts.split_at(parts.len() - numbers);
    let name = if name.is_empty() { stem.clone() } else { name.join(" ") };
    let plain: String = name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    let known = [("kzioxreal", Extra::Kziox), ("viceliving", Extra::Living), ("vicefixes", Extra::Fixes), ("leaveretsqol", Extra::Qol)];
    let name = known.iter().find(|k| plain.starts_with(k.0)).map_or(name, |k| k.1.name().to_owned());
    (name, version.join(".").trim_start_matches(['v', 'V']).to_owned())
}

/// Puts VISE out of its unpacked archive into `vise`: as it was when it was there (on or off), else off. What the new one
/// replaces goes to `aside`.
pub fn put(from: &Path, vise: &Path, aside: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    mods::files_under(from, from, &mut files).map_err(|e| e.to_string())?;
    let core = files.iter().filter(|f| f.ends_with(CORE)).min_by_key(|f| f.iter().count()).ok_or("The download is not VISE as RUM knows it.")?;
    let top = core.parent().unwrap_or(Path::new("")).to_owned();
    let on = vise.join(CORE).is_file();
    let mut kept: Option<PathBuf> = None;
    for rel in files.iter().filter_map(|f| f.strip_prefix(&top).ok()) {
        let first = rel.iter().next().unwrap_or_default().to_string_lossy().to_lowercase();
        let (to, text) = (vise.join(rel), rel.to_string_lossy().replace('\\', "/"));
        if NOT_TAKEN.contains(&first.as_str()) || THEIRS.contains(&text.as_str()) && to.exists() {
            continue;
        }
        let is_core = rel == Path::new(CORE);
        for was in [to.clone(), off(&to)].into_iter().take(if is_core { 2 } else { 1 }).filter(|p| p.exists()) {
            let folder = match &kept {
                Some(folder) => folder.clone(),
                None => kept.insert(mods::new_aside(aside)?.join("vise")).clone(),
            };
            let at = folder.join(was.strip_prefix(vise).unwrap_or(rel));
            let _ = at.parent().map(std::fs::create_dir_all);
            std::fs::rename(&was, &at).map_err(|e| format!("{}: {e}", was.display()))?;
        }
        let to = if is_core && !on { off(&to) } else { to };
        let _ = to.parent().map(std::fs::create_dir_all);
        std::fs::rename(from.join(&top).join(rel), &to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(())
}

/// Where a file of a mod (by its path from the folder that `base` says) goes in VISE's folder; none: it is only to be read. A
/// plugin that is meant for `mods` goes to `plugins`: VISE leaves its `mods` alone while a ViceHook runs in the game.
fn place(rel: &Path, plugins: &[String]) -> Option<PathBuf> {
    let first = rel.iter().next()?.to_string_lossy().to_lowercase();
    let its = |rel: &Path| rel.iter().next().is_some_and(|n| plugins.contains(&n.to_string_lossy().trim_end_matches(".asi").to_lowercase()));
    match rel.strip_prefix(rel.iter().next()?).ok() {
        Some(under) if first == "mods" && its(under) => Some(Path::new("plugins").join(under)),
        _ if FOLDERS.contains(&first.as_str()) => Some(rel.to_owned()),
        _ if its(rel) => Some(Path::new("plugins").join(rel)),
        _ => None,
    }
}

/// Parts of a mod that work against an even picture or a stream, off as it comes. (The player can switch them on, and that stays.)
fn tame(name: &str, files: &Path) -> std::io::Result<()> {
    if name != Extra::Qol.name() {
        return Ok(());
    }
    let file = files.join("plugins").join("LeaveretsQoL").join("LeaveretsQoL.json");
    let Ok(mut said) = std::fs::read_to_string(&file) else { return Ok(()) };
    for key in ["background_eco", "above_normal_priority", "check_for_updates"] {
        said = said.replace(&format!("\"{key}\": true"), &format!("\"{key}\": false"));
    }
    std::fs::write(file, said)
}

/// Takes the unpacked mod for VISE in `from` in, named by its archive: off, or as it was. Its name and version.
pub fn take_in(zip: &Path, known: Option<(&str, &str)>, from: &Path, vise: &Path, aside: &Path) -> Result<(String, String), String> {
    let mut files = Vec::new();
    mods::files_under(from, from, &mut files).map_err(|e| e.to_string())?;
    // (Some have their plugin beside the text to read, and no folder `plugins`.)
    let loose = || files.iter().filter(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("asi"))).min_by_key(|f| f.iter().count())?.parent().map(Path::to_owned);
    let base = base(&files).or_else(loose).ok_or("It is not a mod for VISE.")?;
    let plugins: Vec<String> = ["", "mods"].iter().map(|folder| base.join(folder)).flat_map(|at| files.iter().filter(move |f| f.parent() == Some(&*at))).filter_map(|f| f.file_name()?.to_str()?.to_lowercase().strip_suffix(".asi").map(str::to_owned)).collect();
    let (name, version) = known.map_or_else(|| named(zip), |(name, version)| (name.to_owned(), version.to_owned()));
    if !matches!(Path::new(&name).components().collect::<Vec<_>>()[..], [Component::Normal(_)]) || name.contains(':') {
        return Err("Its name is none for a folder: give the .zip another one.".into());
    }
    let to = vise.join("rum-mods").join(&name);
    let was = to.join("files").is_dir().then(|| to.join("on").is_file());
    let new = vise.join("rum-mods").join(format!("{name}.new"));
    let _ = std::fs::remove_dir_all(&new);
    let put = || -> std::io::Result<()> {
        for rel in files.iter().filter_map(|f| f.strip_prefix(&base).ok()) {
            let at = place(rel, &plugins).map_or_else(|| new.join("beside").join(rel), |at| new.join("files").join(at));
            at.parent().map_or(Ok(()), std::fs::create_dir_all)?;
            std::fs::rename(from.join(&base).join(rel), at)?;
        }
        tame(&name, &new.join("files"))?;
        // What the player changed in the last one's files, as the game wrote it down (`crates\hustler-pc\src\vise.rs`).
        let changed = std::fs::read_to_string(to.join("changed.txt")).unwrap_or_default();
        for rel in changed.lines().map(Path::new).filter(|rel| rel.components().all(|c| matches!(c, Component::Normal(_)))) {
            let program = rel.extension().is_some_and(|e| ["asi", "dll", "exe", "luau"].iter().any(|p| e.eq_ignore_ascii_case(p)));
            if !program && new.join("files").join(rel).is_file() && to.join("files").join(rel).is_file() {
                std::fs::copy(to.join("files").join(rel), new.join("files").join(rel))?;
            }
        }
        if !changed.is_empty() {
            std::fs::write(new.join("changed.txt"), changed)?;
        }
        // (The time tells the game that these are other files than the last ones.)
        std::fs::write(new.join("version.txt"), format!("{} {}", if version.is_empty() { "?" } else { &version }, crate::more::now_secs()))?;
        std::fs::write(new.join(if was == Some(true) { "on" } else { "on.off" }), "")
    };
    put().map_err(|e| format!("{name} was not put in: {e}"))?;
    if was.is_some() {
        remove(vise, &to.join("on"), aside)?;
    }
    std::fs::rename(&new, &to).map_err(|e| format!("{name} was not put in: {e}"))?;
    Ok((name, version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_kinds_of_archives() {
        let of = |name: &str| named(Path::new(name));
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(of("kziox-real-3-3-2_1798676406_713383.zip"), pair("KZIOX REAL", "3.3.2"));
        assert_eq!(of("Real-Florida-Overhaul-Lite-v3.2.4 (1).zip"), pair("Real Florida Overhaul Lite", "3.2.4"));
        assert_eq!(of("nofilter.zip"), pair("nofilter", ""));
        assert!(is_for_it("Top/README.txt\nTop/scripts/look.luau\n") && is_for_it("plugins/a.asi\n") && is_for_it("./scripts/look.luau"));
        assert!(!is_for_it("mods/Kerosene.asi\nmods/ViceHook.dll") && !is_for_it("mods/scripts/x.lua") && !is_for_it("V/vise_core.dll\nV/scripts/a.luau"));
    }

    #[test]
    fn it_and_its_mods_come_off_and_keep_their_state() {
        let root = std::env::temp_dir().join(format!("rum-launcher-vise-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (vise, aside) = (root.join("vise"), root.join("aside"));
        let pack = |name: &str, files: &[(&str, &str)]| {
            for (file, text) in files {
                let at = root.join(name).join(file);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            root.join(name)
        };
        let read = |at: &str| std::fs::read_to_string(vise.join(at)).ok();
        let says = || list(&vise).iter().map(|m| (m.file.clone(), m.on)).collect::<Vec<_>>();
        assert!(says().is_empty() && put(&pack("none", &[("a.txt", "")]), &vise, &aside).is_err());
        let bundle = |v: &str| format!("{{\"schema\": \"x\", \"version\": \"{v}\"}}");
        put(&pack("one", &[("V/vise_core.dll", "1"), ("V/vise.ini", "a"), ("V/xinput1_4.dll", "x"), ("V/vise-bundle.json", &bundle("1.2.5"))]), &vise, &aside).unwrap();
        assert_eq!((says(), read("xinput1_4.dll"), version(&vise.join(CORE)).as_deref()), (vec![("VISE".into(), false)], None, Some("1.2.5")));
        // A mod for it is off, too; on, VISE goes on with it.
        let zip = Path::new("kziox-real-3-3-2_1798676406_713383.zip");
        assert_eq!(take_in(zip, None, &pack("look", &[("README.txt", "r"), ("scripts/look.luau", "1"), ("mods/look.asi", "a"), ("mods/look/its.ini", "x=1"), ("mods/textures/t.png", "t")]), &vise, &aside).unwrap().0, "KZIOX REAL");
        assert_eq!(says(), [("VISE".to_owned(), false), ("KZIOX REAL".to_owned(), false)]);
        let at = list(&vise)[1].at.clone().unwrap();
        // Its plugin goes where VISE always loads it, its textures stay; what the player changed is in the next version, too.
        let own = "rum-mods/KZIOX REAL/files";
        assert_eq!((read(&format!("{own}/plugins/look.asi")).as_deref(), read(&format!("{own}/mods/textures/t.png")).as_deref()), (Some("a"), Some("t")));
        std::fs::write(vise.join(own).join("plugins/look/its.ini"), "x=2").unwrap();
        std::fs::write(at.with_file_name("changed.txt"), "plugins\\look\\its.ini\n..\\..\\vise.ini").unwrap();
        turn(&vise, &at, true).unwrap();
        assert!(says().iter().all(|m| m.1));
        // Newer ones of both leave them on, and the player's settings as they are.
        std::fs::write(vise.join("vise.ini"), "mine").unwrap();
        put(&pack("two", &[("W/vise_core.dll", "2"), ("W/vise.ini", "b"), ("W/vise-bundle.json", &bundle("1.2.6"))]), &vise, &aside).unwrap();
        take_in(Path::new("kziox-real-3-4_1_2.zip"), None, &pack("look2", &[("T/scripts/look.luau", "2"), ("T/mods/look.asi", "b"), ("T/mods/look/its.ini", "x=0")]), &vise, &aside).unwrap();
        assert!(says().iter().all(|m| m.1) && read("vise.ini").as_deref() == Some("mine") && read("vise_core.dll").as_deref() == Some("2"));
        assert_eq!(read("rum-mods/KZIOX REAL/files/scripts/look.luau").as_deref(), Some("2"));
        assert_eq!((read(&format!("{own}/plugins/look.asi")).as_deref(), read(&format!("{own}/plugins/look/its.ini")).as_deref()), (Some("b"), Some("x=2")));
        // One with its plugin beside the text to read.
        take_in(Path::new("Fix-1.0.zip"), Some(("The Fix", "1.0")), &pack("fix", &[("F/Fix.asi", "f"), ("F/Fix/a.json", "j"), ("F/single/B.asi", "no")]), &vise, &aside).unwrap();
        let fix = |at: &str| read(&format!("rum-mods/The Fix/files/plugins/{at}"));
        assert!(fix("Fix.asi").is_some() && fix("Fix/a.json").is_some() && fix("B.asi").is_none() && read("rum-mods/The Fix/beside/single/B.asi").is_some());
        remove(&vise, &vise.join("rum-mods/The Fix/on"), &aside).unwrap();
        // The part that slows the game when another window is clicked is off as it comes.
        let qol = [("LeaveretsQoL.asi", "q"), ("LeaveretsQoL/LeaveretsQoL.json", "{\"background_eco\": true, \"custom_markers\": true}")];
        let name = take_in(Path::new("LeaveretsQoL-v2.8.0.zip"), None, &pack("qol", &qol), &vise, &aside).unwrap().0;
        assert_eq!(read(&format!("rum-mods/{name}/files/plugins/LeaveretsQoL/LeaveretsQoL.json")).as_deref(), Some("{\"background_eco\": false, \"custom_markers\": true}"));
        remove(&vise, &vise.join("rum-mods").join(name).join("on"), &aside).unwrap();
        turn(&vise, &vise.join(CORE), false).unwrap();
        assert_eq!(says(), [("VISE".to_owned(), false), ("KZIOX REAL".to_owned(), true)]);
        remove(&vise, &at, &aside).unwrap();
        assert_eq!(says(), [("VISE".to_owned(), false)]);
        remove(&vise, &vise.join(CORE), &aside).unwrap();
        assert!(!vise.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
