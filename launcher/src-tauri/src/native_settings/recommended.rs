// SPDX-License-Identifier: GPL-3.0-or-later
//! "Recommended for your PC": which of SUSPECT NATIVE's options suit this card, its memory, the PC's memory, the processor and
//! the screen. One small table and a few rules beside it, all from what the launcher knows already. A starting point and not a
//! test of this PC, as the window says; it is shown first, and only written when the player says yes.
//!
//! What each of them rests on:
//!
//! - Console: Native itself starts a card of 8 GB or less as a Series S (`f1/mod.rs`, `small_card`). With 16 GB of RAM a Series X
//!   left 0.24 to 0.64 GB of commit free (measured, RTX 3070). The cards between are in the order of `adaptive.rs`, whose
//!   Series X begins at the same place in `vram::suggestion`.
//! - Output: the screen's, up to 1920x1080 on a Series S (8 GB held at 1080p for a city run, 5.5 to 6.2 of 7.1 GB, and at 4K ran
//!   over: measured) and 1440 lines on a Series X, as in F1's own detection (`f1/base/rig.rs`). 4K for the largest cards: assumed.
//! - Upscaler: DLSS on an RTX card and FSR on the others (`gpu::native_can`). Quality at 1080p is what an RTX 3070 was measured
//!   with; Performance below that is F1's and `adaptive.rs`'s for those cards.
//! - Textures: by the card's memory, as in `adaptive.rs`, but whole on 8 GB, which 1080p does not fill (as above).
//! - Ray tracing: off below an RTX 4080 or 5080, as F1's detection has it on every card and `adaptive.rs` on most. That those few
//!   are quick enough for it is assumed.
//! - Radeon and Arc: their place is assumed, nobody has measured them here. A Radeon goes by its memory up to 1440 lines without
//!   rays, an Arc is a Series S: both as in F1's detection.
//! - Draw distance: with 12 threads the processor is what holds the city back (measured), so with 8 or fewer it is given less.
//!   How much less is assumed.
//! - Frame generation stays off: it is the player's to turn on.

use super::*;
use suspect_settings_core::adaptive;

struct Level {
    /// The least a card has for it: its memory's class in GB, and its place in [`speed`].
    gb: u32,
    speed: u8,
    console: &'static str,
    /// The largest output.
    most: (u32, u32),
    mode: &'static str,
    rays: &'static str,
}

/// From the strongest card down: the first line a card has both for is its own.
#[rustfmt::skip]
const LEVELS: [Level; 5] = [
    Level { gb: 20, speed: 6, console: "series-x", most: (3840, 2400), mode: "quality", rays: "hardware" },
    Level { gb: 16, speed: 5, console: "series-x", most: (3840, 1600), mode: "quality", rays: "hardware" },
    Level { gb: 10, speed: 3, console: "series-x", most: (3840, 1600), mode: "quality", rays: "off" },
    Level { gb: 8, speed: 2, console: "series-s", most: (1920, 1080), mode: "quality", rays: "off" },
    Level { gb: 0, speed: 0, console: "series-s", most: (1920, 1080), mode: "performance", rays: "off" },
];
/// The strongest line a PC of 16 GB of RAM or less has. (Windows shows a little less than what is sold.)
const SHORT_OF_RAM: usize = 3;
const SHORT_RAM_MB: u64 = 16 * 1024 + 512;
/// Up to so many threads the processor is given less to do.
const FEW_THREADS: u32 = 8;
/// The most memory a card has that Native starts as a Series S by itself.
const SMALL_CARD_MB: u64 = 8 * 1024 + 512;

/// Left to the console: what a profile chosen before had set higher would undo the rest.
const AS_THE_CONSOLE: [&str; 8] = [
    "directional_shadow_quality",
    "local_shadow_quality",
    "shadow_soft_shadows",
    "shadow_grass_shadows",
    "rt_local_shadows",
    "rt_directional_shadows",
    "global_illumination_quality",
    "bvh_quality",
];

/// What Native does where its file says nothing: no change for the player.
const UNSET: [(&str, &str); 3] = [("texture_detail", "full"), ("ray_tracing", "hardware"), ("frame_generation", "off")];

