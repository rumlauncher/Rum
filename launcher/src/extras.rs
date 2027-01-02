//! What RUM knows by name and fetches from its makers' own pages when the player asks: VISE, the host that bigger mods are made
//! for (letilav0, MIT), and FasterMP, others in the same free roam (GPL-3.0-or-later). KZIOX REAL, a mod for VISE, is on a page
//! that gives its files to people only: RUM asks that page for its version, and the player drops the file on the window.
//! None is a part of RUM's download. Each is off when it comes, and what it replaces goes to `launcher-data\removed-mods`.
//!
//! The work is done by a second process of the launcher's (`--extra`), as `prepare.rs`'s: its last line says how it ended.

use std::path::Path;

use crate::launcher::Paths;
use crate::{mods, prepare, vise};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Extra {
    Vise,
    Kziox,
    Living,
    Fixes,
    Qol,
    FasterMp,
    Unlocker,
}

impl Extra {
    pub const ALL: [Self; 7] = [Self::Vise, Self::Kziox, Self::Living, Self::Fixes, Self::Qol, Self::FasterMp, Self::Unlocker];
    /// VISE and what runs on it: these are looked after ([`look_all`], in this order).
    pub const OF_VISE: [Self; 5] = [Self::Vise, Self::Kziox, Self::Living, Self::Fixes, Self::Qol];

    pub fn name(self) -> &'static str {
        match self {
            Self::Vise => "VISE",
            Self::Kziox => "KZIOX REAL",
            Self::Living => "Vice Living",
            Self::Fixes => "Vice Fixes",
            Self::Qol => "leaveret's QoL",
            Self::FasterMp => "FasterMP",
            Self::Unlocker => "MFG Unlocker",
        }
    }

    /// What it is, for who never heard of it: on its row, not only behind the pointer.
    pub fn is(self) -> &'static str {
        match self {
            Self::Vise => "Runs bigger mods and adds a mod menu to the game (press Insert).",
            Self::Kziox => "Changes how the game looks: light, nights, rain, water and roads. Costs 5 to 12 % of your fps.",
            Self::Living => "A life and business sim: buy homes, run shops, keep pets, a crime career.",
            Self::Fixes => "Adds lying prone, first person, sprinting indoors and more trunk space.",
            Self::Qol => "More map markers, a wider map zoom, a quicker minimap and a clock.",
            Self::FasterMp => "Free roam with others.",
            Self::Unlocker => "NVIDIA's frame generation on an RTX 20 or 30.",
        }
    }

    /// More of it, and whose it is.
    pub fn about(self) -> &'static str {
        match self {
            Self::Vise => "A free, open-source host for mods, by letilav0 (MIT), with a menu of its own (Insert in the game). Bigger mods are made for it.",
            Self::Kziox => "A free overhaul of how the game looks, by Kziox, for VISE: light, nights, rain, water, roads, grass, a chest camera. In the game its settings are in the phone, or Shift+K.",
            Self::Living => "A free mod by pictoe, for VISE. It is played on the phone in the game: 125 homes to buy and furnish, 613 businesses, garages, pets, clothes and a career in crime. What you buy is kept in the mod's own folder, not in your save.",
            Self::Fixes => "Free and open source, by ttolerantss (MIT), for VISE. Most of its parts have a switch in the game's own Settings. An early release.",
            Self::Qol => "Free and open source, by leaveret (MIT), for VISE. RUM switches three of its parts off as it comes: slowing the game and muting it when you click another window (that would show on a stream), its higher priority, and its own update check.",
            Self::FasterMp => "",
            Self::Unlocker => "Free and open source, by dashdogy (MIT). It lets an RTX 20 or 30 use NVIDIA's frame generation, 2x to 6x, in place of Intel's 2x.",
        }
    }

    /// Where its releases are on GitHub, and what its file is called there.
    fn release(self, version: &str) -> Option<(&'static str, String)> {
        Some(match self {
            Self::Vise => ("letilav0/VISE", format!("VISE-Runner-Bundle-{version}-windows-x64.zip")),
            Self::Living => ("pictoe/vice-living", "ViceLiving.zip".into()),
            Self::Fixes => ("ttolerantss/ViceFixes", format!("ViceFixes-{version}.zip")),
            Self::Qol => ("leaveret/leaverets-qol", format!("LeaveretsQoL-v{version}.zip")),
            Self::Unlocker => ("dashdogy/MFG-Unlocker", format!("MFGUnlocker-v{version}.zip")),
            Self::Kziox | Self::FasterMp => return None,
        })
    }

    /// Its maker's own page.
    pub fn page(self) -> &'static str {
        match self {
            Self::Vise => "https://github.com/letilav0/VISE",
            Self::Kziox => "https://libertycity.net/files/file252065.html",
            Self::Living => "https://github.com/pictoe/vice-living",
            Self::Fixes => "https://github.com/ttolerantss/ViceFixes",
            Self::Qol => "https://github.com/leaveret/leaverets-qol",
            Self::FasterMp => "https://fastermp.app",
            Self::Unlocker => "https://github.com/dashdogy/MFG-Unlocker",
        }
    }

    /// Its files in the mods folder, if it goes there; the game loads all of them or none.
    pub fn files(self) -> &'static [&'static str] {
        match self {
            Self::FasterMp => &["sixm.dll", "sixm_host.dll"],
            _ => &[],
        }
    }

    pub fn has(self, file: &str) -> bool {
        self.files().iter().any(|f| f.eq_ignore_ascii_case(file))
    }
}

