// SPDX-License-Identifier: GPL-3.0-or-later
//! The public servers of AmericasM (<https://americasm.tech>), a multiplayer program apart from this launcher: their
//! list, read only while the player is on that page, and the link that opens one of them in the AmericasM already
//! installed. The launcher neither brings nor downloads it.
//!
//! What a server says of itself is written by whoever runs it: it is shortened, cleaned and shown as plain text, and
//! only an id of the exact shape goes into the link.

use serde::Serialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

const LIST: &str = "https://americasm.tech/v1/directory";
/// A longer answer is not the list.
const LIST_MOST: usize = 4 << 20;
const SERVERS_MOST: usize = 500;

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Server {
    id: String,
    name: String,
    about: String,
    tags: Vec<String>,
    players: u32,
    places: u32,
    /// Only the players its owner let in may join.
    whitelist: bool,
}

#[derive(Serialize)]
pub struct Servers {
    /// `None` when there is no list: `error` says why ("offline" or "answer").
    servers: Option<Vec<Server>>,
    error: &'static str,
    /// Whether AmericasM is on this PC.
    installed: bool,
}

/// `cta:` and 32 lowercase hexadecimal digits.
fn is_id(id: &str) -> bool {
    id.strip_prefix("cta:").is_some_and(|hex| hex.len() == 32 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// One line without control characters nor those that turn the direction of the text, of `most` letters.
fn clean(text: &str, most: usize) -> String {
    let plain: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c })
        .filter(|c| !matches!(c, '\u{061c}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'))
        .collect();
    let line = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= most {
        return line;
    }
    let cut: String = line.chars().take(most).collect();
    format!("{}…", cut.trim_end())
}

/// The list as the window shows it, those with more players first. A server that is not well formed is left out;
/// `None` when the answer is no list at all.
fn read(answer: &[u8]) -> Option<Vec<Server>> {
    let all: Vec<serde_json::Value> = serde_json::from_slice(answer).ok()?;
    let mut seen = HashSet::new();
    let mut servers: Vec<Server> = all
        .iter()
        .filter_map(|s| {
            let id = s["server_id"].as_str().filter(|id| is_id(id))?;
            let name = clean(s["name"].as_str()?, 80);
            if name.is_empty() || !seen.insert(id) {
                return None;
            }
            let count = |key: &str| s[key].as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= 100_000).unwrap_or(0);
            let tags = s["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(|t| clean(t, 24)).filter(|t| !t.is_empty()).take(6);
            Some(Server {
                id: id.into(),
                name,
                about: clean(s["description"].as_str().unwrap_or_default(), 200),
                tags: tags.collect(),
                players: count("players"),
                places: count("max_players"),
                whitelist: s["whitelisted"].as_bool().unwrap_or(false),
            })
        })
        .take(SERVERS_MOST)
        .collect();
    servers.sort_by_key(|s| std::cmp::Reverse(s.players));
    Some(servers)
}

/// Nothing about the player or the PC is sent.
async fn fetch() -> Result<Vec<Server>, &'static str> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("Suspect-Launcher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .referer(false)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| "offline")?;
    let mut r = client.get(LIST).send().await.map_err(|_| "offline")?;
    if !r.status().is_success() {
        return Err("answer");
    }
    let mut answer = Vec::new();
    while let Some(part) = r.chunk().await.map_err(|_| "offline")? {
        answer.extend_from_slice(&part);
        if answer.len() > LIST_MOST {
            return Err("answer");
        }
    }
    read(&answer).ok_or("answer")
}

/// The program in the command that Windows keeps for a kind of link: `"C:\...\AmericasM.exe" --connect-uri "%1"`.
fn program_of(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    let program = match command.strip_prefix('"') {
        Some(rest) => rest.split_once('"')?.0,
        None => command.split_whitespace().next()?,
    };
    (!program.is_empty()).then(|| PathBuf::from(program))
}

/// AmericasM is here when Windows has a program for its links and that program is still in its place.
#[cfg(windows)]
fn installed() -> bool {
    use windows::Win32::System::Registry::HKEY_CLASSES_ROOT;
    crate::gpu::reg_string(HKEY_CLASSES_ROOT, r"americasm\shell\open\command", "").as_deref().and_then(program_of).is_some_and(|p| p.is_file())
}
#[cfg(not(windows))]
fn installed() -> bool {
    false
}

