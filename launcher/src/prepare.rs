//! `Rum --prepare --game=<folder> [--hustler=<folder>]`: what a first start needs, without a window, for launchers such as
//! RecompLauncher (`recomplauncher.json`). It copies what this package may not hold from the player's Hustler release and
//! makes bin\hustler.exe from the player's copy of the game. It prints what RecompLauncher reads: `progress <0..1> <what>`,
//! `wrong-input <id> <why>`, and why it failed as the last line.
//!
//! `Rum --get`: the launcher's own download of those files ([`get`]), as a program of its own so that the window stays free.
//! `--prepare --download` does that first, too (RecompLauncher passes it on when the player has ticked it).

use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::launcher::{PROGRAM, Paths, resolve_game};
use crate::{more, sys};

/// What is needed of Hustler's release: a file of its `bin`, or a folder there. The first two have to be there.
pub const PARTS: [&str; 5] = ["render.pack", "D3D12", "render.pipelines", "streamline", "dlss"];
const NEEDED: [&str; 2] = ["render.pack", r"D3D12\D3D12Core.dll"];

/// Where they come from: CoinToss's own release on GitHub, its size and its SHA-256 as GitHub says it.
const FROM: &str = "https://github.com/codyrainy1/hustler-by-cointoss/releases/download/v1.0.0/hustler-by-cointoss-avx2.zip";
const SIZE: u64 = 675_580_172;
const SHA256: &str = "662caa699d75d9871f93dc970776c170d1ae6034d136503060fdb843e0950581";
/// What the download and what is unpacked of it take together, with some room.
const ROOM: u64 = 2 << 30;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Why it cannot go on, and whose fault it is: an input's id, or nobody's.
type Failed = (Option<&'static str>, String);

/// The `bin` with Hustler's files in the folder the player chose: there, in its `bin`, or one folder deeper (as some unpack).
fn hustler_bin(chosen: &Path) -> Option<PathBuf> {
    let deeper = std::fs::read_dir(chosen).into_iter().flatten().flatten().map(|e| e.path().join("bin"));
    [chosen.join("bin"), chosen.to_owned()].into_iter().chain(deeper).find(|dir| NEEDED.iter().all(|file| dir.join(file).is_file()))
}

/// Copies a file or a folder. A file that is there is left as it is: nothing of the player's is written over. Each is whole or not there.
/// `take`: it is moved (from the same drive), so that it does not take its room twice.
fn copy(from: &Path, to: &Path, take: bool) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()), take)?;
        }
        return Ok(());
    }
    if to.exists() {
        return Ok(());
    }
    if take {
        return std::fs::rename(from, to);
    }
    let new = PathBuf::from(format!("{}.new", to.display()));
    std::fs::copy(from, &new).and_then(|_| std::fs::rename(&new, to)).inspect_err(|_| drop(std::fs::remove_file(&new)))
}

/// A program of Windows' own, without a window.
pub(crate) fn windows(name: &str) -> Command {
    let folder = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    let mut command = Command::new(folder.join("System32").join(name));
    command.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    command
}