/// What the page says of itself to programs (its `llms.txt`): the title has the version.
const KZIOX_NEWEST: &str = "https://libertycity.net/engine/ajax/files/agent_install.php?op=info&id=252065";

// shortcut: one known file. FasterMP brings itself up to date from then on (signed by its makers); when its site has another
// file, the download says so, and these three lines are to be renewed.
const FASTERMP: &str = "https://fastermp.app/downloads/sixm-mod-p11.zip";
const FASTERMP_SIZE: u64 = 20_299_171;
const FASTERMP_SHA256: &str = "bf5112debdd0c8bd0586385f35354a58280f31d483bb98eb6056ff383ca9245b";

/// A file to be had, as its page says it.
#[derive(Debug, PartialEq, Eq)]
struct Offer {
    version: String,
    url: String,
    size: u64,
    sha256: String,
}

/// The newest of `what`, from GitHub's answer. (Its keys come in a fixed order: a file's size and sum before its
/// address. A quote inside a text is written `\"`, so no text can pass for a key.)
fn newest(what: Extra, answer: &str) -> Option<Offer> {
    let files = format!("https://github.com/{}/releases/download/", what.release("")?.0);
    let mut rest = answer;
    loop {
        let (before, after) = rest.split_once("\"browser_download_url\":")?;
        let url = after.trim_start().strip_prefix('"')?.split('"').next()?;
        rest = after;
        let Some((tag, file)) = url.strip_prefix(&*files).and_then(|u| u.split_once('/')) else { continue };
        let version = tag.trim_start_matches('v');
        if file != what.release(version)?.1 || !version.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) {
            continue;
        }
        let of = |key: &str| Some(before.rsplit_once(key)?.1.trim_start());
        let size = of("\"size\":")?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
        let sha256 = of("\"digest\":")?.strip_prefix("\"sha256:")?.get(..64)?.to_ascii_lowercase();
        return sha256.bytes().all(|b| b.is_ascii_hexdigit()).then(|| Offer { version: version.to_owned(), url: url.to_owned(), size, sha256 });
    }
}

/// The numbers of a version, `0.15.6-alpha` as 0, 15, 6.
fn numbers(version: &str) -> Vec<u16> {
    version.split('-').next().unwrap_or_default().split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Whether `version` is newer than `have`.
pub fn is_newer(version: &str, have: &str) -> bool {
    let of = |version: &str| {
        let mut of = numbers(version);
        of.resize(4, 0);
        of
    };
    of(version) > of(have)
}

/// RUM's own page for the newest version.
pub const RUM: &str = "https://github.com/rumlauncher/Rum/releases/latest";

/// The newest RUM in GitHub's answer, `0.1.0`. (GitHub leaves versions that are out to be tried out of it. What a text says
/// has its quotes written `\"`, so it cannot pass for the key.)
fn rum_in(answer: &str) -> Option<String> {
    let tag = answer.split_once("\"tag_name\":")?.1.trim_start().strip_prefix('"')?.split('"').next()?;
    let version = tag.strip_prefix('v')?;
    (version.starts_with(|c: char| c.is_ascii_digit()) && version.len() < 24 && version.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))).then(|| version.to_owned())
}

