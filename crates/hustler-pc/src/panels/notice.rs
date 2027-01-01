//! Achievements on panels: one that was just unlocked, over the picture, and all of them on a page of the menu.
use super::menu::{Is, Item, Leaf};
use super::Pane;
use super::page::*;
use crate::achievements;

/// How long a notice is there, in seconds; when it is open and stands still, and when it begins to close.
pub(super) const LASTS: f32 = 6.0;
const OPEN: f32 = 1.45;
const CLOSES: f32 = LASTS - 0.62;
/// How long before its end it begins to close.
pub(super) const GOES: std::time::Duration = std::time::Duration::from_millis(620);
/// How high the card is, and how wide with nothing but the cup in it, and open.
const HIGH: f32 = 5.6;
const WIDE: f32 = 29.0;

/// How everything stands at one moment. (The motion is Tequila's, `overlay/trophy.rs`, GPL-3.0-or-later: a cup drops in, a card opens out of it, a light runs
/// over both, and it goes up again. The drawing is ours.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    /// Of the whole notice.
    pub(super) covers: f32,
    wide: f32,
    /// How far above its place it is.
    pub(super) away: f32,
    words: f32,
    cup: f32,
    /// How far a light has run over it.
    pub(super) shine: Option<f32>,
}

impl Pose {
    pub(super) fn at(t: f32) -> Pose {
        // From nought to one while the time goes from `a` to `b`.
        let part = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
        let slows = |x: f32| 1.0 - (1.0 - x).powi(3);
        let both = |x: f32| if x < 0.5 { 4.0 * x.powi(3) } else { 1.0 - (2.0 - 2.0 * x).powi(3) / 2.0 };
        // (A little too far, and back.)
        let back = |x: f32| 1.0 + 2.2 * (x - 1.0).powi(3) + 1.2 * (x - 1.0).powi(2);
        let (drop, up) = (part(0.0, 0.34), part(CLOSES + 0.36, LASTS));
        let open = both(part(0.30, 0.72)).min(1.0 - both(part(CLOSES + 0.06, CLOSES + 0.42)));
        Pose {
            covers: slows(part(0.0, 0.22)) * (1.0 - up),
            wide: HIGH + (WIDE - HIGH) * open,
            away: (1.0 - back(drop)) * 4.5 + up * up * 5.0,
            words: slows(part(0.50, 0.86)).min(1.0 - part(CLOSES, CLOSES + 0.16)),
            cup: if drop < 1.0 { 1.0 + 0.2 * (1.0 - drop) } else { 1.0 + 0.09 * (part(0.34, 0.62) * std::f32::consts::PI).sin() },
            shine: Some(part(0.78, OPEN)).filter(|x| (0.001..0.999).contains(x)),
        }
    }

    /// Whether nothing moves at that time.
    pub(super) fn still(t: f32) -> bool {
        (OPEN..CLOSES).contains(&t)
    }
}

/// What the player is told: what it is called, and more of it.
pub(super) fn page([name, about]: [&str; 2], pose: Pose) -> Page {
    let mut p = Page::wide(pose.wide);
    p.more(HIGH);
    let high = 3.9 * pose.cup;
    p.trophy([(HIGH - high) / 2.0; 2], high);
    if pose.words > 0.0 {
        let left = HIGH + 0.1 + 1.0 - pose.words;
        let seen = |colour: Colour| [0, 1, 2].map(|i| (f32::from(GROUND[i]) + (f32::from(colour[i]) - f32::from(GROUND[i])) * pose.words) as u8);
        let mut line = |y, height, text, how| p.words([left, y], [WIDE - HIGH - 1.1, height], text, how);
        line(0.6, 1.2, "Achievement unlocked", How::of(seen(ACCENT)).em(0.85).bold());
        line(1.8, 1.8, name, How::of(seen(TEXT)).em(1.3).bold());
        line(3.6, 1.4, about, How::of(seen(QUIET)).em(0.9));
    }
    p
}

