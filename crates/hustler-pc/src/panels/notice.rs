//! Achievements on panels: one that was just unlocked, over the picture, and all of them on a page of the menu.
use super::menu::{Is, Item, Leaf};
use super::page::*;
use crate::achievements;

/// What the player is told: what it is called, and more of it.
pub(super) fn page([name, about]: [&str; 2]) -> Page {
    const WIDTH: f32 = 25.0;
    const LEFT: f32 = 1.5;
    let mut p = Page::wide(WIDTH);
    p.more(5.6);
    p.fill([0.55, 0.8], [0.25, 4.0], ACCENT);
    let mut line = |y, height, text, how| p.words([LEFT, y], [WIDTH - LEFT - 1.0, height], text, how);
    line(0.6, 1.2, "Achievement unlocked", How::of(ACCENT).em(0.85).bold());
    line(1.8, 1.8, name, How::of(TEXT).em(1.3).bold());
    line(3.6, 1.4, about, How::of(QUIET).em(0.9));
    p
}

/// All of them, with how far the player is.
pub(super) fn leaf() -> Leaf {
    let row = |label, about: &str, value| Item { key: "achievement", label, about: about.into(), when: None, usual: false, asks: None, is: Is::Shown(value) };
    let best = achievements::best();
    let unlocked = best.iter().filter(|&&percent| percent == 100).count();
    let all = row("Unlocked", "Counted while you play, and kept beside your saves. Names and texts are from larp-more-better, not the game's own.", format!("{unlocked} of {}", best.len()));
    let one = |(of, &percent): (&achievements::One, &u8)| match percent {
        100 => row(of.name, of.about, "unlocked".into()),
        _ if of.hidden => row("Hidden", "Part of the story. It is shown once it is unlocked.", "locked".into()),
        0 => row(of.name, of.about, "locked".into()),
        _ => row(of.name, of.about, format!("{percent}%")),
    };
    let mut items: Vec<_> = std::iter::once(all).chain(achievements::ALL.iter().zip(&best).map(one)).collect();
    items.sort_by_key(|item| item.label == "Hidden");
    Leaf { name: "Achievements", items }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_all_of_them_and_keeps_the_story_to_itself() {
        let leaf = leaf();
        assert_eq!(leaf.items.len(), 1 + achievements::ALL.len());
        assert_eq!((leaf.items[0].label, leaf.items[55].label), ("Unlocked", "Hidden"));
        assert!(leaf.items.iter().all(|item| item.label != "Sunset Over Vice" && !item.about.is_empty()));
        // `HUSTLER_TEST_PICTURES=<folder>`: how they look, each as its size and its texels.
        let Some(folder) = std::env::var_os("HUSTLER_TEST_PICTURES").map(std::path::PathBuf::from) else { return };
        let story = page(["Low Tide, High Stakes", "Finish the Grassrivers story arc."]);
        for (name, page) in [("notice", story), ("menu", super::super::menu::Menu::new(vec![leaf]).page())] {
            let ([w, h], texels) = super::super::paint::paint(&page, 17.0).unwrap();
            let bytes: Vec<u8> = [w, h].into_iter().chain(texels).flat_map(u32::to_le_bytes).collect();
            std::fs::write(folder.join(name), bytes).unwrap();
        }
    }
}
