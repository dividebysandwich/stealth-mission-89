use std::collections::{BTreeMap, BTreeSet};

use super::*;

fn ids(l: Language) -> BTreeMap<String, BTreeSet<String>> {
    let mut map = BTreeMap::new();
    for (id, vars) in messages(l) {
        assert!(map.insert(id.clone(), vars).is_none(), "{}: {id} twice", l.code());
    }
    map
}

/// Every language has every English message, nothing English lacks, no variable that English
/// does not pass, and English's keys.
#[test]
fn every_language_is_complete() {
    let en = ids(Language::En);
    assert!(!en.is_empty());
    let mut problems = Vec::new();
    for l in Language::ALL.into_iter().skip(1) {
        let other = ids(l);
        if other.is_empty() {
            continue;
        }
        for id in en.keys().filter(|id| !other.contains_key(*id)) {
            problems.push(format!("{}: {id} missing", l.code()));
        }
        for (id, vars) in &other {
            match en.get(id) {
                None => problems.push(format!("{}: {id} is not in English", l.code())),
                Some(en_vars) => {
                    for v in vars.difference(en_vars) {
                        problems.push(format!("{}: {id} uses {v}, English does not", l.code()));
                    }
                    for k in en_vars.difference(vars).filter(|v| v.starts_with(keys::FUNCTION)) {
                        problems.push(format!("{}: {id} lacks English's {{ {k} }}", l.code()));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// Messages that may name a key by its letter: read by letter, not by position, it is the same
/// on every layout, and it can't be rebound.
const KEYS_BY_LETTER: &[&str] = &["livery-mirror-note"];

/// The names of the modifier keys in the texts.
const MODIFIERS: &[&str] = &[
    "Alt", "AltGr", "Ctrl", "RCtrl", "Strg", "Shift", "Maj", "Umschalt", "Mayús", "Maiusc",
    "Skift", "Vaihto",
];

/// A key written by hand in a text: after a modifier or a plus ("Shift + Z", "Alt M"), a row of
/// three letters or more ("W A S D", "W/S/A/D"), a symbol in parentheses ("(\\)"), or an English
/// "key M", "press M".
fn written_key(text: &str) -> Option<String> {
    let text = text.replace('+', " + ").replace('/', " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    let bare = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    // A letter or digit alone, but for what a language writes onto it ("X로만").
    let character = |w: &str| {
        let w = bare(w);
        let mut chars = w.chars();
        let alone = chars.next().is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        alone && chars.next().is_none_or(|c| c >= '\u{1100}')
    };
    let symbol = |w: &str| w.len() == 1 && w.starts_with(|c: char| c.is_ascii_punctuation());
    for (i, pair) in words.windows(2).enumerate() {
        let (before, key) = (bare(pair[0]), pair[1]);
        let held = MODIFIERS.contains(&before.as_str()) && character(key);
        let plus = pair[0] == "+"
            && i > 0
            && words[i - 1].ends_with(char::is_alphabetic)
            && (character(key) || symbol(key) && !["{", "-"].contains(&key));
        let named = ["key", "keys", "press"].contains(&before.to_lowercase().as_str())
            && character(key)
            && bare(key) != "A";
        if held || plus || named {
            return Some(format!("{} {key}", pair[0]));
        }
    }
    let mut row = Vec::new();
    for w in &words {
        if character(w) && w.starts_with(|c: char| c.is_ascii_uppercase()) {
            row.push(*w);
            if row.len() >= 3 {
                return Some(row.join(" "));
            }
            if w.len() == 1 {
                continue;
            }
        }
        row.clear();
    }
    words.iter().find_map(|w| {
        let inside = w.strip_prefix('(')?.split_once(')')?.0;
        (symbol(inside)).then(|| format!("({inside})"))
    })
}

/// No text names a key by hand: its letter is wrong on another keyboard layout, and once the
/// player has bound another key.
#[test]
fn no_key_is_written_by_hand() {
    for text in [
        "TIME and Shift + Z change it",
        "Maj + Z / Maj + X",
        "Press Alt M to fly",
        "Alt + , flies",
        "Fly it with W A S D, Shift: faster",
        "Free camera: W/S/A/D/Q/E",
        "TIME 버튼과 Shift + X로만",
        "the radio menu (\\) gives",
        "the other side (key M)",
    ] {
        assert!(written_key(text).is_some(), "{text}");
    }
    for text in [
        "Manual trim: Alt + arrow keys, Alt + Home centres it",
        "also Alt Enter or F11",
        "HUD mode AIR (A/A), A/G, NAV",
        "PRESS A KEY...",
        "Zoom + / -",
        "Shift + { KEY(\"TimeAccel\") }",
        "the radio menu ({ KEY(\"RadioMenu\") }) gives",
    ] {
        assert_eq!(written_key(text), None, "{text}");
    }
    let mut problems = Vec::new();
    for (lang, file, text) in FILES {
        let mut id = "";
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.starts_with('#')) {
            if !line.starts_with([' ', '}'])
                && let Some((name, _)) = line.split_once(" =")
            {
                id = name;
            }
            if let Some(key) = written_key(line).filter(|_| !KEYS_BY_LETTER.contains(&id)) {
                problems.push(format!("{lang}/{file}:{}: {id}: \"{key}\"", n + 1));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} keys written by hand. Name the action instead, as in {{ KEY(\"RadioMenu\") }} \
         (assets/i18n/README.md, Keys):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// A text shows the keys the game gave last, also where it was made before.
#[test]
fn texts_show_the_keys() {
    let text = || tr_in(Language::En, "loadout-wingmen.facts");
    let give = |key: &str| set_keys([("RadioMenu".to_string(), key.to_string())].into());
    assert!(text().contains("the radio menu (RadioMenu)"));
    give("*");
    assert!(text().contains("the radio menu (*)"));
    assert!(tr_lines_in(Language::En, "loadout-wingmen.facts")[0].contains("(*)"));
    give("F5");
    assert!(text().contains("the radio menu (F5)"));
    assert!(tr_lines_in(Language::En, "loadout-wingmen.facts")[0].contains("(F5)"));
}

/// Every language offered has its files.
#[test]
fn every_language_is_translated() {
    for l in Language::ALL {
        assert!(!messages(l).is_empty(), "{}: no translation", l.code());
    }
}

/// The texts drawn with the flight font in a Latin language fold to ASCII without "?".
#[test]
fn flight_texts_fold_to_ascii() {
    for l in Language::ALL.into_iter().filter(|l| l.latin()) {
        for (id, _) in messages(l).into_iter().filter(|(id, _)| id.starts_with("hud-")) {
            let s = tr_in(l, &id);
            assert!(!ascii_upper(s).contains('?') || s.contains('?'), "{}: {id}: {s}", l.code());
        }
    }
}

#[test]
fn parse_codes_and_locales() {
    assert_eq!(Language::parse("fr"), Some(Language::Fr));
    assert_eq!(Language::parse("fr-CA"), Some(Language::Fr));
    assert_eq!(Language::parse("de_DE.UTF-8"), Some(Language::De));
    assert_eq!(Language::parse("pt"), Some(Language::PtBr));
    assert_eq!(Language::parse("PT-br"), Some(Language::PtBr));
    assert_eq!(Language::parse("pseudo"), Some(Language::Pseudo));
    assert_eq!(Language::parse("ja-JP"), Some(Language::Ja));
    assert_eq!(Language::parse("zh-CN"), Some(Language::Zh));
    assert_eq!(Language::parse("ko-KR"), Some(Language::Ko));
    assert_eq!(Language::parse("ar-EG"), None);
    for l in Language::EVERY {
        assert_eq!(Language::parse(l.code()), Some(l));
    }
    let json = serde_json::to_string(&Language::PtBr).unwrap();
    assert_eq!(json, "\"pt-BR\"");
    assert_eq!(serde_json::from_str::<Language>(&json).unwrap(), Language::PtBr);
    assert_eq!(serde_json::from_str::<Language>("\"xx\"").unwrap(), Language::En);
}

#[test]
fn messages_arguments_and_fallback() {
    assert_eq!(tr_in(Language::En, "language"), "Language");
    assert_eq!(tr_in(Language::Fr, "language"), "Langue");
    assert_eq!(tr_in(Language::Fr, "no-such-message"), "no-such-message");
    // No isolation marks around the arguments.
    let s = t_in!(Language::En, "i18n-test-count", n = 1);
    assert_eq!(s, "1 hit");
    assert_eq!(t_in!(Language::En, "i18n-test-count", n = 3), "3 hits");
    assert_eq!(t_in!(Language::Fr, "i18n-test-count", n = 3), "3 impacts");
    assert_eq!(tr_lines_in(Language::En, "i18n-test-lines"), ["First line", "Second line"]);
    assert_ne!(tr_in(Language::Pseudo, "language"), "Language");
}

#[test]
fn texts_translate_where_shown_and_read_old_saves() {
    let t = text!("i18n-test-count", n = 2);
    assert_eq!(t.tr_in(Language::En), "2 hits");
    assert_eq!(t.tr_in(Language::Fr), "2 impacts");
    let back: Text = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
    assert_eq!(back, t);
    // A message saved as a plain string before the translations.
    let old: Text = serde_json::from_str("\"Ship sunk\"").unwrap();
    assert_eq!(old, Text::raw("Ship sunk"));
    assert_eq!(old.tr_in(Language::Fr), "Ship sunk");
    let nested = text!("i18n-test-nested", what = text!("language"));
    assert_eq!(nested.tr_in(Language::Fr), "Choisir : Langue");
}

#[test]
fn folding() {
    assert_eq!(fold_accents("Élève à l'école, Größe, Łódź"), "Eleve a l'ecole, Grosse, Lodz");
    assert_eq!(ascii_upper("Siège éjectable"), "SIEGE EJECTABLE");
    assert_eq!(ascii_upper("Straße"), "STRASSE");
    assert_eq!(ascii_upper("Посадка"), "???????");
    assert_eq!(ascii_upper("« Prêt »"), "\" PRET \"");
}
