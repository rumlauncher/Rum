//! The mods on a page of the menu, each on or off. They are loaded before the game begins, so a change counts from the next start on.
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use super::menu::{Is, Item, Leaf};
use crate::mods;

/// What a row of a mod is called for the menu, and the mod's own name. (The menu's keys and labels are there for good: each is made once.)
static NAMES: Mutex<BTreeMap<String, [&'static str; 2]>> = Mutex::new(BTreeMap::new());

fn names(of: &str) -> [&'static str; 2] {
    let mut all = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    *all.entry(of.to_owned()).or_insert_with(|| [format!("mod {of}"), of.to_owned()].map(|text| &*text.leak()))
}

fn rows(all: &[mods::Kept], none: bool) -> Vec<Item> {
    let shown = |about: &str, value: &str| Item { key: "mods", label: "Mods", about: about.into(), when: None, usual: false, asks: None, is: Is::Shown(value.into()) };
    if none {
        return vec![shown("Load mods is off in the launcher (Mods): the game started without any.", "off")];
    }
    if all.is_empty() {
        return vec![shown("There are none. The launcher's page Mods adds them.", "none")];
    }
    let row = |k: &mods::Kept| {
        let [key, label] = names(&k.name);
        let about = match k.name.as_str() {
            "Kerosene" => "The mod menu, by ACDevkit. In the game F4 opens it.",
            "VISE" => "Runs bigger mods and adds a mod menu (press Insert). By letilav0.",
            "KZIOX REAL" => "Changes how the game looks: light, nights, rain, water and roads. Costs about 6 % of your fps. Needs VISE. Shift+K opens its settings. By Kziox.",
            "Vice Living" => "A life and business sim on the phone: buy homes, run shops, keep pets, a crime career. Needs VISE. By pictoe.",
            "Vice Fixes" => "Lying prone, first person, sprinting indoors, more trunk space. Its switches are in the game's Settings. Needs VISE. By ttolerantss.",
            "leaveret's QoL" => "More map markers, a wider map zoom, a quicker minimap and a clock. Needs VISE. By leaveret.",
            "ViceHook" => "What many mods run on. Off, those do nothing.",
            name if name.starts_with("Multiplayer") => "Free roam with others. F8 opens the servers. Off, the game is your own story.",
            _ => "One of your mods folder.",
        };
        let of = ["Off", "On"].map(str::to_owned).to_vec();
        Item { key, label, about: about.into(), when: Some("From the next start on."), usual: false, asks: None, is: Is::One { of, at: usize::from(k.on) } }
    };
    all.iter().map(row).collect()
}

pub(super) fn leaf() -> Leaf {
    Leaf { name: "Mods", items: rows(&mods::kept(), mods::none_wanted()) }
}

/// Whether `key` is a mod's.
pub(super) fn has(key: &str) -> bool {
    NAMES.lock().unwrap_or_else(PoisonError::into_inner).values().any(|of| of[0] == key)
}

pub(super) fn set(key: &str, to: usize) -> Result<(), String> {
    let name = NAMES.lock().unwrap_or_else(PoisonError::into_inner).values().find(|of| of[0] == key).map(|of| of[1]);
    mods::turn(name.ok_or_else(|| format!("there is no `{key}`"))?, to == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_the_mods_or_says_why_there_are_none() {
        assert_eq!((rows(&[], false)[0].is.clone(), rows(&[], true)[0].is.clone()), (Is::Shown("none".into()), Is::Shown("off".into())));
        let [key, label] = names("Some mod of a test");
        assert_eq!((label, names("Some mod of a test")), ("Some mod of a test", [key, label]));
        assert!(has(key) && !has("upscaler_mode") && !has("mods"));
    }
}
