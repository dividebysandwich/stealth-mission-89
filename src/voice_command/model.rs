//! The speech recognition's model, OpenAI's Whisper tiny (multilingual), downloaded on demand
//! into `speech/` of the game's folder: nothing of it ships with the game.

use std::path::PathBuf;

use crate::tts::catalog::VoiceFile;
use crate::tts::download::Transfer;

/// Hugging Face's ONNX export of it, at a fixed revision.
const ADDRESS: &str = "https://huggingface.co/onnx-community/whisper-tiny/resolve/\
                       ff4177021cc41f7db950912b73ea4fdf7d01d8e7/";

/// Its files: the two networks and the tokens.
static FILES: [VoiceFile; 5] = [
    VoiceFile {
        name: "encoder_model.onnx",
        size: 32_904_992,
        sha256: "6642befb640f950d4a8cbbd17834d59e7e75f575b81ccf213e06b050623ab1dd",
    },
    VoiceFile {
        name: "decoder_model_merged_int8.onnx",
        size: 30_719_241,
        sha256: "25e807a962b6349356d0ea5d0dfe530b7e5bf0e2a484aeca0359d03143faddd3",
    },
    VoiceFile {
        name: "vocab.json",
        size: 1_036_584,
        sha256: "50d6a919f0a0601d56a04eb583c780d18553aa388254ba3158eb6a00f13e2c1a",
    },
    VoiceFile {
        name: "merges.txt",
        size: 493_869,
        sha256: "2df2990a395e35e8dfbc7511e08c12d56018d8d04691e0133e5d63b21e154dc6",
    },
    VoiceFile {
        name: "added_tokens.json",
        size: 34_604,
        sha256: "9715fd2243b6f06a5858b5e32950d2853f73dd5bc201aafcf76f5082a2d8acd1",
    },
];

/// Where it is kept (None: no home directory).
pub fn dir() -> Option<PathBuf> {
    stealth_host::store::path("speech/whisper-tiny")
}

/// All its files are there, whole.
pub fn installed() -> bool {
    dir().is_some_and(|d| {
        FILES.iter().all(|f| std::fs::metadata(d.join(f.name)).is_ok_and(|m| m.len() == f.size))
    })
}

/// Its size in bytes.
pub fn size() -> u64 {
    FILES.iter().map(|f| f.size).sum()
}

/// Where each file is fetched from (the networks in the export's `onnx` folder).
fn urls() -> Vec<String> {
    FILES
        .iter()
        .map(|f| {
            let folder = if f.name.ends_with(".onnx") { "onnx/" } else { "" };
            format!("{ADDRESS}{folder}{}", f.name)
        })
        .collect()
}

/// Starts fetching it.
pub fn download() -> Option<Transfer> {
    Some(Transfer::start(&FILES, dir()?, urls()))
}

/// Takes its files away (not while it is loaded: in the menus it isn't).
pub fn delete() -> std::io::Result<()> {
    let Some(d) = dir() else { return Ok(()) };
    for f in &FILES {
        match std::fs::remove_file(d.join(f.name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_checksums() {
        for (f, url) in FILES.iter().zip(urls()) {
            assert!(url.starts_with("https://huggingface.co/") && url.ends_with(f.name), "{url}");
            assert_eq!(f.sha256.len(), 64, "{}", f.name);
            assert!(f.sha256.chars().all(|c| c.is_ascii_hexdigit()), "{}", f.name);
        }
    }
}
