//! The launcher in the player's language. Everything is said in English; where it is drawn or measured (theme.rs), [`of`] puts the other
//! language in its place. `lang/<tag>.txt` has a line for each sentence: the English one, a tab, the other. `{0}` in both is what differs
//! (a number, a name). What has no line stays English. Files and settings are always written in English.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::LazyLock;

use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::core::PWSTR;

const FILES: [(&str, &str); 4] = [
    ("es", include_str!("../lang/es.txt")),
    ("pt-BR", include_str!("../lang/pt-BR.txt")),
    ("fr", include_str!("../lang/fr.txt")),
    ("de", include_str!("../lang/de.txt")),
];

/// A text with places for what differs: what stands before, between and behind them, and the other language's.
struct Form {
    pieces: Vec<&'static str>,
    to: &'static str,
}

struct Table {
    plain: HashMap<&'static str, &'static str>,
    /// Those that say the most first.
    forms: Vec<Form>,
}

struct Now {
    at: Option<usize>,
    table: Option<Table>,
    known: HashMap<String, Rc<str>>,
    /// What had no line and the text it is in, for the file `RUM_TEXTS` names.
    without: BTreeSet<String>,
}

thread_local! {
    static NOW: RefCell<Now> = RefCell::new(Now { at: None, table: None, known: HashMap::new(), without: BTreeSet::new() });
}

static TEXTS: LazyLock<Option<std::ffi::OsString>> = LazyLock::new(|| std::env::var_os("RUM_TEXTS"));

/// Which of [`FILES`] a language's tag means (`es-MX`: Spanish).
fn find(tag: &str) -> Option<usize> {
    let tag = tag.trim().replace('_', "-").to_ascii_lowercase();
    let first = tag.split(['-', '.', '@']).next()?.to_owned();
    FILES.iter().position(|(t, _)| t.to_ascii_lowercase().split('-').next() == Some(&*first))
}

/// The first language of Windows', if there is a file for it.
fn windows() -> Option<usize> {
    let (mut count, mut size) = (0, 0);
    let mut names = [0u16; 512];
    // SAFETY: a plain question, with room for the answer and how much there is.
    unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut size).ok()?;
        if size as usize > names.len() {
            return None;
        }
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, Some(PWSTR(names.as_mut_ptr())), &mut size).ok()?;
    }
    find(&String::from_utf16_lossy(names.split(|&c| c == 0).next()?))
}

/// The language as the settings say it (`default`: `LARP_LANGUAGE`, else Windows').
pub fn set(tag: &str) {
    static USUAL: LazyLock<Option<usize>> = LazyLock::new(|| match std::env::var("LARP_LANGUAGE") {
        Ok(tag) if !tag.trim().is_empty() && !["auto", "system"].contains(&&*tag.to_ascii_lowercase()) => find(&tag),
        _ => windows(),
    });
    let at = if ["", "default", "auto"].contains(&tag) { *USUAL } else { find(tag) };
    NOW.with_borrow_mut(|now| {
        if now.at != at {
            (now.at, now.table) = (at, at.map(|i| Table::of(FILES[i].1)));
            now.known.clear();
        }
    });
}

/// `text` in the language that is set.
pub fn of(text: &str) -> Rc<str> {
    NOW.with_borrow_mut(|now| {
        let Some(table) = &now.table else { return text.into() };
        if let Some(known) = now.known.get(text) {
            return known.clone();
        }
        let said: Rc<str> = table.say(text, 0, &mut now.without).into();
        // (Numbers that run make new texts all the time.)
        if now.known.len() > 4096 {
            now.known.clear();
        }
        now.known.insert(text.to_owned(), said.clone());
        said
    })
}

pub fn asked() -> bool {
    TEXTS.is_some()
}

/// Writes what had no line, if somebody asked for it.
pub fn told() {
    if let Some(path) = &*TEXTS {
        let all = NOW.with_borrow(|now| now.without.iter().map(|t| t.replace('\n', "\\n") + "\n").collect::<String>());
        let _ = std::fs::write(path, all);
    }
}