/// Whether RUM `version` is newer than the build called `name` (`RUM v0.1.0 (test)`): the finished one is newer than its test.
/// A build that does not say its version (one's own) has nothing newer.
pub fn rum_is_newer(version: &str, name: &str) -> bool {
    let Some(have) = name.split_whitespace().find_map(|word| word.strip_prefix('v').filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))) else { return false };
    is_newer(version, have) || name.contains("(test)") && !is_newer(have, version)
}

/// What an address answers. (Short: a start of the game may be waiting for it.)
fn ask(url: &str, whose: &str) -> Result<String, String> {
    let said = prepare::windows("curl.exe").args(["--fail", "--silent", "--max-time", "8", url]).output().map_err(|e| format!("Windows' curl.exe could not be started: {e}"))?;
    if said.status.success() { Ok(String::from_utf8_lossy(&said.stdout).into_owned()) } else { Err(format!("{whose} could not be asked. Is there an internet connection?")) }
}

/// The newest that GitHub has.
fn look(what: Extra) -> Result<Offer, String> {
    let (repo, _) = what.release("").ok_or("It is not on GitHub.")?;
    newest(what, &ask(&format!("https://api.github.com/repos/{repo}/releases/latest"), "GitHub")?).ok_or_else(|| format!("GitHub's answer has no {} that RUM knows. Look at its page.", what.name()))
}

/// The version in the page's answer, `"title": "KZIOX Real 3.3.2"`.
fn version_in(answer: &str) -> Option<String> {
    let title = answer.split_once("\"title\":")?.1.trim_start().strip_prefix('"')?.split('"').next()?;
    let version = title.split_whitespace().last()?;
    (version.starts_with(|c: char| c.is_ascii_digit()) && version.bytes().all(|b| b.is_ascii_digit() || b == b'.')).then(|| version.to_owned())
}

/// The newest RUM, then of each of [`Extra::OF_VISE`] that is there: `newest <version> <version>...`, `-` for what is not there or nobody could say.
fn look_all(paths: &Paths) -> Result<String, String> {
    let there = vise::list(&paths.root.join("vise"));
    let one = |what: Extra| match what {
        _ if !there.iter().any(|m| m.file == what.name()) => Ok("-".to_owned()),
        Extra::Kziox => ask(KZIOX_NEWEST, "LibertyCity").map(|said| version_in(&said).unwrap_or_else(|| "-".into())),
        _ => look(what).map(|offer| offer.version),
    };
    let rum = || ask("https://api.github.com/repos/rumlauncher/Rum/releases/latest", "GitHub").map(|said| rum_in(&said).unwrap_or_else(|| "-".into()));
    let said: Vec<_> = std::thread::scope(|s| {
        let own = s.spawn(rum);
        let all = Extra::OF_VISE.map(|what| s.spawn(move || one(what)));
        std::iter::once(own).chain(all).map(|t| t.join().unwrap_or_else(|_| Ok("-".into()))).collect()
    });
    match said.iter().find_map(|v| v.as_ref().err()) {
        Some(why) if !said.iter().any(|v| v.as_ref().is_ok_and(|v| v != "-")) => Err(why.clone()),
        _ => Ok(format!("newest {}", said.iter().map(|v| v.as_deref().unwrap_or("-")).collect::<Vec<_>>().join(" "))),
    }
}

/// FasterMP's crash reports are on unless this file says otherwise. (In its console, F9, `reports on` turns them on.)
pub fn no_reports() -> Result<(), String> {
    let Some(logs) = std::env::var_os("LOCALAPPDATA").filter(|_| !cfg!(test)).map(|dir| Path::new(&dir).join("larp").join("logs")) else { return Ok(()) };
    std::fs::create_dir_all(&logs).and_then(|()| std::fs::write(logs.join(".sixm-reports-off"), "off")).map_err(|e| format!("Its crash reports could not be turned off, so it was not installed: {e}"))
}

