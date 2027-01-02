//! `--feature-test <dir>`: every row of every page is worked through the window's own handler of clicks and keys
//! (`App::apply`), in a folder made for it (`<dir>\launcher-test`, see [`package`]), and after each step the file is read that
//! has to say it. What each step did is a line of `<dir>\launcher-test.tsv`; what is not as it has to be is printed, and the
//! exit code is 1 then. Nothing is started or opened: what would have been is checked instead.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::*;
use crate::launcher::{Ask, OFTEN_MISSING, PROGRAM, TITLE};
use crate::{game, ini, more};

/// A folder as the launcher finds it after a first start, with files that do nothing in the place of the programs. The
/// player's own folders are in there, too: `%LOCALAPPDATA%` is, for this process. (Called before there is another thread.)
pub fn package(dir: &Path) -> std::io::Result<PathBuf> {
    let dir = std::path::absolute(dir)?.join("launcher-test");
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    let root = dir.join("package");
    let data = dir.join("data").join(TITLE);
    let write = |at: PathBuf, text: &str| -> std::io::Result<()> {
        std::fs::create_dir_all(at.parent().unwrap_or(&dir))?;
        std::fs::write(at, text)
    };
    for file in ["hustler_builder.exe", "hustler.exe", "render.pack", "render.pipelines", "D3D12/D3D12Core.dll", "vcruntime140.dll", "dlss/nvngx_dlss.dll", "dlss/nvngx_dlssd.dll", "streamline/sl.interposer.dll"] {
        write(root.join("bin").join(file), "a file of the launcher's test")?;
    }
    write(root.join("bin").join("hustler_game.dll"), "a file of the launcher's test: LARP_PC_SETTLE")?;
    let game = dir.join("game");
    write(game.join(PROGRAM), "a file of the launcher's test")?;
    write(game.join(OFTEN_MISSING), "a file of the launcher's test")?;
    write(root.join("game-dir.txt"), &format!("{}\r\n", game.display()))?;
    write(root.join("options.ini"), &ini::TEMPLATE.replace('\n', "\r\n"))?;
    write(root.join("env.ini"), &format!("LARP_DATA_DIR = {}\r\nLARP_CACHE_DIR = {}\r\n", dir.join("data").display(), dir.join("cache").display()))?;
    write(root.join("bindings.ini"), "# The keys.\r\nEnabled = 1\r\nAimSensitivity = 0.0015\r\nJump = Space\r\n")?;
    write(root.join("logs").join("play.log"), "INFO a log of the launcher's test\r\n")?;
    write(data.join("settings.ini"), "; The game's settings.\r\n[picture]\r\nupscaler = default\r\n\r\n[controller]\r\nds_haptics = default\r\n")?;
    write(data.join("saves").join("slot"), "a save")?;
    write(dir.join("cache").join("pipelines").join("some"), "made again")?;
    // SAFETY: there is one thread yet.
    unsafe { std::env::set_var("LOCALAPPDATA", dir.join("local")) };
    Ok(root)
}

/// What was looked at, and what is not as it has to be.
#[derive(Default)]
struct Record {
    lines: String,
    wrong: Vec<String>,
    looked: usize,
}

impl Record {
    fn same(&mut self, what: &str, is: &str, should: &str) {
        self.holds(&format!("{what}: {is:?}{}", if is == should { String::new() } else { format!(", not {should:?}") }), is == should);
    }

    fn holds(&mut self, what: &str, fine: bool) {
        self.looked += 1;
        let _ = writeln!(self.lines, "{}\t{}", if fine { "ok" } else { "WRONG" }, what.replace(['\r', '\n'], " "));
        if !fine {
            self.wrong.push(what.to_owned());
        }
    }
}