/// The card as it is to be seen, in a pane that is as large at every moment: the sheet the graphics card reads it from serves for all of them, and none is made
/// while the game runs. As much as it covers, with the light on it; what is above the picture is cut off.
pub(super) fn placed(card: Pane, picture: u32, pose: Pose) -> Pane {
    let [wide, high] = card.size.map(|n| n as usize);
    let (em, margin) = (high as f32 / HIGH, card.at[1]);
    let size = [((WIDE * em).ceil() as usize).max(wide), high + 2 * margin as usize];
    let (left, down) = ((size[0] - wide) / 2, (margin as f32 - pose.away * em).round() as isize);
    let mut texels = vec![0; size[0] * size[1]];
    for (y, row) in card.texels.chunks_exact(wide).enumerate() {
        let Some(to) = usize::try_from(y as isize + down).ok().filter(|&to| to < size[1]) else { continue };
        for (x, (to, &t)) in texels[to * size[0] + left..].iter_mut().zip(row).enumerate() {
            let at = [x, y].map(|n| n as f32 / wide as f32);
            let light = pose.shine.map_or(0.0, |run| (1.0 - (at[0] + 0.35 * at[1] - (1.5 * run - 0.2)).abs() / 0.09).max(0.0) * 0.4);
            let part = |shift: u32| (t >> shift & 255) as f32;
            *to = [0, 8, 16, 24].into_iter().map(|shift| (((part(shift) + (part(24) - part(shift)) * light) * pose.covers).round() as u32) << shift).sum();
        }
    }
    let size = size.map(|n| n as u32);
    Pane { at: [picture.saturating_sub(size[0]) / 2, 0], size, texels }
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
    fn a_notice_drops_in_opens_stands_and_goes() {
        let [begins, falls, stands, late, gone] = [0.0, 0.2, 2.0, CLOSES - 0.01, LASTS].map(Pose::at);
        assert_eq!((begins.covers, begins.wide, gone.covers, gone.wide), (0.0, HIGH, 0.0, HIGH));
        assert!(falls.away.abs() < begins.away && begins.away > 4.0);
        assert!(stands == late && (stands.covers, stands.wide, stands.away, stands.words, stands.cup, stands.shine) == (1.0, WIDE, 0.0, 1.0, 1.0, None));
        assert!(Pose::still(2.0) && !Pose::still(1.0) && !Pose::still(LASTS - 0.1) && Pose::at(1.1).shine.is_some());
        // As large at every moment; above the picture at first, half of it covers half, and it lies at its place.
        let card = |wide: u32| Pane { at: [0, 10], size: [wide, 56], texels: vec![0xff80_4020; wide as usize * 56] };
        let all = [(56, Pose { covers: 0.5, ..begins }), (290, stands)].map(|(wide, pose)| placed(card(wide), 1920, pose));
        assert!(all.iter().all(|pane| (pane.at, pane.size, pane.texels.len()) == ([815, 0], [290, 76], 290 * 76)));
        assert_eq!((all[0].texels[145], all[0].texels[0], all[0].texels[290 * 40 + 145]), (0x8040_2010, 0, 0));
        assert_eq!((all[1].texels[290 * 9], all[1].texels[290 * 10], all[1].texels[290 * 66]), (0, 0xff80_4020, 0));
    }

    #[test]
    fn a_page_has_all_of_them_and_keeps_the_story_to_itself() {
        let leaf = leaf();
        assert_eq!(leaf.items.len(), 1 + achievements::ALL.len());
        assert_eq!((leaf.items[0].label, leaf.items[55].label), ("Unlocked", "Hidden"));
        assert!(leaf.items.iter().all(|item| item.label != "Sunset Over Vice" && !item.about.is_empty()));
        // `HUSTLER_TEST_PICTURES=<folder>`: how they look, each as its size and its texels.
        let Some(folder) = std::env::var_os("HUSTLER_TEST_PICTURES").map(std::path::PathBuf::from) else { return };
        let story = |t| page(["Low Tide, High Stakes", "Finish the Grassrivers story arc."], Pose::at(t));
        for (name, page) in [("notice", story(3.0)), ("notice-drops", story(0.2)), ("notice-opens", story(0.5)), ("menu", super::super::menu::Menu::new(vec![leaf]).page())] {
            let ([w, h], texels) = super::super::paint::paint(&page, 34.0).unwrap();
            let bytes: Vec<u8> = [w, h].into_iter().chain(texels).flat_map(u32::to_le_bytes).collect();
            std::fs::write(folder.join(name), bytes).unwrap();
        }
    }
}