/// The mod out of its archive into the mods folder: as it was when it was there (on or off), else off.
fn put(what: Extra, zip: &Path, dir: &Path, own: &Path) -> Result<(), String> {
    let was = is_on(what, dir);
    if what == Extra::FasterMp && was.is_none() {
        no_reports()?;
    }
    let did = mods::install(zip, dir, &own.join("mod-unpacked"), &own.join("removed-mods"))?;
    let lacks = what.files().iter().any(|file| !did.files.iter().any(|f| f.eq_ignore_ascii_case(file)));
    turn(what, dir, was == Some(true) && !lacks)?;
    if lacks { Err(format!("The download is not {} as RUM knows it: it stays off.", what.name())) } else { Ok(()) }
}

/// Whether it is on; none if it is not there.
pub fn is_on(what: Extra, dir: &Path) -> Option<bool> {
    let its: Vec<bool> = mods::list(dir).into_iter().filter(|m| what.has(&m.file)).map(|m| m.on).collect();
    (its.len() >= what.files().len()).then(|| its.iter().all(|&on| on))
}

/// All its files on or off.
pub fn turn(what: Extra, dir: &Path, on: bool) -> Result<(), String> {
    for m in mods::list(dir) {
        if what.has(&m.file) && m.on != on {
            mods::turn(dir, &m)?;
        }
    }
    Ok(())
}

fn get(what: Extra, paths: &Paths) -> Result<String, String> {
    // (What runs on VISE brings it.)
    if ![Extra::Vise, Extra::FasterMp, Extra::Unlocker].contains(&what) && vise::list(&paths.root.join("vise")).is_empty() {
        get(Extra::Vise, paths)?;
    }
    let own = paths.root.join("launcher-data");
    let offer = match what {
        Extra::Kziox => return Err("Get it from its page, then drop the .zip on this window.".into()),
        Extra::FasterMp => Offer { version: String::new(), url: FASTERMP.into(), size: FASTERMP_SIZE, sha256: FASTERMP_SHA256.into() },
        _ => look(what)?,
    };
    let folder = own.join("download-mods");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{} could not be made: {e}", folder.display()))?;
    // (By its version: the half of an older one is not gone on with.)
    let zip = folder.join(format!("{}{}.zip", what.name(), offer.version));
    let done = prepare::fetch(&zip, &offer.url, offer.size, &offer.sha256, 0.9).map_err(|why| match (what, why.contains("deleted")) {
        (Extra::FasterMp, true) => "FasterMP's site has another file than this RUM knows, so it was deleted. Get it from fastermp.app and drop the .zip on this window.".to_owned(),
        _ => why,
    });
    done?;
    println!("progress 0.95 It is unpacked");
    let (vise, aside) = (paths.root.join("vise"), own.join("removed-mods"));
    let put = match what {
        Extra::Vise => unpacked(&zip, &own, |from| vise::put(from, &vise, &aside)),
        Extra::FasterMp => put(what, &zip, &paths.root.join("mods"), &own),
        Extra::Unlocker => unpacked(&zip, &own, |from| put_unlocker(from, &paths.bin, &aside)),
        _ => unpacked(&zip, &own, |from| vise::take_in(&zip, Some((what.name(), &offer.version)), from, &vise, &aside).map(drop)),
    };
    let _ = std::fs::remove_dir_all(&folder);
    put.map(|()| format!("installed {}", offer.version))
}

/// The name the unlocker has beside the game: Windows' own library of that name is loaded early, and this one in its place.
pub const UNLOCKER: &str = "winmm.dll";

/// Whether the unlocker is on; none if it is not there.
pub fn unlocker(bin: &Path) -> Option<bool> {
    if bin.join(UNLOCKER).is_file() { Some(true) } else { bin.join(format!("{UNLOCKER}.off")).is_file().then_some(false) }
}

/// The unlocker on or off: off, its file has `.off` behind its name, and the game does not load it.
pub fn turn_unlocker(bin: &Path, on: bool) -> Result<(), String> {
    let (is, off) = (bin.join(UNLOCKER), bin.join(format!("{UNLOCKER}.off")));
    let (from, to) = if on { (off, is) } else { (is, off) };
    let _ = std::fs::remove_file(&to);
    std::fs::rename(from, to).map_err(|e| e.to_string())
}

