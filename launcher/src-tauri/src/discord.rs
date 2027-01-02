// SPDX-License-Identifier: GPL-3.0-or-later
//! What Discord shows while Suspect Native plays: what Classic has shown by its own helper
//! (`engine/crates/suspect-hle/src/discord_presence.ps1`), with the same application and picture. It comes from this
//! launcher, which follows the game anyway, and needs no PowerShell. It speaks to the Discord app of this PC alone,
//! through its pipe (`\\.\pipe\discord-ipc-N`): nothing it answers is kept or written down.

use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Suspect's public application number at Discord, the one Classic's package brings.
const APPLICATION: &str = include_str!("../../../engine/packaging/discord-app-id.txt");
const LOOK: Duration = Duration::from_millis(250);
/// How long Discord may take to answer, and how long until it is looked for again.
const ANSWER: Duration = Duration::from_secs(3);
const AGAIN: Duration = Duration::from_secs(10);
/// (`SECURITY_IDENTIFICATION`: whoever holds that name cannot act as the player.)
const IDENTIFICATION: u32 = 0x0001_0000;

/// "Playing", as Classic says it, by the first two letters of the language.
fn playing(lang: &str) -> &'static str {
    match lang.get(..2).unwrap_or_default() {
        "es" => "Jugando a",
        "fr" => "Joue à",
        "pt" => "Jogando",
        "de" => "Spielt",
        "it" => "Gioca a",
        "ru" => "Играет в",
        "pl" => "Gra w",
        "tr" => "Oynuyor",
        "zh" => "正在玩",
        "ja" => "プレイ中",
        _ => "Playing",
    }
}

/// Shown until this is dropped: Discord is told so then, and at the latest forgets it with this launcher.
pub struct Shown(Arc<AtomicU32>);

impl Shown {
    /// `game`: the id of the game's process. `version`: Native's (`v3.0.1`).
    pub fn new(game: u32, version: &str, lang: &str) -> Shown {
        let shown = Shown(Arc::new(AtomicU32::new(game)));
        let (id, started) = (shown.0.clone(), crate::home::now());
        let (details, state) = (format!("{} Suspect", playing(lang)), format!("Suspect Native {}", version.trim_start_matches('v')).trim().to_string());
        let activity = move |art: bool| {
            let mut a = serde_json::json!({ "name": "Suspect", "type": 0, "details": details, "state": state, "timestamps": { "start": started }, "instance": false });
            if art {
                a["assets"] = serde_json::json!({ "large_image": "logo", "large_text": "Suspect" });
            }
            a
        };
        let _ = std::thread::Builder::new().name("discord".into()).spawn(move || {
            while id.load(Ordering::Relaxed) != 0 {
                if let Some(mut pipe) = (0..10).find_map(|n| File::options().read(true).write(true).security_qos_flags(IDENTIFICATION).open(format!(r"\\.\pipe\discord-ipc-{n}")).ok()) {
                    let _ = talk(&mut pipe, &id, &activity);
                }
                let left = Instant::now();
                while left.elapsed() < AGAIN && id.load(Ordering::Relaxed) != 0 {
                    std::thread::sleep(LOOK);
                }
            }
        });
        shown
    }

    /// The game started itself again.
    pub fn game(&self, id: u32) {
        self.0.store(id, Ordering::Relaxed);
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        self.game(0);
    }
}

fn send(pipe: &mut File, kind: u32, said: &[u8]) -> Result<()> {
    let mut frame = Vec::with_capacity(8 + said.len());
    frame.extend(kind.to_le_bytes());
    frame.extend((said.len() as u32).to_le_bytes());
    frame.extend(said);
    pipe.write_all(&frame)
}

fn set(pipe: &mut File, game: u32, activity: serde_json::Value) -> Result<()> {
    // (The nonce: Discord wants one; one answer is as good as another here.)
    send(pipe, 1, serde_json::json!({ "cmd": "SET_ACTIVITY", "args": { "pid": game, "activity": activity }, "nonce": "suspect" }).to_string().as_bytes())
}

/// What Discord said, once all of it is there: a read never waits, for a pipe that stands still would hold it for good.
fn heard(pipe: &mut File) -> Result<Option<(u32, Vec<u8>)>> {
    use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};
    let (mut head, mut there) = ([0u8; 8], 0u32);
    // SAFETY: our pipe, and room for what is asked.
    unsafe { PeekNamedPipe(HANDLE(pipe.as_raw_handle()), Some(head.as_mut_ptr().cast()), 8, None, Some(&mut there), None) }.map_err(Error::other)?;
    let number = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let len = number(4) as usize;
    if there >= 8 && (len > 65_536 || number(0) > 4) {
        return Err(ErrorKind::InvalidData.into());
    }
    if there < 8 || (there as usize) < 8 + len {
        return Ok(None);
    }
    let mut frame = vec![0u8; 8 + len];
    pipe.read_exact(&mut frame)?;
    Ok(Some((number(0), frame.split_off(8))))
}

