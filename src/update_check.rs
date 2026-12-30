//! Is there a newer version of the game? Asked once per run, from the main menu, with
//! `Settings::update_check` on: the game's site says which version it offers (`version.js`,
//! written when the site is built: web/post_build.sh), and the menu shows a newer one under its
//! own. Nothing is downloaded or installed. The browser build is the site's own version.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use bevy::prelude::*;

use crate::settings::Settings;

/// The site's version file: `window.SM89_VERSION = "0.30.0";` among its lines.
const URL: &str = "https://stealth-mission.com/version.js";
/// Where the newer version is offered.
pub const DOWNLOAD_URL: &str = "https://stealth-mission.com/download.html";
/// The file is two short lines; more is not read.
const LIMIT: u64 = 4096;

/// The newer version, once the site has answered with one.
static NEWER: OnceLock<String> = OnceLock::new();
static ASKED: AtomicBool = AtomicBool::new(false);

/// The version the site offers, if it is newer than this game's.
pub fn newer() -> Option<&'static str> {
    NEWER.get().map(String::as_str)
}

/// `--new-version <v>`: the menu's notice without asking the site (screenshots).
fn from_args() -> Option<String> {
    let mut args = std::env::args().skip_while(|a| a != "--new-version");
    args.nth(1)
}

/// In the main menu: asks the site, once, on a thread of its own. Not in a test run.
pub fn ask(settings: Res<Settings>) {
    if !settings.update_check || ASKED.swap(true, Ordering::Relaxed) {
        return;
    }
    if let Some(v) = from_args() {
        let _ = NEWER.set(v);
        return;
    }
    if crate::loading::test_run() {
        return;
    }
    let spawned = std::thread::Builder::new().name("update check".into()).spawn(|| match fetch() {
        Ok(text) => match offered(&text) {
            Some(v) if is_newer(v, env!("CARGO_PKG_VERSION")) => {
                info!("update check: version {v} is available");
                let _ = NEWER.set(v.to_string());
            }
            Some(_) => {}
            None => warn!("update check: no version in the answer"),
        },
        Err(e) => info!("update check: {e}"),
    });
    if let Err(e) = spawned {
        warn!("update check: {e}");
    }
}

fn fetch() -> Result<String, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(concat!("stealth-mission-89/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut response = agent.get(URL).call().map_err(|e| e.to_string())?;
    response.body_mut().with_config().limit(LIMIT).read_to_string().map_err(|e| e.to_string())
}

/// The version in the file's `SM89_VERSION = "..."` line.
fn offered(text: &str) -> Option<&str> {
    let rest = &text[text.find("SM89_VERSION")? + "SM89_VERSION".len()..];
    let rest = rest.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
    let v = &rest[..rest.find('"')?];
    // Shown in the menu: nothing but a version gets there.
    (parse(v).is_some() && v.len() <= 20).then_some(v)
}

/// `1.2.3` as numbers (a missing part is 0).
fn parse(v: &str) -> Option<[u32; 3]> {
    let mut parts = [0; 3];
    let mut n = 0;
    for p in v.split('.') {
        *parts.get_mut(n)? = p.parse().ok()?;
        n += 1;
    }
    (n > 0).then_some(parts)
}

fn is_newer(offered: &str, own: &str) -> bool {
    matches!((parse(offered), parse(own)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_sites_file() {
        let file = "window.SM89_VERSION = \"0.30.0\";\nwindow.SM89_WASM_GZ = 42684604;\n";
        assert_eq!(offered(file), Some("0.30.0"));
        assert_eq!(offered("SM89_VERSION=\"1.2\""), Some("1.2"));
        assert_eq!(offered("<html>not found</html>"), None);
        assert_eq!(offered("window.SM89_VERSION = \"<b>1</b>\";"), None);
        assert_eq!(offered("window.SM89_VERSION = \"1.2.3.4\";"), None);
        assert_eq!(offered("window.SM89_VERSION = \"0.30.0"), None);
    }

    /// Asks the real site: `cargo test --lib update_check -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn the_site_answers_with_a_version() {
        let text = fetch().unwrap();
        assert!(offered(&text).is_some(), "{text}");
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        assert!(is_newer("0.31.0", "0.30.1"));
        assert!(is_newer("0.30.10", "0.30.9"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.30.1", "0.30.1"));
        assert!(!is_newer("0.30.0", "0.30.1"));
        assert!(!is_newer("junk", "0.30.1"));
        assert!(is_newer(env!("CARGO_PKG_VERSION"), "0.0.1"));
    }
}