fn link(id: &str) -> Option<String> {
    is_id(id).then(|| format!("americasm://connect/{id}"))
}

#[tauri::command]
pub async fn servers_list() -> Result<Servers, String> {
    let (servers, error) = match fetch().await {
        Ok(servers) => (Some(servers), ""),
        Err(why) => (None, why),
    };
    crate::off(move || Ok(Servers { servers, error, installed: installed() })).await
}

/// Opens AmericasM on that server. It starts the game by itself, with its own settings.
#[tauri::command]
pub async fn server_join(id: String) -> Result<(), String> {
    crate::off(move || {
        let link = link(&id).ok_or("server_unknown")?;
        if !crate::engine::running_game().is_empty() {
            return Err("server_game_open".into());
        }
        if !installed() {
            return Err("server_no_americasm".into());
        }
        tauri_plugin_opener::open_url(link, None::<&str>).map_err(|e| e.to_string())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn id(n: u32) -> String {
        format!("cta:{n:032x}")
    }
    fn names(list: serde_json::Value) -> Vec<String> {
        read(list.to_string().as_bytes()).unwrap().into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn the_list_is_read_with_the_fullest_first() {
        let list = json!([
            { "server_id": id(1), "name": "Empty", "players": 0, "max_players": 64, "tags": ["rp"], "server_version": "6.4.2" },
            { "server_id": id(2), "name": "Busy", "description": "Serious RP", "players": 6, "max_players": 128, "tags": ["rp", 7, "", "eu"], "whitelisted": true },
        ]);
        let servers = read(list.to_string().as_bytes()).unwrap();
        assert_eq!(servers[0], Server { id: id(2), name: "Busy".into(), about: "Serious RP".into(), tags: vec!["rp".into(), "eu".into()], players: 6, places: 128, whitelist: true });
        assert_eq!(servers[1].name, "Empty");
    }

    #[test]
    fn a_server_that_is_not_well_formed_does_not_spoil_the_others() {
        let list = json!([
            null, "text", {}, { "server_id": "cta:../../x", "name": "Path" }, { "server_id": id(1) }, { "server_id": id(2), "name": " \u{202e}\n" },
            { "server_id": id(3), "name": "Kept", "players": -4, "max_players": "64", "tags": "rp", "description": 7, "whitelisted": "yes" },
            { "server_id": id(3), "name": "Again" },
        ]);
        assert_eq!(names(list.clone()), ["Kept"]);
        let kept = &read(list.to_string().as_bytes()).unwrap()[0];
        assert!(kept.players == 0 && kept.places == 0 && kept.tags.is_empty() && kept.about.is_empty() && !kept.whitelist);
        for answer in ["", "{\"error\":1}", "<html>"] {
            assert!(read(answer.as_bytes()).is_none(), "{answer}");
        }
    }

    #[test]
    fn texts_are_one_short_plain_line() {
        assert_eq!(clean("a\u{0}b\r\n\t c\u{202e}d\u{200b}", 80), "a b cd");
        assert_eq!(clean("🌴🌴🌴🌴", 3), "🌴🌴🌴…");
        assert_eq!(clean("ab cd", 3), "ab…");
    }

    #[test]
    fn only_a_whole_id_goes_into_the_link() {
        assert_eq!(link(&id(10)), Some(format!("americasm://connect/{}", id(10))));
        for bad in [String::new(), "cta:1".into(), id(10).to_uppercase(), format!("{} ", id(1)), format!("{}&x=1", id(1)), format!("{}\" --x", id(1)), "cta:٠٠٠٠٠٠٠٠٠٠٠٠٠٠٠٠".into()] {
            assert_eq!(link(&bad), None, "{bad}");
        }
    }

    #[test]
    fn the_program_is_taken_from_the_command_of_windows() {
        assert_eq!(program_of(r#""C:\A b\AmericasM.exe" --connect-uri "%1""#), Some(PathBuf::from(r"C:\A b\AmericasM.exe")));
        assert_eq!(program_of(r"C:\AmericasM.exe %1"), Some(PathBuf::from(r"C:\AmericasM.exe")));
        for bad in ["", "  ", "\"", "\"\" %1"] {
            assert_eq!(program_of(bad), None, "{bad}");
        }
    }
}
