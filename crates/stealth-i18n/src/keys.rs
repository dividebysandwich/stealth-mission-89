//! The keys in the texts. `{ KEY("RadioMenu") }` is the key of that action, as the player bound
//! it and as their keyboard prints it: a letter written in a text is wrong on another layout
//! (QWERTY's `\` is `*` on AZERTY) and once the key is rebound.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

use fluent_bundle::FluentValue;

/// The function's name in the Fluent files.
pub(crate) const FUNCTION: &str = "KEY";

/// The keys' names by action, as the game gave them last.
static KEYS: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(Default::default);

/// Gives the texts the keys' names, by action. The texts made before with others are made again.
pub fn set_keys(keys: HashMap<String, String>) {
    {
        let mut known = KEYS.write().unwrap();
        if *known == keys {
            return;
        }
        *known = keys;
    }
    crate::forget_texts();
}

/// `KEY("action")`: the action's own name while the game has given none.
pub(crate) fn key<'a>(args: &[FluentValue<'a>]) -> FluentValue<'a> {
    let Some(FluentValue::String(action)) = args.first() else { return FluentValue::Error };
    let keys = KEYS.read().unwrap();
    FluentValue::from(keys.get(action.as_ref()).cloned().unwrap_or_else(|| action.to_string()))
}
