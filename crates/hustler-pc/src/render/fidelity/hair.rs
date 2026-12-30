//! Hair of strands one drawn pixel wide, and no blur over it close by, where Ray Reconstruction makes the picture.
//!
//! The engine draws no strand narrower than two pixels of its own picture, thins them out by an even pattern of dots, and blurs all hair behind its
//! upscaler, for the dots of that one. DLSS makes soft hair with small waves of it. So the two programs that do it are made here by the rules in
//! `larp-shader`, `emit/strands.rs`, which says where they are from (MochaMishu, trustno1-coder). They count for the whole run, as they are compiled
//! before play. Without Ray Reconstruction all stays as the title has it.
//!
//! `LARP_PC_RENDER_HAIR=game`: the title's own way with it, too.
use std::sync::OnceLock;

pub(super) fn narrow() -> bool {
    static GAMES: OnceLock<bool> = OnceLock::new();
    super::words::expected() && !*GAMES.get_or_init(|| as_the_game(std::env::var("LARP_PC_RENDER_HAIR").ok().as_deref()))
}

fn as_the_game(value: Option<&str>) -> bool {
    value.is_some_and(|v| ["game", "0", "off"].contains(&v.trim().to_ascii_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_word_brings_back_the_games_hair() {
        assert!(["game", " Game ", "0", "off"].into_iter().all(|v| super::as_the_game(Some(v))));
        assert!(![None, Some(""), Some("1")].into_iter().any(super::as_the_game));
    }
}