/// `{0}` and the like in `text`: what stands around them, and their numbers.
fn pieces(text: &'static str) -> (Vec<&'static str>, Vec<usize>) {
    let (mut around, mut numbers, mut from, mut at) = (vec![], vec![], 0, 0);
    while let Some(open) = text[at..].find('{').map(|i| at + i) {
        at = open + 1;
        if let Some((n, end)) = text[at..].find('}').and_then(|i| Some((text[at..at + i].parse().ok()?, at + i + 1))) {
            around.push(&text[from..open]);
            numbers.push(n);
            (from, at) = (end, end);
        }
    }
    around.push(&text[from..]);
    (around, numbers)
}

fn letters(text: &str) -> usize {
    text.chars().filter(|c| c.is_alphabetic()).count()
}

impl Form {
    /// What `text` has in the places, if it is of this form.
    fn read<'a>(&self, text: &'a str) -> Option<Vec<&'a str>> {
        let (last, first) = (self.pieces.last()?, self.pieces.first()?);
        let mut rest = text.strip_prefix(first)?.strip_suffix(last)?;
        let mut there = vec![];
        for piece in &self.pieces[1..self.pieces.len() - 1] {
            let at = rest.find(piece)?;
            there.push(&rest[..at]);
            rest = &rest[at + piece.len()..];
        }
        there.push(rest);
        // (A short form would else fit half of all texts.)
        let own = self.pieces.iter().map(|p| letters(p)).sum::<usize>();
        let short = own < 12;
        // ("{0} of {1}" is for numbers, not for "Jack of All Trades".)
        if own < 4 && there.iter().any(|t| !t.starts_with(|c: char| c.is_ascii_digit())) {
            return None;
        }
        (!there.iter().any(|t| t.is_empty() || t.contains(". ") || short && t.len() > 40)).then_some(there)
    }
}

impl Table {
    fn of(file: &'static str) -> Table {
        let mut table = Table { plain: HashMap::new(), forms: vec![] };
        for (from, to) in file.lines().filter_map(|l| l.split_once('\t')) {
            let (pieces, places) = pieces(from);
            if places.is_empty() {
                table.plain.insert(from, to);
            } else {
                table.forms.push(Form { pieces, to });
            }
        }
        table.forms.sort_by_key(|f| std::cmp::Reverse(f.pieces.iter().map(|p| p.len()).sum::<usize>()));
        table
    }

    fn whole(&self, text: &str, deep: u8, without: &mut BTreeSet<String>) -> Option<String> {
        if letters(text) == 0 {
            return Some(text.to_owned());
        }
        if let Some(to) = self.plain.get(text) {
            return Some((*to).to_owned());
        }
        // (Values have their first letter made large: "High" for "high".)
        let capital = |of: &str, large: bool| {
            let mut c = of.chars();
            c.next().map_or_else(String::new, |f| if large { f.to_uppercase().chain(c).collect() } else { f.to_lowercase().chain(c).collect() })
        };
        if let Some(to) = self.plain.get(&*capital(text, false)) {
            return Some(capital(to, true));
        }
        if deep > 2 {
            return None;
        }
        let (form, there) = self.forms.iter().find_map(|f| Some((f, f.read(text)?)))?;
        let (around, numbers) = pieces(form.to);
        let mut said = around[0].to_owned();
        for (n, behind) in numbers.into_iter().zip(&around[1..]) {
            said += &self.say(there.get(n).copied().unwrap_or_default(), deep + 1, without);
            said += behind;
        }
        Some(said)
    }