/// The unlocker's one file out of its archive to the game's program, on. What was there goes to the mods that were taken out.
fn put_unlocker(from: &Path, bin: &Path, aside: &Path) -> Result<(), String> {
    const ITS: &str = "MFGUnlocker.dll";
    let its = std::iter::once(from.join(ITS)).chain(std::fs::read_dir(from).into_iter().flatten().flatten().map(|e| e.path().join(ITS))).find(|f| f.is_file());
    let its = its.ok_or("The download has no MFGUnlocker.dll: nothing was changed.")?;
    let fails = |e: std::io::Error| format!("It could not be put beside the game: {e}");
    std::fs::create_dir_all(bin).map_err(fails)?;
    let new = bin.join(format!("{UNLOCKER}.new"));
    std::fs::copy(its, &new).map_err(fails)?;
    for old in [UNLOCKER.to_owned(), format!("{UNLOCKER}.off")] {
        if bin.join(&old).is_file() {
            std::fs::create_dir_all(aside).map_err(fails)?;
            std::fs::copy(bin.join(&old), aside.join(&old)).map_err(fails)?;
            std::fs::remove_file(bin.join(&old)).map_err(fails)?;
        }
    }
    std::fs::rename(new, bin.join(UNLOCKER)).map_err(fails)
}

/// The archive unpacked for `then`, beside what is there: whatever becomes of it, nothing of that stays.
fn unpacked<T>(zip: &Path, own: &Path, then: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let work = own.join("vise-unpacked");
    let _ = std::fs::remove_dir_all(&work);
    let done = std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display())).and_then(|()| mods::unpack(zip, &work)).and_then(|()| then(&work));
    let _ = std::fs::remove_dir_all(&work);
    done
}

/// A mod for VISE, out of its archive.
fn add(paths: &Paths, zip: &Path) -> Result<String, String> {
    println!("progress 0.30 It is unpacked");
    let own = paths.root.join("launcher-data");
    unpacked(zip, &own, |from| vise::take_in(zip, None, from, &paths.root.join("vise"), &own.join("removed-mods"))).map(|(name, version)| format!("added {}", format!("{name} {version}").trim()))
}