/// One connection, from the greeting to the end of the game or of Discord.
fn talk(pipe: &mut File, id: &AtomicU32, activity: &dyn Fn(bool) -> serde_json::Value) -> Result<()> {
    send(pipe, 0, serde_json::json!({ "v": 1, "client_id": APPLICATION.trim() }).to_string().as_bytes())?;
    let (began, mut art, mut told) = (Instant::now(), true, None);
    loop {
        while let Some((kind, said)) = heard(pipe)? {
            let said = String::from_utf8_lossy(&said);
            match kind {
                // A ping gets its own words back.
                3 => send(pipe, 4, said.as_bytes())?,
                1 => {
                    let said: serde_json::Value = serde_json::from_str(&said)?;
                    if said["evt"] == "READY" {
                        told = Some(0);
                    } else if said["evt"] == "ERROR" && std::mem::take(&mut art) {
                        // A picture it does not have must not take the words away.
                        told = Some(0);
                    }
                }
                _ => return Ok(()),
            }
        }
        let game = id.load(Ordering::Relaxed);
        if game == 0 {
            return told.filter(|before| *before != 0).map_or(Ok(()), |before| set(pipe, before, serde_json::Value::Null));
        }
        match told {
            None if began.elapsed() > ANSWER => return Err(ErrorKind::TimedOut.into()),
            Some(before) if before != game => {
                set(pipe, game, activity(art))?;
                told = Some(game);
            }
            _ => {}
        }
        std::thread::sleep(LOOK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Discord of this test's own: it greets, refuses the picture once, pings, and hears the end.
    #[test]
    fn discord_is_told_of_the_game_and_of_its_end() {
        use std::os::windows::io::FromRawHandle;
        use windows::core::HSTRING;
        use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
        use windows::Win32::System::Pipes::{CreateNamedPipeW, PIPE_TYPE_BYTE};
        assert!((17..=20).contains(&APPLICATION.trim().len()) && APPLICATION.trim().bytes().all(|b| b.is_ascii_digit()));
        assert_eq!((playing("es-ES"), playing("nl"), playing("")), ("Jugando a", "Playing", "Playing"));
        let name = format!(r"\\.\pipe\suspect-discord-test-{}", std::process::id());
        // SAFETY: a pipe of this test alone, which owns the handle from here on.
        let mut discord = unsafe { File::from_raw_handle(CreateNamedPipeW(&HSTRING::from(&name), PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE, 1, 4096, 4096, 0, None).0) };
        let id = Arc::new(AtomicU32::new(41));
        let game = id.clone();
        let mut pipe = File::options().read(true).write(true).security_qos_flags(IDENTIFICATION).open(name).unwrap();
        let ours = std::thread::spawn(move || {
            talk(&mut pipe, &game, &|art| serde_json::json!({ "art": art })).unwrap();
        });
        let next = |discord: &mut File| {
            let mut head = [0u8; 8];
            discord.read_exact(&mut head).unwrap();
            let mut said = vec![0; u32::from_le_bytes(head[4..].try_into().unwrap()) as usize];
            discord.read_exact(&mut said).unwrap();
            (head[0], serde_json::from_slice::<serde_json::Value>(&said).unwrap())
        };
        assert_eq!(next(&mut discord), (0, serde_json::json!({ "v": 1, "client_id": APPLICATION.trim() })));
        send(&mut discord, 1, br#"{"cmd":"DISPATCH","evt":"READY"}"#).unwrap();
        let told = |discord: &mut File| {
            let (kind, said) = next(discord);
            (kind, said["args"]["pid"].as_u64().unwrap(), said["args"]["activity"].clone())
        };
        assert_eq!(told(&mut discord), (1, 41, serde_json::json!({ "art": true })));
        send(&mut discord, 1, br#"{"cmd":"SET_ACTIVITY","evt":"ERROR"}"#).unwrap();
        assert_eq!(told(&mut discord), (1, 41, serde_json::json!({ "art": false })));
        send(&mut discord, 3, b"{\"p\":1}").unwrap();
        assert_eq!(next(&mut discord), (4, serde_json::json!({ "p": 1 })));
        id.store(42, Ordering::Relaxed);
        assert_eq!(told(&mut discord), (1, 42, serde_json::json!({ "art": false })));
        id.store(0, Ordering::Relaxed);
        assert_eq!(told(&mut discord), (1, 42, serde_json::Value::Null));
        ours.join().unwrap();
    }
}