/// A file's SHA-256 (certutil: its answer is in the language of Windows, the sum stands on a line of its own).
fn sum(file: &Path) -> Option<String> {
    let said = windows("certutil.exe").arg("-hashfile").arg(file).arg("SHA256").output().ok()?;
    let lines = String::from_utf8_lossy(&said.stdout).into_owned();
    lines.lines().map(|l| l.replace(' ', "").trim().to_ascii_lowercase()).find(|l| l.len() == 64 && l.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// `url` into the file `zip`, compared; what was downloaded before it broke off is gone on with. `most`: how far that is of the whole job.
pub(crate) fn fetch(zip: &Path, url: &str, size: u64, sha256: &str, most: f64) -> Result<(), String> {
    let have = || std::fs::metadata(zip).map_or(0, |m| m.len());
    if have() > size {
        let _ = std::fs::remove_file(zip);
    }
    if have() < size {
        let mut curl = windows("curl.exe");
        curl.args(["--location", "--fail", "--silent", "--show-error", "--retry", "5", "--connect-timeout", "20", "--continue-at", "-", "--output"]);
        let mut curl = curl.arg(zip).arg(url).stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().map_err(|e| format!("Windows' curl.exe could not be started: {e}"))?;
        let mut said = None;
        let ended = loop {
            let percent = have() * 100 / size;
            if said.replace(percent) != Some(percent) {
                println!("progress {:.2} {} of {} MB downloaded", most * percent as f64 / 100.0, have() >> 20, size >> 20);
                let _ = std::io::stdout().flush();
            }
            match curl.try_wait() {
                Ok(None) => std::thread::sleep(Duration::from_millis(500)),
                Ok(Some(ended)) => break ended.success(),
                Err(_) => break false,
            }
        };
        if !ended {
            return Err("The download stopped. Check your internet connection and press Download again: it goes on where it was.".into());
        }
    }
    println!("progress {:.2} The download is checked", most + 0.01);
    if sum(zip).as_deref() != Some(sha256) {
        let _ = std::fs::remove_file(zip);
        return Err("The download is not the file it should be, so it was deleted. Press Download again.".into());
    }
    Ok(())
}

/// Hustler's files, downloaded, compared and put into bin. What was downloaded before it broke off is gone on with.
fn get(paths: &Paths, url: &str, size: u64, sha256: &str) -> Result<(), String> {
    let folder = paths.root.join("launcher-data").join("download");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{} could not be made: {e}", folder.display()))?;
    // (Two at once would write into one file. Windows lets go of it when this ends, however it does.)
    let lock = std::fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(0).open(folder.join("lock"));
    let _lock = lock.map_err(|_| "It is being downloaded already. Wait a moment, then try again.".to_owned())?;
    let zip = folder.join("hustler.zip");
    let have = || std::fs::metadata(&zip).map_or(0, |m| m.len());
    if more::free_bytes(&paths.root).is_some_and(|free| free + have() < ROOM) {
        return Err("There is not enough room: RUM's drive needs 2 GB free for this.".into());
    }
    fetch(&zip, url, size, sha256, 0.9)?;
    println!("progress 0.93 The files are unpacked");
    let new = folder.join("new");
    let _ = std::fs::remove_dir_all(&new);
    std::fs::create_dir_all(&new).map_err(|e| format!("{} could not be made: {e}", new.display()))?;
    // (`m`: without the files' times. A drive in exFAT refuses that zip's, of 1980, and tar calls each a failure.)
    let unpacked = windows("tar.exe").arg("-xmf").arg(&zip).arg("-C").arg(&new).args(PARTS.map(|part| format!("bin/{part}"))).status();
    if !unpacked.is_ok_and(|code| code.success()) {
        return Err("The download could not be unpacked. Is there 2 GB free on RUM's drive?".into());
    }
    for part in PARTS {
        copy(&new.join("bin").join(part), &paths.bin.join(part), true).map_err(|e| format!("{part} could not be put into bin: {e}"))?;
    }
    let _ = std::fs::remove_dir_all(&new);
    let _ = std::fs::remove_file(&zip);
    println!("progress 1 Ready");
    Ok(())
}

/// Intel's two files for frame generation, from Intel's own pages: name, size, SHA-256.
const INTELS: [(&str, u64, &str); 2] = [
    ("libxess_fg.dll", 22_957_432, "ec5e0c65e075570c6ede72618bb666d0be0c2e10b2ea9762c0fe8cb8e375ab27"),
    ("libxell.dll", 415_368, "d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7"),
];

fn get_intels(paths: &Paths) -> Result<(), String> {
    let folder = paths.bin.join("xess");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{} could not be made: {e}", folder.display()))?;
    for (name, size, sha256) in INTELS.into_iter().filter(|file| !folder.join(file.0).is_file()) {
        // (Under its own name only once it is whole and compared.)
        let new = folder.join(format!("{name}.new"));
        fetch(&new, &format!("https://raw.githubusercontent.com/intel/xess/v3.0.2/bin/{name}"), size, sha256, 0.9)?;
        std::fs::rename(&new, folder.join(name)).map_err(|e| format!("{name} could not be put into bin\\xess: {e}"))?;
    }
    println!("progress 1 Ready");
    Ok(())
}

/// [`get`] as a program: its exit code. Why it failed is the last line. `intels`: Intel's files, too.
pub fn run_get(paths: &Paths, intels: bool) -> i32 {
    let there = PARTS.iter().all(|part| paths.bin.join(part).exists());
    let got = if there { Ok(()) } else { get(paths, FROM, SIZE, SHA256) };
    match got.and_then(|()| if intels { get_intels(paths) } else { Ok(()) }) {
        Ok(()) => 0,
        Err(why) => {
            println!("{why}");
            1
        }
    }
}

fn prepare(paths: &Paths, game: &str, hustler: Option<&str>, download: bool) -> Result<(), Failed> {
    let nobody = |why: String| (None, why);
    let game = resolve_game(game).map_err(|_| (Some("game"), format!("There is no {PROGRAM} in that folder. Choose the folder of your copy that has it.")))?;
    let here = || NEEDED.iter().all(|file| paths.bin.join(file).is_file());
    if !here() && download {
        get(paths, FROM, SIZE, SHA256).map_err(nobody)?;
    }
    if !here() {
        let why = "There is no bin\\render.pack in that folder. Unpack CoinToss's Hustler release v1.0.0 and choose its folder.";
        let from = hustler.and_then(|dir| hustler_bin(Path::new(dir))).ok_or((Some("hustler"), why.to_owned()))?;
        for (i, part) in PARTS.iter().enumerate().filter(|(_, part)| from.join(part).exists()) {
            println!("progress {:.2} Copying {part}", 0.1 + 0.15 * i as f32);
            copy(&from.join(part), &paths.bin.join(part), false).map_err(|e| nobody(format!("{part} could not be copied: {e}")))?;
        }
    }
    std::fs::write(&paths.game_file, sys::to_console(&format!("{}\r\n", game.display()))).map_err(|e| nobody(format!("game-dir.txt could not be written: {e}")))?;
    // What bin\hustler.exe was made from. Made again without need, it would have every shader compiled again.
    let program = game.join(PROGRAM);
    let marks = || [&paths.exe, &program, &paths.builder].map(|file| more::mark_of(file).unwrap_or_default()).join(" ");
    let stamp = paths.root.join("launcher-data").join("prepared.txt");
    if paths.exe.is_file() && std::fs::read_to_string(&stamp).is_ok_and(|made| made == marks()) {
        println!("progress 1 Already built");
        return Ok(());
    }
    println!("progress 0.9 Making the game's PC program from your copy");
    let _ = std::fs::remove_file(&stamp);
    let code = Command::new(&paths.builder).arg("pc-program").args([&program, &paths.exe]).arg("d137").status();
    let code = code.map_err(|e| nobody(format!("bin\\hustler_builder.exe could not be started: {e}")))?;
    if !code.success() || !paths.exe.is_file() {
        return Err(nobody("bin\\hustler.exe could not be made. RUM needs the Xbox Series build 1.0.2.1 of the game.".into()));
    }
    std::fs::create_dir_all(paths.root.join("launcher-data")).and_then(|()| std::fs::write(&stamp, marks())).map_err(|e| nobody(format!("launcher-data could not be written: {e}")))?;
    println!("progress 1 Ready");
    Ok(())
}

/// The whole step: its exit code.
pub fn run(paths: &Paths, args: &[String]) -> i32 {
    let value = |name: &str| args.iter().find_map(|a| a.strip_prefix(name)).filter(|v| !v.is_empty());
    match prepare(paths, value("--game=").unwrap_or_default(), value("--hustler="), args.iter().any(|a| a == "--download")) {
        Ok(()) => 0,
        Err((input, why)) => {
            match input {
                Some(id) => println!("wrong-input {id} {why}"),
                None => println!("{why}"),
            }
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A download from a file beside it: broken off, wrong, and right. What is there already stays as it is.
    #[test]
    fn a_download_goes_on_is_compared_and_lands_in_bin() {
        let root = std::env::temp_dir().join(format!("rum-get-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let from = root.join("from");
        for (part, text) in [("render.pack", "pack"), ("render.pipelines", "list"), (r"D3D12\D3D12Core.dll", "core"), (r"dlss\nvngx_dlss.dll", "theirs"), (r"streamline\sl.interposer.dll", "sl"), ("hustler.exe", "not wanted")] {
            let file = from.join("bin").join(part);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let zip = root.join("release.zip");
        assert!(windows("tar.exe").args(["-a", "-cf"]).arg(&zip).arg("-C").arg(&from).arg("bin").status().unwrap().success());
        let (bytes, right) = (std::fs::read(&zip).unwrap(), sum(&zip).unwrap());
        let paths = Paths::find(Some(root.join("rum")));
        std::fs::create_dir_all(paths.bin.join("dlss")).unwrap();
        std::fs::write(paths.bin.join("dlss").join("nvngx_dlss.dll"), "mine").unwrap();
        let (url, size) = (format!("file:///{}", zip.display().to_string().replace('\\', "/")), bytes.len() as u64);
        let half = paths.root.join("launcher-data").join("download").join("hustler.zip");
        // Not what it should be: it goes, and bin stays as it was.
        assert!(get(&paths, &url, size, &"0".repeat(64)).unwrap_err().contains("deleted"));
        assert!(!half.exists() && !paths.bin.join("render.pack").exists());
        // Nothing to be had.
        assert!(get(&paths, "file:///Z:/nowhere/rum.zip", size, &right).unwrap_err().contains("stopped"));
        // Broken off half way: it goes on.
        std::fs::write(&half, &bytes[..bytes.len() / 2]).unwrap();
        get(&paths, &url, size, &right).unwrap();
        let read = |file: &str| std::fs::read_to_string(paths.bin.join(file)).unwrap_or_default();
        assert_eq!((read("render.pack"), read(r"D3D12\D3D12Core.dll"), read(r"dlss\nvngx_dlss.dll")), ("pack".into(), "core".into(), "mine".into()));
        assert!(!half.exists() && !paths.bin.join("hustler.exe").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn it_takes_hustlers_files_and_says_which_folder_is_wrong() {
        let dir = std::env::temp_dir().join(format!("rum-prepare-{}", std::process::id()));
        let (root, game, hustler) = (dir.join("rum"), dir.join("game"), dir.join("chosen"));
        let theirs = hustler.join("release").join("bin");
        for d in [&root.join("bin"), &game, &theirs.join("D3D12"), &theirs.join("dlss")] {
            std::fs::create_dir_all(d).unwrap();
        }
        let paths = Paths::find(Some(root.clone()));
        let text = |p: &Path| p.display().to_string();
        let run = |game: &Path, hustler: &Path| prepare(&paths, &text(game), Some(&text(hustler)), false).unwrap_err().0;
        assert_eq!(run(&game, &hustler), Some("game"));
        std::fs::write(game.join(PROGRAM), "x").unwrap();
        std::fs::write(theirs.join("render.pack"), "pack").unwrap();
        assert_eq!(run(&game, &hustler), Some("hustler"));
        std::fs::write(theirs.join("D3D12").join("D3D12Core.dll"), "core").unwrap();
        std::fs::write(theirs.join("dlss").join("nvngx_dlss.dll"), "theirs").unwrap();
        // The player's own library stays.
        std::fs::create_dir_all(root.join("bin").join("dlss")).unwrap();
        std::fs::write(root.join("bin").join("dlss").join("nvngx_dlss.dll"), "mine").unwrap();
        // (There is no builder here: everything before it is done.)
        assert_eq!(run(&game, &hustler), None);
        let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();
        assert_eq!((read(r"bin\render.pack"), read(r"bin\D3D12\D3D12Core.dll"), read(r"bin\dlss\nvngx_dlss.dll")), ("pack".into(), "core".into(), "mine".into()));
        assert_eq!(read("game-dir.txt").trim(), text(&game));
        // Built already: nothing is started, and Hustler's folder is not needed any more.
        std::fs::write(&paths.exe, "exe").unwrap();
        std::fs::write(&paths.builder, "builder").unwrap();
        std::fs::create_dir_all(root.join("launcher-data")).unwrap();
        let marks = [&paths.exe, &game.join(PROGRAM), &paths.builder].map(|f| more::mark_of(f).unwrap()).join(" ");
        std::fs::write(root.join("launcher-data").join("prepared.txt"), marks).unwrap();
        assert!(prepare(&paths, &text(&game), None, false).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