/// `--extra <what>`: its exit code. The last line: `newest <versions>`, `installed <version>`, `added <mod>`, or why not.
pub fn run(paths: &Paths, what: &str, file: Option<&Path>) -> i32 {
    let done = match what {
        "look" => look_all(paths),
        "add" => file.ok_or_else(|| "No file.".to_owned()).and_then(|file| add(paths, file)),
        _ => match Extra::ALL.into_iter().find(|e| e.name() == what) {
            Some(extra) => get(extra, paths),
            None => Err("Unknown.".into()),
        },
    };
    println!("{}", done.as_ref().unwrap_or_else(|why| why));
    i32::from(done.is_err())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answers_are_read_and_only_vises_own_file_is_taken() {
        const FILES: &str = "https://github.com/letilav0/VISE/releases/download/";
        let newest = |answer: &str| super::newest(Extra::Vise, answer);
        let sum = "ab".repeat(32);
        let file = |url: &str, size: u32| format!("{{\"name\": \"x\", \"size\": {size}, \"digest\": \"sha256:{sum}\", \"browser_download_url\": \"{url}\"}}");
        let own = format!("{FILES}v1.2.5/VISE-Runner-Bundle-1.2.5-windows-x64.zip");
        let all = [file("https://elsewhere.example/v1.2.5/VISE-Runner-Bundle-1.2.5-windows-x64.zip", 1), file(&format!("{FILES}v1.2.5/VISE-Kelvaroq-1.2.5-windows-x64.zip"), 2), file(&own, 3)];
        let offer = newest(&format!("{{\"body\": \"\\\"size\\\": 9\", \"assets\": [{}]}}", all.join(","))).unwrap();
        assert_eq!((offer.version.as_str(), offer.url, offer.size, offer.sha256), ("1.2.5", own, 3, sum.clone()));
        assert_eq!(newest(&all[..2].join(",")), None);
        assert_eq!(newest(""), None);
        let living = file("https://github.com/pictoe/vice-living/releases/download/v1.28/ViceLiving.zip", 4);
        assert_eq!((super::newest(Extra::Living, &living).unwrap().version.as_str(), super::newest(Extra::Fixes, &living)), ("1.28", None));
        assert_eq!(rum_in("{\"tag_name\": \"v0.1.0\", \"body\": \"\\\"tag_name\\\": \\\"v9\\\"\"}").as_deref(), Some("0.1.0"));
        assert_eq!((rum_in("{\"tag_name\": \"v0.1.0 9.9\"}"), rum_in("{\"tag_name\": \"latest\"}"), rum_in("")), (None, None, None));
        assert!(rum_is_newer("0.1.0", "RUM v0.0.9 hotfix") && rum_is_newer("0.1.1", "RUM v0.1.0") && rum_is_newer("0.1.0", "RUM v0.1.0 (test)"));
        assert!(!rum_is_newer("0.1.0", "RUM v0.1.0") && !rum_is_newer("0.1.0", "RUM v0.2.0 (test)") && !rum_is_newer("0.1.0", "RUM"));
        assert!(is_newer("1.10", "1.9.9") && !is_newer("1.2.5", "1.2.5") && !is_newer("1.2", "1.2.0") && is_newer("1.0", "?"));
        assert_eq!(version_in("{ \"ok\": true, \"title\": \"KZIOX Real 3.3.2\", \"game\": \"\" }").as_deref(), Some("3.3.2"));
        assert_eq!((version_in("{\"title\": \"KZIOX Real\"}"), version_in("")), (None, None));
    }

    #[test]
    fn the_unlocker_comes_on_and_keeps_what_was_there() {
        let sum = "cd".repeat(32);
        let answer = format!("{{\"size\": 7, \"digest\": \"sha256:{sum}\", \"browser_download_url\": \"https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.8.2/MFGUnlocker-v1.8.2.zip\"}}");
        assert_eq!(newest(Extra::Unlocker, &answer).map(|o| (o.version, o.size)), Some(("1.8.2".to_owned(), 7)));
        let root = std::env::temp_dir().join(format!("rum-unlocker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (from, bin, aside) = (root.join("from"), root.join("bin"), root.join("aside"));
        std::fs::create_dir_all(from.join("MFGUnlocker-v1.8.2")).unwrap();
        assert!(put_unlocker(&from, &bin, &aside).is_err() && unlocker(&bin).is_none());
        std::fs::write(from.join("MFGUnlocker-v1.8.2").join("MFGUnlocker.dll"), "new").unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(UNLOCKER), "the player's").unwrap();
        put_unlocker(&from, &bin, &aside).unwrap();
        let read = |at: std::path::PathBuf| std::fs::read_to_string(at).unwrap();
        assert_eq!((unlocker(&bin), read(bin.join(UNLOCKER)), read(aside.join(UNLOCKER))), (Some(true), "new".into(), "the player's".into()));
        turn_unlocker(&bin, false).unwrap();
        assert_eq!(unlocker(&bin), Some(false));
        turn_unlocker(&bin, true).unwrap();
        assert_eq!(unlocker(&bin), Some(true));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn it_comes_off_keeps_its_state_and_goes_on_whole() {
        let root = std::env::temp_dir().join(format!("rum-extras-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (dir, own) = (root.join("mods"), root.join("own"));
        let pack = |name: &str, files: &[(&str, &str)]| {
            let from = root.join(name);
            for (file, text) in files {
                let at = from.join(file);
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            let zip = root.join(format!("{name}.zip"));
            assert!(prepare::windows("tar.exe").args(["-a", "-cf"]).arg(&zip).arg("-C").arg(&from).arg(".").status().unwrap().success());
            zip
        };
        let there = |file: &str| std::fs::read_to_string(dir.join(file)).ok();
        // Both of FasterMP's, or it is not that.
        put(Extra::FasterMp, &pack("others", &[("sixm.dll", "a"), ("sixm_host.dll", "b")]), &dir, &own).unwrap();
        assert!(there("sixm.dll.off").is_some() && there("sixm_host.dll.off").is_some());
        turn(Extra::FasterMp, &dir, true).unwrap();
        assert!(there("sixm.dll").is_some() && there("sixm_host.dll").is_some());
        assert!(put(Extra::FasterMp, &pack("half", &[("sixm.dll", "a")]), &dir, &own).is_err() && there("sixm.dll").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