impl App {
    /// What the file of a row says, in the row's words.
    fn in_file(&self, item: Item) -> String {
        match item {
            Item::Extra(i) => more::value_in(&self.l.paths.ini, ini::EXTRAS[i].key).unwrap_or_default(),
            Item::GameSet(i) => {
                let key = self.l.game_rows[usize::from(i)].key;
                let said = self.l.settings_ini().map(|file| more::read_settings(&file)).unwrap_or_default();
                let said = said.into_iter().find(|s| s.0 == key).map(|s| s.1).filter(|said| said != "default");
                said.unwrap_or_else(|| game::usual(key).filter(|_| key != "frame_rate").unwrap_or("default").to_owned())
            }
            // (Two files hold it: what it sets is read back out of them.)
            Item::CpuProfile => {
                let said = |file: &std::path::Path, key| more::value_in(file, key).unwrap_or_default();
                let queues = self.l.settings_ini().is_some_and(|file| said(&file, "async_compute") == "on");
                match (&*said(&self.l.paths.ini, "recording_threads"), queues) {
                    ("" | "default", false) => "auto".into(),
                    ("8", false) => "cores".into(),
                    ("5", true) => "game".into(),
                    _ => "custom".into(),
                }
            }
            Item::Console => {
                let state = std::fs::read_to_string(self.l.paths.root.join("launcher-data").join("state.ini")).unwrap_or_default();
                (if state.contains("console = s") { "s" } else if self.l.preset_in_use(crate::presets::PRO) { "pro" } else { "x" }).into()
            }
            Item::Updates => more::value_in(&self.l.data_dir().join("state.ini"), "vise_updates").unwrap_or_default(),
            Item::KeyOption(i) => self.l.bindings().and_then(|file| more::value_in(&file, more::KEY_OPTIONS[usize::from(i)].name)).unwrap_or_default(),
            _ => String::new(),
        }
    }

    fn said(&self) -> &str {
        self.l.note.as_ref().map_or("", |n| &n.0)
    }

    fn in_env(&self, name: &str) -> String {
        more::env_values(&self.l.paths.env).into_iter().rfind(|(n, _)| n == name).map(|(_, value)| value).unwrap_or_default()
    }

