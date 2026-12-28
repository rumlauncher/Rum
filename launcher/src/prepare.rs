//! `Rum --prepare --game=<folder> [--hustler=<folder>]`: what a first start needs, without a window, for launchers such as
//! RecompLauncher (`recomplauncher.json`). It copies what this package may not hold from the player's Hustler release and
//! makes bin\hustler.exe from the player's copy of the game. It prints what RecompLauncher reads: `progress <0..1> <what>`,
//! `wrong-input <id> <why>`, and why it failed as the last line.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::launcher::{PROGRAM, Paths, resolve_game};
use crate::{more, sys};

/// What is needed of Hustler's release: a file of its `bin`, or a folder there. The first two have to be there.
const PARTS: [&str; 5] = ["render.pack", "D3D12", "render.pipelines", "streamline", "dlss"];
const NEEDED: [&str; 2] = ["render.pack", r"D3D12\D3D12Core.dll"];

/// Why it cannot go on, and whose fault it is: an input's id, or nobody's.
type Failed = (Option<&'static str>, String);

/// The `bin` with Hustler's files in the folder the player chose: there, in its `bin`, or one folder deeper (as some unpack).
fn hustler_bin(chosen: &Path) -> Option<PathBuf> {
    let deeper = std::fs::read_dir(chosen).into_iter().flatten().flatten().map(|e| e.path().join("bin"));
    [chosen.join("bin"), chosen.to_owned()].into_iter().chain(deeper).find(|dir| NEEDED.iter().all(|file| dir.join(file).is_file()))
}

/// Copies a file or a folder. A file that is there is left as it is: nothing of the player's is written over. Each is whole or not there.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if to.exists() {
        return Ok(());
    }
    let new = PathBuf::from(format!("{}.new", to.display()));
    std::fs::copy(from, &new).and_then(|_| std::fs::rename(&new, to)).inspect_err(|_| drop(std::fs::remove_file(&new)))
}

fn prepare(paths: &Paths, game: &str, hustler: Option<&str>) -> Result<(), Failed> {
    let nobody = |why: String| (None, why);
    let game = resolve_game(game).map_err(|_| (Some("game"), format!("There is no {PROGRAM} in that folder. Choose the folder of your copy that has it.")))?;
    if !NEEDED.iter().all(|file| paths.bin.join(file).is_file()) {
        let why = "There is no bin\\render.pack in that folder. Unpack CoinToss's Hustler release v1.0.0 and choose its folder.";
        let from = hustler.and_then(|dir| hustler_bin(Path::new(dir))).ok_or((Some("hustler"), why.to_owned()))?;
        for (i, part) in PARTS.iter().enumerate().filter(|(_, part)| from.join(part).exists()) {
            println!("progress {:.2} Copying {part}", 0.1 + 0.15 * i as f32);
            copy(&from.join(part), &paths.bin.join(part)).map_err(|e| nobody(format!("{part} could not be copied: {e}")))?;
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
        return Err(nobody("bin\\hustler.exe could not be made. Rum needs the Xbox Series build 1.0.2.1 of the game.".into()));
    }
    std::fs::create_dir_all(paths.root.join("launcher-data")).and_then(|()| std::fs::write(&stamp, marks())).map_err(|e| nobody(format!("launcher-data could not be written: {e}")))?;
    println!("progress 1 Ready");
    Ok(())
}

/// The whole step: its exit code.
pub fn run(paths: &Paths, args: &[String]) -> i32 {
    let value = |name: &str| args.iter().find_map(|a| a.strip_prefix(name)).filter(|v| !v.is_empty());
    match prepare(paths, value("--game=").unwrap_or_default(), value("--hustler=")) {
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
        let run = |game: &Path, hustler: &Path| prepare(&paths, &text(game), Some(&text(hustler))).unwrap_err().0;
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
        assert!(prepare(&paths, &text(&game), None).is_ok());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
