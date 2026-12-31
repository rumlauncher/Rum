//! "Save game" in the F10 menu: asks the game to save by itself, as it does between missions, and says whether a save came of it.
//!
//! Asked on the game's own script thread ([`super::natives`]); the answer comes from where its saves are written (`system/saves.rs`), so "saved" is a file that is there.
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::world::World;

/// What is told how it went.
type Answer = Box<dyn FnOnce(Result<String, String>) + Send>;

struct Asked {
    answer: Answer,
    /// Since when the game has been at it.
    since: Option<Instant>,
}

static ASKED: Mutex<Option<Asked>> = Mutex::new(None);
/// The game's saves are called so (`SARC0015`); its settings go the same way under other names.
const OF_A_SAVE: &str = "SARC";
/// After so long without a file it did not work.
const AT_MOST: Duration = Duration::from_secs(20);

/// The player wants the game to save.
pub(crate) fn ask(answer: Answer) -> Result<(), String> {
    if !super::natives::placed() {
        return Err("Not possible here: the log says why (\"save from the menu\").".into());
    }
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    if asked.as_ref().and_then(|a| a.since).is_some_and(|since| since.elapsed() < AT_MOST) {
        return Err("The game is still saving.".into());
    }
    *asked = Some(Asked { answer, since: None });
    Ok(())
}

/// Once a frame, on the game's script thread.
pub(super) fn tick(playing: bool, world: &dyn World) {
    let Ok(mut asked) = ASKED.try_lock() else { return };
    let no = match asked.as_mut() {
        None => return,
        Some(Asked { since: Some(since), .. }) if since.elapsed() < AT_MOST => return,
        Some(Asked { since: Some(_), .. }) => "No save came within 20 seconds. Try again after the mission.",
        Some(_) if !playing => "Nothing to save yet: load a game first.",
        Some(a) => {
            if world.save() {
                tracing::info!("save from the menu: the game was asked");
                a.since = Some(Instant::now());
                return;
            }
            "The game does not save right now. Try again in a moment, or after the mission."
        }
    };
    let told = asked.take();
    drop(asked);
    tracing::info!("save from the menu: {no}");
    if let Some(a) = told {
        (a.answer)(Err(no.into()));
    }
}

/// The game has written `name`, or could not.
pub(crate) fn written(name: &str, done: bool) {
    if !name.rsplit('/').next().is_some_and(|name| name.starts_with(OF_A_SAVE)) {
        return;
    }
    let told = ASKED.lock().unwrap_or_else(PoisonError::into_inner).take_if(|a| a.since.is_some());
    if let Some(a) = told {
        (a.answer)(if done { Ok("Saved.".into()) } else { Err("The save could not be written: the log says why.".into()) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, channel};

    struct Game(bool);
    impl World for Game {
        fn player(&self) -> super::super::world::Ped {
            [0; 2]
        }
        fn coords(&self, _: super::super::world::Ped) -> [f32; 3] {
            [0.0; 3]
        }
        fn request_collision(&self, _: [f32; 3]) {}
        fn max_wanted_level(&self, _: i32) {}
        fn invincible(&self, _: super::super::world::Ped, _: bool) {}
        fn save(&self) -> bool {
            self.0
        }
    }

    fn asks() -> Receiver<Result<String, String>> {
        let (say, heard) = channel();
        *ASKED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Asked { answer: Box::new(move |went| say.send(went).unwrap()), since: None });
        heard
    }

    #[test]
    fn saved_is_said_only_of_a_file_that_is_there() {
        // Without the hook the menu says so at once. (Another test may have placed it.)
        assert!(crate::scene::natives::placed() || ask(Box::new(|_| ())).is_err());
        // One the game wrote before it was asked is not ours, and neither are its settings.
        let heard = asks();
        written("user/SARC0015", true);
        tick(true, &Game(true));
        written("user/SettingsProfileSettings", true);
        assert!(heard.try_recv().is_err());
        written("user/SARC0015", true);
        assert_eq!(heard.try_recv().unwrap(), Ok("Saved.".into()));
        // No for an answer; not playing yet; a disk that is full.
        let heard = asks();
        tick(true, &Game(false));
        assert!(heard.try_recv().unwrap().is_err());
        let heard = asks();
        tick(false, &Game(true));
        assert!(heard.try_recv().unwrap().is_err());
        let heard = asks();
        tick(true, &Game(true));
        written("SARC0000", false);
        assert!(heard.try_recv().unwrap().is_err() && ASKED.lock().unwrap().is_none());
    }
}