/// One option the recommendation changes. `why` is the end of its text's key in the window (`rec_why_…`).
#[derive(Serialize, Debug, PartialEq)]
pub struct Pick {
    pub id: &'static str,
    /// "": the game's own, as in [`Row::value`]; the same for `value`.
    pub was: String,
    pub value: &'static str,
    pub why: &'static str,
}

/// A card's place, 0 to 6, by its name as `adaptive.rs` has NVIDIA's. The others' names are not in it: see above.
fn speed(card: &gpu::Card) -> u8 {
    match card.vendor {
        _ if card.integrated => 0,
        gpu::NVIDIA => adaptive::speed(&card.name, card.name.contains("Laptop") || card.name.contains("Max-Q")).unwrap_or(3),
        gpu::AMD => 3,
        _ => 2,
    }
}

/// The largest output of the list for this screen and `level`, and its lines. A Series X takes one of the screen's shape first; a Series S has 1920x1080
/// for the wide ones too.
fn size(pc: &Pc, level: &Level) -> (&'static str, u32) {
    let screen = if pc.width == 0 || pc.height == 0 { (1920, 1080) } else { (pc.width, pc.height) };
    // (The same within 3%: all of 21:9 is.)
    let alike = |(w, h): (u32, u32)| {
        let (a, b) = (u64::from(w) * u64::from(screen.1), u64::from(screen.0) * u64::from(h));
        a.max(b) * 100 <= a.min(b) * 103
    };
    DEFS.iter()
        .filter(|d| d.key == "resolution")
        .flat_map(|d| d.values.iter().copied())
        .filter_map(|word| {
            let (w, h) = word.split_once('x')?;
            Some((word, (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        })
        .filter(|&(_, (w, h))| w <= screen.0.min(level.most.0) && h <= screen.1.min(level.most.1))
        .max_by_key(|&(_, (w, h))| (level.console == "series-x" && alike((w, h)), w * h))
        .map_or(("1280x720", 720), |(word, (_, h))| (word, h))
}

/// Every option of the recommendation with its value and why; none without a card.
fn wanted(pc: &Pc) -> Option<Vec<(&'static str, &'static str, &'static str)>> {
    let card = pc.card_for(true)?;
    let gb = crate::vram::tier(card.vram_mb);
    let line = |speed: u8| LEVELS.iter().position(|l| gb >= l.gb && speed >= l.speed).unwrap_or(LEVELS.len() - 1);
    let own = line(speed(card));
    let short = own < SHORT_OF_RAM && (1..=SHORT_RAM_MB).contains(&pc.ram_mb);
    let level = &LEVELS[if short { SHORT_OF_RAM } else { own }];
    // (Its memory, where a quicker card with as much would be on the same line.)
    let why = if short { "ram" } else if line(u8::MAX) == own { "memory" } else { "card" };
    let (size, lines) = size(pc, level);
    let mut all = vec![
        ("console", level.console, why),
        ("resolution", size, "screen"),
        ("upscaler", if on_card(Need::Rtx, pc) { "dlss" } else { "fsr" }, "card"),
        // (Half of fewer lines than 1080 is too little to make a picture of.)
        ("upscaler_mode", if lines < 1080 { "quality" } else { level.mode }, "card"),
        ("texture_detail", match gb { 0..=4 => "2 levels down", 5..=7 => "1 level down", _ => "full" }, "memory"),
        ("ray_tracing", level.rays, if level.rays == "off" { "rays" } else { "card" }),
        ("frame_generation", "off", "fg"),
    ];
    if (1..=FEW_THREADS).contains(&pc.threads) {
        all.push(("draw_distance", "80%", "processor"));
    }
    all.extend(AS_THE_CONSOLE.map(|key| (key, "", "console")));
    Some(all)
}

/// What the recommendation changes of the player's `settings` and `console` ("": none was chosen); none without a card.
pub(super) fn changes(pc: &Pc, console: &str, settings: &str) -> Option<Vec<Pick>> {
    let small = pc.card_for(true).is_some_and(|c| (1..=SMALL_CARD_MB).contains(&c.vram_mb));
    let console = match console {
        "" if small => "series-s",
        "" => "series-x",
        chosen => chosen,
    };
    let percent = |v: &str| v.strip_suffix('%')?.parse::<u32>().ok();
    let changed = |(id, value, why): (&'static str, &'static str, &'static str)| {
        let was = if id == "console" { console.to_string() } else { said(settings, id) };
        // (A distance the player has shorter still stays: more would be more for the processor.)
        let shorter = id == "draw_distance" && percent(&was).is_some_and(|w| percent(value).is_some_and(|v| w < v));
        let same = was == value || shorter || was.is_empty() && UNSET.contains(&(id, value));
        (!same).then_some(Pick { id, was, value, why })
    };
    Some(wanted(pc)?.into_iter().filter_map(changed).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(vendor: u32, name: &str, vram_mb: u64, ram_gb: u64, threads: u32, (width, height): (u32, u32)) -> Pc {
        let arch = if vendor == gpu::NVIDIA { gpu::arch_of(0, name) } else { gpu::Arch::Unknown };
        let card = Some(gpu::Card { vendor, name: name.into(), arch, vram_mb, ..Default::default() });
        Pc { native_card: card, ram_mb: ram_gb * 1024 - 100, threads, width, height, ..Pc::default() }
    }

    #[test]
    fn each_pc_has_the_line_of_its_card_its_memory_and_its_screen() {
        const HD: (u32, u32) = (1920, 1080);
        const QHD: (u32, u32) = (2560, 1440);
        const UHD: (u32, u32) = (3840, 2160);
        for (vendor, name, vram, ram, screen, expected) in [
            // [console, output, upscaler, its mode, textures, rays, why that console]
            (gpu::NVIDIA, "NVIDIA GeForce RTX 2060", 5980, 16, HD, ["series-s", "1920x1080", "dlss", "performance", "1 level down", "off", "memory"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 3070", 8018, 16, HD, ["series-s", "1920x1080", "dlss", "quality", "full", "off", "memory"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 4060 Laptop GPU", 8018, 32, (2560, 1600), ["series-s", "1920x1080", "dlss", "performance", "full", "off", "card"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 3060", 12_072, 32, HD, ["series-s", "1920x1080", "dlss", "performance", "full", "off", "card"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 4070", 12_072, 32, QHD, ["series-x", "2560x1440", "dlss", "quality", "full", "off", "memory"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 4070", 12_072, 16, QHD, ["series-s", "1920x1080", "dlss", "quality", "full", "off", "ram"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 5080", 16_048, 32, (3440, 1440), ["series-x", "3440x1440", "dlss", "quality", "full", "hardware", "memory"]),
            (gpu::NVIDIA, "NVIDIA GeForce RTX 4090", 24_142, 32, UHD, ["series-x", "3840x2160", "dlss", "quality", "full", "hardware", "memory"]),
            (gpu::NVIDIA, "NVIDIA GeForce GTX 1660", 5980, 16, (1366, 768), ["series-s", "1280x720", "fsr", "quality", "1 level down", "off", "memory"]),
            (gpu::AMD, "AMD Radeon RX 6600", 8176, 16, HD, ["series-s", "1920x1080", "fsr", "quality", "full", "off", "memory"]),
            (gpu::AMD, "AMD Radeon RX 7900 XTX", 24_560, 32, UHD, ["series-x", "2560x1440", "fsr", "quality", "full", "off", "card"]),
            (gpu::INTEL, "Intel(R) Arc(TM) B580 Graphics", 12_216, 32, QHD, ["series-s", "1920x1080", "fsr", "quality", "full", "off", "card"]),
        ] {
            let all = wanted(&pc(vendor, name, vram, ram, 12, screen)).unwrap();
            let of = |key: &str| all.iter().find(|w| w.0 == key).unwrap();
            let seen = [of("console").1, of("resolution").1, of("upscaler").1, of("upscaler_mode").1, of("texture_detail").1, of("ray_tracing").1, of("console").2];
            assert_eq!(seen, expected, "{name}, {ram} GB");
            // Every word is one of its option, and no frame is generated.
            for (id, value, _) in &all {
                let def = std::iter::once(&CONSOLE).chain(DEFS).find(|d| d.key == *id).unwrap_or_else(|| panic!("{id}"));
                assert!(value.is_empty() || def.values.contains(value), "{id} = {value}");
            }
            assert_eq!(of("frame_generation").1, "off");
            assert!(all.iter().all(|w| w.0 != "draw_distance"));
        }
        // Graphics inside the processor count as the slowest, however much of the PC's memory they are given.
        let mut inside = pc(gpu::AMD, "AMD Radeon(TM) 890M", 16_384, 32, 24, HD);
        inside.native_card.as_mut().unwrap().integrated = true;
        assert!(wanted(&inside).unwrap().contains(&("upscaler_mode", "performance", "card")));
        assert_eq!(wanted(&Pc::default()), None, "no card, nothing to go by");
    }

    #[test]
    fn only_what_is_different_is_a_change() {
        let six = pc(gpu::NVIDIA, "NVIDIA GeForce RTX 2060", 5980, 16, 6, (1920, 1080));
        let ids = |console: &str, settings: &str| changes(&six, console, settings).unwrap().into_iter().map(|p| p.id).collect::<Vec<_>>();
        // (A card of 6 GB is a Series S with nothing chosen, and generates none.)
        assert_eq!(ids("", ""), ["resolution", "upscaler", "upscaler_mode", "texture_detail", "ray_tracing", "draw_distance"]);
        let done = "[picture]\nresolution = 1920x1080\nupscaler = dlss\nupscaler_mode = performance\ntexture_detail = 1 level down\nray_tracing = off\ndraw_distance = 80%\n";
        assert!(ids("series-s", done).is_empty());
        assert!(ids("series-s", &done.replace("80%", "50%")).is_empty(), "shorter already");
        assert_eq!(ids("series-s", &done.replace("80%", "100%")), ["draw_distance"]);
        let more = format!("{done}frame_generation = 2x\n[untested]\nlocal_shadow_quality = high\n");
        assert_eq!(ids("series-x", &more), ["console", "frame_generation", "local_shadow_quality"]);
    }

    #[test]
    fn it_is_written_once_seen_and_its_undo_brings_everything_back() {
        let s = crate::home::scratch::Scratch::new("native-recommended");
        let home = &s.0;
        let [menu, settings] = files(home);
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let pc = pc(gpu::NVIDIA, "NVIDIA GeForce RTX 3070", 8018, 16, 12, (1920, 1080));
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        let mine = "\u{feff}; mine\r\n[picture]\r\nresolution = 3840x2160\r\nframe_generation = 2x\r\nmotion_blur = off\r\n";
        std::fs::write(&settings, mine).unwrap();
        // No menu's file yet, and the window's own console is a Series X.
        Config { picture: "series-x".into(), ..Config::default() }.save(home).unwrap();
        assert_eq!(view(home, &pc).unwrap().recommended.unwrap()[0], Pick { id: "console", was: "series-x".into(), value: "series-s", why: "memory" });
        assert_eq!(read(&settings), mine, "looking writes nothing");
        let seen = recommend(home, &pc).unwrap();
        assert!(seen.undo && seen.undo_recommended && seen.recommended.unwrap().is_empty());
        let now = read(&settings);
        assert!(now.contains("resolution = 1920x1080\r\n") && now.contains("frame_generation = off\r\n") && now.contains("motion_blur = off\r\n"), "{now}");
        assert_eq!((read(&menu).as_str(), Config::load(home).picture.as_str()), ("console = series-s\n", "series-s"));
        // Again: nothing to change, and the copy stays the player's own.
        assert!(recommend(home, &pc).unwrap().undo_recommended);
        let seen = undo_reset(home, &pc).unwrap();
        assert!(!seen.undo && !seen.undo_recommended && !menu.exists());
        assert_eq!((read(&settings).as_str(), Config::load(home).picture.as_str()), (mine, "series-x"));
        // The undo is of the last of the two: a reset after it has its own.
        recommend(home, &pc).unwrap();
        let after = read(&settings);
        let seen = reset(home, &pc).unwrap();
        assert!(seen.undo && !seen.undo_recommended);
        undo_reset(home, &pc).unwrap();
        assert_eq!((read(&settings), Config::load(home).picture.as_str()), (after, "series-s"));
    }
}