    /// The whole, or else its sentences, as many together as there is a line for.
    fn say(&self, text: &str, deep: u8, without: &mut BTreeSet<String>) -> String {
        if let Some(said) = self.whole(text, deep, without) {
            return said;
        }
        let bare = text.trim_matches(' ');
        if bare.len() < text.len() {
            return text.replacen(bare, &self.say(bare, deep, without), 1);
        }
        // Where one may end, and where the next begins.
        let mut ends: Vec<(usize, usize)> = vec![];
        for (i, _) in text.char_indices() {
            let (before, rest) = text.split_at(i);
            if rest.starts_with(" \u{b7} ") {
                ends.push((i, i + 4));
            } else if rest.starts_with('\n') || rest.starts_with(' ') && before.ends_with(['.', '!', '?', ':', ';', ',']) {
                ends.push((i, i + 1));
            }
        }
        ends.push((text.len(), text.len()));
        let (mut said, mut from) = (String::new(), 0);
        while from < text.len() {
            let mut later = ends.iter().filter(|(end, _)| *end > from);
            let &(end, next) = later.next().expect("the text's end");
            let found = ends.iter().rev().filter(|(end, _)| *end > from && !(from == 0 && *end == text.len())).find_map(|&(end, next)| {
                let part = &text[from..end];
                // (What a comma or the like ends may stand without it.)
                let bare = part.strip_suffix([',', ':', ';']);
                self.whole(part, deep + 1, without).or_else(|| Some(self.plain.get(bare?)?.to_string() + &part[part.len() - 1..])).map(|said| (said, end, next))
            });
            let (part, end, next) = found.unwrap_or_else(|| {
                if TEXTS.is_some() {
                    without.insert(format!("{}\t{text}", &text[from..end]));
                }
                (text[from..end].to_owned(), end, next)
            });
            said += &part;
            said += &text[end..next];
            from = next.max(end);
        }
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_said_by_its_line_its_form_or_its_sentences() {
        let t = Table::of("Saved.\tGesichert.\nhigh\thoch\nOn\tAn\n{0} of {1} GB\t{1} GB, davon {0}\nIt is set to {0}.\tEs steht auf {0}.\n");
        let say = |text: &str| t.say(text, 0, &mut BTreeSet::new());
        assert_eq!(say("Saved."), "Gesichert.");
        assert_eq!(say("It is set to On."), "Es steht auf An.");
        assert_eq!(say("High"), "Hoch");
        assert_eq!(say("3 of 8 GB"), "8 GB, davon 3");
        assert_eq!(say("Saved. It is set to 30. Nobody knows this. Saved."), "Gesichert. Es steht auf 30. Nobody knows this. Gesichert.");
        assert_eq!(say("On \u{b7} C:\\Games\\On \u{b7} On"), "An \u{b7} C:\\Games\\On \u{b7} An");
        assert_eq!((say(""), say("12 %"), say("\u{201c}\u{e9}")), (String::new(), "12 %".into(), "\u{201c}\u{e9}".into()));
    }

    #[test]
    fn all_languages_have_every_line_with_the_same_places() {
        let lines = |file: &'static str| -> Vec<(&str, &str)> { file.lines().map(|l| l.split_once('\t').unwrap_or_else(|| panic!("no tab: {l}"))).collect() };
        let first: Vec<&str> = lines(FILES[0].1).into_iter().map(|(from, _)| from).collect();
        assert_eq!(first.iter().collect::<BTreeSet<_>>().len(), first.len(), "a line twice");
        for (tag, file) in FILES {
            let all = lines(file);
            assert_eq!(all.iter().map(|(from, _)| *from).collect::<Vec<_>>(), first, "{tag}");
            for (from, to) in all {
                let places = |text| pieces(text).1.into_iter().collect::<BTreeSet<_>>();
                assert!(!to.is_empty() && places(from) == places(to), "{tag}: {from} | {to}");
                assert!(letters(&pieces(from).0.concat()) > 0, "{tag}: {from} fits anything");
            }
        }
    }

    #[test]
    fn values_with_numbers_are_said_too() {
        let t = Table::of(FILES[0].1);
        assert_eq!(t.say(" of 6.8 GB", 0, &mut BTreeSet::new()), " de 6.8 GB");
        assert_eq!(t.say("Jack of All Trades", 0, &mut BTreeSet::new()), "Jack of All Trades");
        assert_eq!(t.say("105 degrees", 0, &mut BTreeSet::new()), "105 grados");
        assert_eq!(t.say("Off: no blur.", 0, &mut BTreeSet::new()), "Desactivado: sin desenfoque.");
    }

    #[test]
    fn a_tag_finds_its_file() {
        let tag = |t| find(t).map(|i| FILES[i].0);
        assert_eq!([tag("es-MX"), tag("pt"), tag("de_AT"), tag("fr"), tag("en-US"), tag("")], [Some("es"), Some("pt-BR"), Some("de"), Some("fr"), None, None]);
    }
}
