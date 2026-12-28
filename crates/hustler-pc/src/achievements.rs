//! What the player has achieved.
//!
//! The game counts it itself, in a table of its own, and would tell the console's online service, which is not there. Nothing of the game is changed for
//! this: once a second the table is read. What was more than ever before is kept beside the saves (`achievements.txt`: a number and a percentage in
//! each line, as larp-more-better and LarpCity have it).
//!
//! The names and texts, the sound and the quiet first minute are larp-more-better's (GPL-3.0, git.gtahub.pk/larp-more-better/larp-more-better); the
//! names are not the game's own.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};

use crate::{panels, settings};

pub(crate) struct One {
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    /// It says something of the story before it is unlocked.
    pub(crate) hidden: bool,
}

const fn one(name: &'static str, about: &'static str, hidden: bool) -> One {
    One { name, about, hidden }
}

const MANY: usize = 55;
/// In the order of the game's table. The first is for all the others.
pub(crate) const ALL: [One; MANY] = [
    one("King of Leonida", "Unlock all 54 others.", false),
    one("Keys Arrival", "Complete the opening story sequence in Leonida.", true),
    one("Fresh Out of Parole", "Reunite and establish a foothold on the coast.", true),
    one("First Score", "Pull off your first major job together.", true),
    one("Vice Lights", "Reach the Vice City chapter of the story.", true),
    one("Low Tide, High Stakes", "Finish the Grassrivers story arc.", true),
    one("Port Authority", "Complete the Port Gellhorn story chapter.", true),
    one("Into the Hills", "Complete the Mount Kalaga story chapter.", true),
    one("Neon Fallout", "Survive the mid-story turning point.", true),
    one("All Bets In", "Complete the penultimate heist setup.", true),
    one("Heat Wave", "Escape the state-wide crackdown.", true),
    one("Point of No Return", "Lock in your plan for the final job.", true),
    one("Sunset Over Vice", "Complete the main story finale.", true),
    one("State Champion", "Reach 100% total game completion across Leonida.", false),
    one("Daredevil Circuit", "Complete all 250 stunt challenges across the state.", false),
    one("Jack of All Trades", "Try all 9 distinct recreation and side activity types.", false),
    one("Deadeye Discipline", "Clear all 42 shooting range drills.", false),
    one("Airspace Ace", "Win all 14 drone race courses.", false),
    one("Street Legend", "Finish first in 20 sanctioned street and off-road races.", false),
    one("Clean Getaway", "Lose a maximum-level police pursuit.", false),
    one("Two-Lane Drift", "Hold a clean continuous drift at high speed.", false),
    one("Full Throttle", "Reach top speed in a tuned performance car.", false),
    one("Coastal Flyer", "Pilot an aircraft cleanly under key bridges.", false),
    one("Deep Water", "Explore the reefs and wrecks off the Leonida Keys.", false),
    one("Local Legends", "Complete all 8 stranger storylines across Leonida.", false),
    one("Good Samaritan", "Step in to resolve a roadside world encounter.", false),
    one("Night Owl", "Visit a club and take in a full late-night set.", false),
    one("Inner Calm", "Discover and complete all 18 meditation spots.", false),
    one("Picture Perfect", "Capture and save a scenic shot with Photo Studio.", false),
    one("Full Deck", "Assemble all 3 collectible card sets.", false),
    one("Checked In Everywhere", "Log in at all 100 social check-in landmarks.", false),
    one("Challenge Accepted", "Complete 50 gameplay and mastery challenges.", false),
    one("Custom Ride", "Fully upgrade a personal vehicle at a mod shop.", false),
    one("Fresh Fit", "Assemble a custom outfit across every apparel slot.", false),
    one("Motorhead", "Drive 100 unique vehicle models across Leonida.", false),
    one("Open Water", "Cross the channel on a personal watercraft.", false),
    one("Swamp Runner", "Navigate the wetlands at speed in an airboat.", false),
    one("Backcountry Tracker", "Observe rare wildlife in the northern wilds.", false),
    one("Silent Approach", "Clear an enemy compound without tripping an alarm.", false),
    one("Vault Cracker", "Crack all 5 regional bank vaults.", false),
    one("High Roller", "Win a big payout at a local wagering venue.", false),
    one("Cartographer", "Reveal all 52 map regions across Leonida.", false),
    one("Turf Cleared", "Shut down all 9 rival gang operations.", false),
    one("Partner Sync", "Execute a seamless dual-character takedown.", false),
    one("Bounty Hunter", "Bring in a high-value bail target alive.", false),
    one("Off the Grid", "Evade search helicopters from the wilderness.", true),
    one("Urban Legend", "Uncover a hidden Leonida urban myth encounter.", true),
    one("Crossroads", "Reach 500 cumulative world reputation choices.", false),
    one("Air Support", "Land a helicopter on a downtown skyscraper pad.", false),
    one("Precision Driver", "Finish a timed point-to-point run with zero collisions.", false),
    one("Arsenal Ready", "Customize a full loadout with optics and grips.", false),
    one("Dirty Money", "Collect 250,000 in marked bills.", false),
    one("Big Spender", "Spend 100,000 across shops and services.", false),
    one("Real Estate Mogul", "Acquire all 8 purchasable garages.", false),
    one("Scooter Duo", "Cruise 10 miles alongside your partner on scooters.", false),
];