    /// Runs the checks; the exit code.
    pub(super) fn feature_checks(&mut self, ctx: &egui::Context, dir: &Path) -> i32 {
        let now = ctx.input(|i| i.time);
        let mut rec = Record::default();
        let act = |app: &mut App, a: Act| app.apply(vec![a], ctx, now);
        let test = self.l.paths.root.parent().map(Path::to_owned).unwrap_or_default();
        rec.same("ready", &format!("{:?}", self.l.ready()), &format!("{:?}", Ok::<_, String>(test.join("game"))));

        // 1. Every row of every page: each of its values, then back to its default.
        for (pi, page) in PAGES.iter().enumerate() {
            act(self, Act::Page(pi));
            let items: Vec<Item> = self.l.page_groups(page.name).into_iter().flat_map(|g| g.1).filter(|it| !matches!(it, Item::Switch(_))).collect();
            for item in items {
                let row = self.l.row(item);
                match row.control {
                    Control::Choice { key, values, .. } => {
                        for (j, (value, label)) in values.iter().enumerate() {
                            act(self, Act::Choose(item, j));
                            let what = format!("{}: {key} = {value}", page.name);
                            rec.same(&format!("{what}, shown"), &self.l.row(item).value, label);
                            rec.same(&format!("{what}, in the file"), &self.in_file(item), value);
                        }
                        act(self, Act::Reset(item));
                        rec.holds(&format!("{}: {key} back at its default ({})", page.name, self.l.row(item).value), self.l.row(item).is_default);
                    }
                    Control::Toggle(on) => {
                        act(self, Act::Step(item, 1));
                        rec.holds(&format!("{}: {} turned", page.name, row.label), matches!(self.l.row(item).control, Control::Toggle(is) if is != on));
                        act(self, Act::Reset(item));
                        rec.holds(&format!("{}: {} back", page.name, row.label), self.l.row(item).is_default);
                    }
                    _ => rec.holds(&format!("{}: {} ({}), {}", page.name, row.label, row.value, row.effect), !row.label.is_empty()),
                }
            }
        }
        // The switches go by their names: one that is set has another place.
        act(self, Act::Page(page("ADVANCED")));
        let names: Vec<&'static str> = self.l.switch_rows.iter().map(|r| r.name).collect();
        rec.holds(&format!("{} switches are offered", names.len()), names.len() > 5);
        for name in names {
            let of = |app: &App| app.l.switch_rows.iter().position(|r| r.name == name).map_or(Item::SwitchOther, |i| Item::Switch(i as u16));
            let values = self.l.choices(of(self)).map(|c| c.1).unwrap_or_default();
            for (j, (value, label)) in values.iter().enumerate().rev() {
                let item = of(self);
                act(self, Act::Choose(item, j));
                rec.same(&format!("{name} = {value}, in env.ini"), &self.in_env(name), value);
                rec.same(&format!("{name} = {value}, shown"), &self.l.row(of(self)).value, label);
            }
            rec.holds(&format!("{name} is not in env.ini any more"), more::env_values(&self.l.paths.env).iter().all(|(n, _)| n != name));
        }
        rec.holds("everything is at its default", self.l.preset_in_use(0) && self.l.game_rows.iter().all(|r| r.is_default()));

        // 2. The folders: Browse (the picker's answer given), Open, Default, Folder again, one that is refused.
        for (i, key) in FOLDER_KEYS.iter().enumerate() {
            let pick = test.join(format!("picked-{i}"));
            let _ = std::fs::create_dir_all(&pick);
            self.l.test_pick = Some(pick.clone());
            act(self, Act::Activate(Item::Folder(i)));
            rec.same(&format!("{key} chosen"), &self.in_env(key), &pick.display().to_string());
            rec.holds(&format!("{key}: its row says a folder"), matches!(self.l.row(Item::Folder(i)).control, Control::Folder { word: false, .. }));
            act(self, Act::OpenFolder(i));
            rec.same(&format!("{key} opened"), self.l.spawned.last().map_or("", |s| s), &format!("open {}", pick.display()));
            if i == 1 {
                rec.holds("the saves went along", pick.join(TITLE).join("saves").join("slot").is_file());
            }
            act(self, Act::FolderMode(i, false));
            rec.same(&format!("{key} as usual"), &self.in_env(key), "");
            act(self, Act::FolderMode(i, true));
            rec.same(&format!("{key} again"), &self.in_env(key), &pick.display().to_string());
            let tree = test.join("tree");
            let _ = std::fs::create_dir_all(tree.join("inside"));
            let _ = std::fs::write(tree.join(".larp-root"), "");
            self.l.test_pick = Some(tree.join("inside"));
            act(self, Act::Activate(Item::Folder(i)));
            rec.same(&format!("{key}: not in a source tree ({})", self.said()), &self.in_env(key), &pick.display().to_string());
        }

        // 3. The presets, then everything back (at the second click).
        for (i, p) in crate::presets::PRESETS.iter().enumerate() {
            act(self, Act::Activate(Item::Preset(i)));
            let on: Vec<usize> = (0..crate::presets::PRESETS.len()).filter(|&j| self.l.preset_in_use(j)).collect();
            rec.holds(&format!("{} is in use: {}", p.name, self.said()), on == [i] && p.series_s.is_none_or(|s| s == self.l.series_s));
        }
        act(self, Act::ResetAll);
        rec.holds("everything back: asked first", !self.l.preset_in_use(0));
        act(self, Act::ResetAll);
        rec.holds("everything is back", self.l.preset_in_use(0) && self.l.game_rows.iter().all(|r| r.is_default()));
        // The frame rate: any number, 0 for none, and what is no number left alone.
        for (text, value) in [("73", "73"), ("240", "240"), ("1000", "1000"), ("0", "1000"), ("x", "1000"), ("120", "default")] {
            act(self, Act::Rate(setting("frame_rate"), text.to_owned()));
            rec.same(&format!("a frame rate typed: {text}"), &self.in_file(setting("frame_rate")), value);
        }
        // A page back to its defaults: other pages and the folders stay.
        let (tearing, hdr, priority) = (extra("no_tearing"), setting("hdr"), extra("priority"));
        for item in [tearing, hdr, priority] {
            act(self, Act::Step(item, 1));
        }
        let display = page("DISPLAY");
        act(self, Act::ResetPage(display));
        rec.holds("a page back: asked first", !self.l.row(hdr).is_default);
        act(self, Act::ResetPage(display));
        rec.holds("a page is back, and no other", [tearing, hdr].iter().all(|&it| self.l.row(it).is_default) && !self.l.row(priority).is_default);
        act(self, Act::Reset(priority));

        // 4. A preset of the player's: saved, applied after a change, renamed, deleted.
        act(self, Act::Step(hdr, 1));
        self.l.prompt_done(Ask::ProfileNew, "Mine");
        act(self, Act::Reset(hdr));
        act(self, Act::Activate(Item::Profile(0)));
        rec.holds(&format!("a preset of the player's: {}", self.said()), !self.l.row(hdr).is_default);
        self.l.prompt_done(Ask::ProfileRename, "Mine: 2");
        rec.same("... renamed", &self.l.profiles.join(","), "Mine_ 2");
        act(self, Act::Activate(Item::ProfileDelete));
        rec.holds("... deleted: asked first", self.l.profiles.len() == 1);
        act(self, Act::Activate(Item::ProfileDelete));
        rec.holds("... deleted", self.l.profiles.is_empty());
        act(self, Act::Reset(hdr));

        // 5. What the buttons would start or open.
        let bin = |file: &str| self.l.paths.bin.join(file).display().to_string();
        let (exe, bin_dir) = (bin("hustler.exe"), self.l.paths.bin.display().to_string());
        let root = self.l.paths.root.clone();
        let under = |name: &str| format!("open {}", root.join(name).display());
        let started = |app: &mut App, a: Act| {
            let before = app.l.spawned.len();
            app.apply(vec![a], ctx, now);
            app.l.spawned.get(before..).unwrap_or_default().join(" | ")
        };
        let x = started(self, Act::Activate(Item::PlayX));
        rec.holds(&format!("Play: {x}"), x.contains("LARP_CONSOLE=series-x") && x.contains("-skipToIIS") && x.contains(&exe) && !x.contains(" | "));
        act(self, Act::Step(Item::SkipIntro, 1));
        let s = started(self, Act::Activate(Item::PlayS));
        rec.holds(&format!("Play as Series S, with the intro: {s}"), s.contains("LARP_CONSOLE=series-s") && !s.contains("-skipToIIS"));
        act(self, Act::Reset(Item::SkipIntro));
        let all = started(self, Act::Activate(Item::CompileAll));
        rec.holds(&format!("Compile: {all}"), all.contains("LARP_PC_RENDER_COMPILE="));
        for (item, opens) in [
            (Item::Log, under("logs\\play.log")),
            (Item::Logs, under("logs")),
            (Item::ZipLogs, under("logs")),
            (Item::EnvIni, under("env.ini")),
            (Item::KeysFile, under("bindings.ini")),
            (Item::ProfilesFolder, under("profiles")),
            (Item::BackupsFolder, under("launcher-data\\save-backups")),
            (Item::Runtime, format!("open {bin_dir}")),
            (Item::CacheOpen, format!("open {}", test.join("picked-0").display())),
        ] {
            let opened = started(self, Act::Activate(item));
            rec.same(&format!("{item:?}"), &opened, &opens);
        }
        let zip = std::fs::read_dir(root.join("logs")).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".zip"));
        rec.holds("the logs are in a zip", zip);
        act(self, Act::Activate(Item::BackupNow));
        rec.holds(&format!("the saves are copied: {}", self.said()), root.join("launcher-data").join("save-backups").read_dir().is_ok_and(|mut d| d.next().is_some()));
        // (Of a folder that the player chose for the cache only what the game made goes.)
        let [compiled, other] = ["picked-0/pipelines/some", "picked-0/somebody's"].map(|file| test.join(file));
        let _ = std::fs::create_dir_all(test.join("picked-0").join("pipelines"));
        let _ = (std::fs::write(&compiled, ""), std::fs::write(&other, ""));
        act(self, Act::Activate(Item::CacheClear));
        rec.holds("the cache: asked first", compiled.exists());
        act(self, Act::Activate(Item::CacheClear));
        rec.holds("the cache is empty, and nothing else is gone", !compiled.exists() && other.exists());
        // The game: the picker's answer, one that is something else, and what START.cmd reads then.
        self.l.test_pick = Some(PathBuf::from(&exe));
        act(self, Act::Activate(Item::Program));
        rec.holds(&format!("another program is refused: {}", self.said()), self.l.ready().is_ok() && self.said().contains(PROGRAM));
        let other = test.join("another copy");
        let _ = std::fs::create_dir_all(&other);
        let _ = std::fs::write(other.join(PROGRAM), "another");
        self.l.test_pick = Some(other.join(PROGRAM));
        act(self, Act::Activate(Item::Program));
        rec.same("game-dir.txt", &std::fs::read_to_string(&self.l.paths.game_file).unwrap_or_default(), &format!("{}\r\n", other.display()));
        // (That one has nothing but the program. A copy that is not whole is named, and may be played all the same.)
        let said = self.l.row(Item::Program).effect;
        rec.holds(&format!("a copy that is not whole: {said}"), said.contains(OFTEN_MISSING) && self.l.ready().is_ok());
        let missing = other.join(OFTEN_MISSING);
        let _ = missing.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(missing, "");
        let said = self.l.row(Item::Program).effect;
        rec.holds(&format!("... and a whole one: {said}"), said.ends_with("another copy"));

        for (n, (name, url, _)) in LINKS.iter().enumerate() {
            act(self, Act::Link(n));
            rec.holds(&format!("{name} opens its page"), self.l.spawned.last() == Some(&format!("open {url}")));
        }

        // The mods: one from its file, turned off and on, taken out at the second click.
        act(self, Act::Page(page("MODS")));
        let file = test.join("Some.asi");
        let _ = std::fs::write(&file, "uses ViceHook.dll");
        self.l.test_pick = Some(file);
        act(self, Act::Activate(Item::ModAdd));
        let its = root.join("mods").join("Some.asi");
        rec.holds(&format!("a mod is added: {}", self.said()), its.is_file() && self.l.row(Item::Mod(0)).fixed);
        act(self, Act::Step(Item::Mod(0), 1));
        rec.holds(&format!("... off: {}", self.said()), !its.exists() && root.join("mods").join("Some.asi.off").is_file());
        act(self, Act::Step(Item::Mod(0), 1));
        rec.holds(&format!("... on: {}", self.said()), its.is_file());
        act(self, Act::Activate(Item::Mod(0)));
        rec.holds(&format!("... removed: asked first: {}", self.said()), its.is_file());
        act(self, Act::Activate(Item::Mod(0)));
        rec.holds(&format!("... removed: {}", self.said()), !its.exists() && self.l.mods.is_empty());
        rec.same("the mods folder", &started(self, Act::Activate(Item::ModsFolder)), &under("mods"));

        // Several at once, as they are dropped: one that is no mod does not keep the others out.
        let [two, no] = ["Two.asi", "holiday.jpg"].map(|name| test.join(name));
        let _ = (std::fs::write(&two, "a mod"), std::fs::write(&no, "a picture"));
        self.l.add_mods(&[no, two]);
        let said = self.said();
        rec.holds(&format!("two dropped, one of them a mod: {said}"), self.l.mods.len() == 1 && said.contains("holiday.jpg: Not added") && said.contains("Two.asi added"));

        // 6. The status beside the window's buttons.
        rec.same("the status when all is ready", &format!("{:?}", self.status()), "None");
        let pack = self.l.paths.bin.join("render.pack");
        let away = pack.with_extension("away");
        let _ = std::fs::rename(&pack, &away);
        rec.holds(&format!("... without render.pack: {:?}", self.status()), self.status().is_some_and(|s| s.0.contains("Step 2")));
        let _ = std::fs::rename(&away, &pack);
        if let Some(playing) = self.l.title_dir().map(|dir| dir.join("playing")) {
            let held = more::held(&playing);
            self.l.reload();
            rec.holds(&format!("... while somebody plays: {:?}", self.status()), self.status().is_some_and(|s| s.0.contains("running")));
            let was = self.in_file(hdr);
            act(self, Act::Step(hdr, 1));
            rec.same("... no setting is written then", &self.in_file(hdr), &was);
            // (Let go but not deleted, as after a power cut: nobody plays.)
            drop(held);
            self.l.reload();
        }
        rec.same("... and after that", &format!("{:?}", self.status()), "None");

        let file = dir.join("launcher-test.tsv");
        if let Err(e) = std::fs::write(&file, &rec.lines) {
            eprintln!("{}: {e}", file.display());
            return 2;
        }
        println!("{} things looked at, {} of them wrong: {}", rec.looked, rec.wrong.len(), file.display());
        for wrong in &rec.wrong {
            println!("WRONG {wrong}");
        }
        i32::from(!rec.wrong.is_empty())
    }
}
