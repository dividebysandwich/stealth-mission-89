//! The words on the radio and the intercom: a [`Text`] each, shown on the message panel in
//! the player's language and said in English (the voices are English), so that one message
//! makes both.

use stealth_i18n::{Language, Text, text};

/// What a voice says.
pub fn english(t: &Text) -> String {
    t.tr_in(Language::En)
}

/// Phrases of one call, one after the other ("a, b, c").
pub fn clauses(parts: impl IntoIterator<Item = Text>) -> Text {
    join("radio-clauses", parts)
}

/// Sentences of one call ("a. b").
pub fn sentences(parts: impl IntoIterator<Item = Text>) -> Text {
    join("radio-sentences", parts)
}

fn join(id: &str, parts: impl IntoIterator<Item = Text>) -> Text {
    parts
        .into_iter()
        .reduce(|first, next| text!(id, first = first, next = next))
        .unwrap_or_default()
}