/// The game's table: where it is, and how far apart its entries are. In each: its place in the table, its number for the online service, and how much of it
/// is done, in hundredths.
const TABLE: usize = 0x713_4028;
const EACH: usize = 0x28;
const PLACE: usize = 0x0c;
const NUMBER: usize = 0x10;
const PERCENT: usize = 0x14;
/// How far the game is with its service. From 3 on it counts, though the service said nothing.
const STATE: usize = 0x7ef_ff30;

/// Whoever comes with a game that is far along is not told of everything in it, for this long.
const QUIET: Duration = Duration::from_secs(60);

/// How much of each was done at best.
static BEST: Mutex<[u8; MANY]> = Mutex::new([0; MANY]);

pub(crate) fn best() -> [u8; MANY] {
    *BEST.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The number the service has for one of them.
fn number(place: usize) -> u32 {
    if place == 0 { 1000 } else { place as u32 }
}

/// Begins to look.
///
/// # Safety
/// `base` is where the program of the build we know is mapped, for as long as the process runs.
pub(crate) unsafe fn install(base: usize, data: &Path) {
    let file = data.join("achievements.txt");
    let first = match std::fs::read_to_string(&file) {
        Ok(text) => {
            *BEST.lock().unwrap_or_else(PoisonError::into_inner) = read(&text);
            false
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        // (What cannot be read is not written over.)
        Err(e) => return tracing::warn!("achievements: not counted, for {} cannot be read: {e}", file.display()),
    };
    // SAFETY: the caller's promise.
    let looks = move || unsafe { look(base, file, first) };
    if let Err(e) = std::thread::Builder::new().name("pc-achievements".into()).spawn(looks) {
        tracing::warn!("achievements: not counted: {e}");
    }
}

unsafe fn look(base: usize, file: PathBuf, first: bool) {
    let (mut state, mut begun, mut unwritten) = (0, None, false);
    loop {
        std::thread::sleep(Duration::from_secs(1));
        // SAFETY: a number of the program's own data.
        let now = unsafe { ((base + STATE) as *const u32).read_volatile() };
        if std::mem::replace(&mut state, now) != now {
            tracing::info!("achievements: the game is at {now} with its service ({})", if now < 3 { "it does not count yet" } else { "it counts" });
        }
        // SAFETY: the caller's promise.
        let Some(table) = (unsafe { table(base + TABLE) }) else { continue };
        let mut best = best();
        let (new, more) = take(&mut best, &table);
        if more {
            *BEST.lock().unwrap_or_else(PoisonError::into_inner) = best;
            unwritten = true;
        }
        if unwritten {
            // (Once a second until it goes: another program may have the file for a moment.)
            unwritten = write(&file, &best).inspect_err(|e| tracing::warn!("achievements: {} is not written: {e}", file.display())).is_err();
        }
        let quiet = first && more && begun.get_or_insert_with(Instant::now).elapsed() < QUIET;
        for &i in &new {
            tracing::info!("achievements: {} ({}) is unlocked{}", number(i), ALL[i].name, if quiet { ", as it was before" } else { "" });
        }
        let [seen, heard] = settings::achievements_tell();
        if !new.is_empty() && !quiet && seen {
            new.iter().for_each(|&i| panels::notice(ALL[i].name, ALL[i].about));
            if heard {
                chime();
            }
        }
    }
}

/// How much is done of each, as the game's table says; nothing as long as it is not filled in.
///
/// # Safety
/// Room for the table begins at `at`, and can be read.
unsafe fn table(at: usize) -> Option<[u8; MANY]> {
    let mut all = [0; MANY];
    for (i, percent) in all.iter_mut().enumerate() {
        // SAFETY: the caller's promise. (The game may write meanwhile: each is a number of its own.)
        let [place, of, done] = [PLACE, NUMBER, PERCENT].map(|field| unsafe { ((at + i * EACH + field) as *const u32).read_volatile() });
        if (place as usize, of) != (i, number(i)) || done > 100 {
            return None;
        }
        *percent = done as u8;
    }
    Some(all)
}

/// What is more than it was: which are unlocked by that, and whether there was any.
fn take(best: &mut [u8; MANY], now: &[u8; MANY]) -> (Vec<usize>, bool) {
    let before = *best;
    for (best, &now) in best.iter_mut().zip(now) {
        *best = now.max(*best);
    }
    // (The game gives the first one only to whom the service says has all the others.)
    if best[1..].iter().all(|&percent| percent == 100) {
        best[0] = 100;
    }
    let new = (0..MANY).filter(|&i| best[i] == 100 && before[i] < 100).collect();
    (new, *best != before)
}

fn read(text: &str) -> [u8; MANY] {
    let mut best = [0; MANY];
    for line in text.lines() {
        let mut words = line.split_whitespace().map(str::parse::<u32>);
        let (Some(Ok(of)), Some(Ok(percent))) = (words.next(), words.next()) else { continue };
        if let Some(i) = (0..MANY).find(|&i| number(i) == of) {
            best[i] = best[i].max(percent.min(100) as u8);
        }
    }
    best
}

fn write(file: &Path, best: &[u8; MANY]) -> std::io::Result<()> {
    let text: String = best.iter().enumerate().filter(|&(_, &percent)| percent > 0).map(|(i, percent)| format!("{}\t{percent}\r\n", number(i))).collect();
    let beside = file.with_extension("new");
    std::fs::write(&beside, text)?;
    std::fs::rename(&beside, file)
}

/// Two notes, a fifth apart. (It waits until they are over: whoever calls has the time.)
fn chime() {
    let wave = wave();
    // SAFETY: a whole sound, which is there until the call is over.
    unsafe { PlaySoundW(wave.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_SYNC | SND_NODEFAULT) };
}

/// The chime as a WAV: one channel, 16 bits.
fn wave() -> Vec<u8> {
    const RATE: u32 = 44_100;
    const LONG: f32 = 0.68;
    const LOUD: f32 = 0.24;
    // When each begins, how high it is, how loud, and how fast it is gone.
    const NOTES: [[f32; 4]; 4] = [[0.0, 523.25, 0.55, 7.5], [0.0, 1046.5, 0.16, 11.0], [0.11, 783.99, 0.65, 5.2], [0.11, 1567.98, 0.18, 8.5]];
    let samples = (RATE as f32 * LONG) as u32;
    let mut wave = Vec::with_capacity(44 + samples as usize * 2);
    let mut number = |n: u32| wave.extend(n.to_le_bytes());
    // "RIFF", "WAVE", "fmt ": plain samples, one channel; two bytes each, 16 bits; "data".
    [0x4646_4952, 36 + samples * 2, 0x4556_4157, 0x2074_6d66, 16, 1 | 1 << 16, RATE, RATE * 2, 2 | 16 << 16, 0x6174_6164, samples * 2].into_iter().for_each(&mut number);
    for i in 0..samples {
        let t = i as f32 / RATE as f32;
        let note = |[from, high, loud, gone]: [f32; 4]| {
            let t = (t - from).max(0.0);
            (std::f32::consts::TAU * high * t).sin() * loud * (t / 0.007).min(1.0) * (-gone * t).exp()
        };
        let end = ((LONG - t) / 0.04).clamp(0.0, 1.0);
        wave.extend(((NOTES.map(note).iter().sum::<f32>() * LOUD * end * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    wave
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_achieved_stays_and_is_new_once() {
        let mut best = read("1\t100\n14 7\r\n1000\t0\n# x\n99\t100\n30\t4000\n");
        assert_eq!((best[1], best[14], best[30], best.iter().filter(|&&p| p > 0).count()), (100, 7, 100, 3));
        let mut now = [0; MANY];
        // (Another save, with less of one and more of another.)
        (now[14], now[2], now[3]) = (3, 100, 40);
        assert_eq!(take(&mut best, &now), (vec![2], true));
        assert_eq!((best[14], best[3]), (7, 40));
        assert_eq!(take(&mut best, &now), (vec![], false));
        // All the others make the first.
        now = [100; MANY];
        now[0] = 0;
        assert_eq!(take(&mut best, &now).0.first(), Some(&0));
        let file = std::env::temp_dir().join(format!("hustler-achievements-{}.txt", std::process::id()));
        write(&file, &best).unwrap();
        assert_eq!(read(&std::fs::read_to_string(&file).unwrap()), best);
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn the_games_table_counts_only_once_it_is_filled_in() {
        let mut room = vec![0u32; MANY * EACH / 4];
        // SAFETY: as much room as the table has.
        let read = |room: &[u32]| unsafe { table(room.as_ptr() as usize) };
        assert_eq!(read(&room), None);
        for i in 0..MANY {
            (room[i * EACH / 4 + PLACE / 4], room[i * EACH / 4 + NUMBER / 4], room[i * EACH / 4 + PERCENT / 4]) = (i as u32, number(i), i as u32);
        }
        assert_eq!(read(&room), Some(std::array::from_fn(|i| i as u8)));
        room[7 * EACH / 4 + PERCENT / 4] = 101;
        assert_eq!(read(&room), None);
    }

    /// `HUSTLER_TEST_PROGRAM=<the game's exe>`: the function that fills in the table begins as it does in the build the addresses are of.
    #[test]
    #[ignore = "needs the game's program"]
    fn the_table_is_the_programs() {
        let file = std::fs::read(std::env::var_os("HUSTLER_TEST_PROGRAM").expect("HUSTLER_TEST_PROGRAM")).unwrap();
        let info = larp_pe::ImageInfo::parse(&file).unwrap();
        let at = |rva: usize| {
            let section = info.sections.iter().find(|s| (s.rva..s.rva + s.virtual_size).contains(&(rva as u32))).unwrap();
            section.file_offset as usize + rva - section.rva as usize
        };
        let points = |lea: usize| lea + 7 + i32::from_le_bytes(file[at(lea) + 3..at(lea) + 7].try_into().unwrap()) as usize;
        // The first two entries, the number of the first, and where each number goes.
        assert_eq!([0x596_0ac4, 0x596_0ae6].map(points), [TABLE, TABLE + EACH]);
        assert_eq!(file[at(0x596_0acd)..][..6], [0x41, 0xb8, 0xe8, 0x03, 0, 0]);
        assert_eq!(file[at(0x1c8_1fb4)..][..7], [0x89, 0x51, PLACE as u8, 0x44, 0x89, 0x41, NUMBER as u8]);
        assert_eq!(file[at(0x19b_ba9b)..][..3], [0x89, 0x41, PERCENT as u8]);
        // `cmp dword ptr [state], 3`
        let state = at(0x55a_a1a0);
        assert_eq!((&file[state..][..2], file[state + 6]), (&[0x83, 0x3d][..], 3));
        assert_eq!(0x55a_a1a7 + i32::from_le_bytes(file[state + 2..][..4].try_into().unwrap()) as usize, STATE);
    }

    #[test]
    fn the_chime_is_a_whole_sound_that_is_not_too_loud() {
        let wave = wave();
        assert_eq!((&wave[..4], &wave[8..16], &wave[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        let size = |at: usize| u32::from_le_bytes(wave[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((size(4) + 8, size(40) + 44), (wave.len(), wave.len()));
        let loudest = wave[44..].chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs()).max().unwrap();
        assert!((3000..12000).contains(&loudest), "{loudest}");
    }
}
