//! Outputs that are not 16:9: the sizes the engine's own native output takes ([`crate::hooks::ultrawide_output`]), and
//! the `[suspect]` option `ultrawide` over them.
//!
//! The option chooses which size that output gets and changes nothing in how it is made. (VIctory Suspect 2.0.0 had its
//! own patches of the title's picture; two sets of them would change the same code twice.)

use suspect_hle::settings;

/// The sizes the native output is made at. Any other is one of the title's own, or becomes one.
const NATIVE: [(u32, u32); 10] = [
    (5120, 2160),
    (3840, 2400),
    (5120, 1440),
    (3840, 1600),
    (3440, 1440),
    (2560, 1600),
    (2560, 1080),
    (1920, 1200),
    (1680, 1050),
    (1280, 800),
];

/// The title's own sizes, all 16:9, the largest first.
const TITLE: [(u32, u32); 5] = [(3840, 2160), (2560, 1440), (1920, 1080), (1664, 936), (1280, 720)];

pub fn is_native(res: (u32, u32)) -> bool {
    NATIVE.contains(&res)
}

/// The run's output, `resolved` being what the engine makes of the resolution option, with the player's `ultrawide`
/// choice taken in and told to whoever sizes itself by it. Before the title's image is patched for its output.
pub fn shaped(resolved: Option<(u32, u32)>, series_s: bool) -> Option<(u32, u32)> {
    let res = resolved?;
    let picked = settings::requested_resolution().is_some();
    let Some(to) = shape(settings::own::get("ultrawide"), res, picked, suspect_gpu::monitor::chosen_physical_size()) else {
        return resolved;
    };
    settings::set_shaped_output(to);
    suspect_hle::modules::d3d12x::set_default_present_cap(to.0, to.1);
    suspect_gpu::set_present_size(to.0, to.1);
    println!(
        "resolution     ultrawide {}: {}x{} in place of {}x{}{}",
        settings::own::get("ultrawide"),
        to.0,
        to.1,
        res.0,
        res.1,
        if series_s { " (Series S)" } else { "" }
    );
    Some(to)
}

/// The size `ultrawide` puts in place of `res`; `None`: it stays. `auto` is the engine's own way. `on` gives a 16:9
/// size the monitor's shape where a native output has it: as high on a wider monitor, as wide on a taller one. `off`
/// keeps the title's 16:9 inside a monitor of another shape; a size the player picked stays as picked.
fn shape(choice: &str, res: (u32, u32), picked: bool, monitor: Option<(u32, u32)>) -> Option<(u32, u32)> {
    match choice {
        "off" if !picked && !TITLE.contains(&res) => TITLE.into_iter().find(|&(w, h)| w <= res.0 && h <= res.1),
        "on" if TITLE.contains(&res) => {
            let ratio = |(w, h): (u32, u32)| f64::from(w) / f64::from(h.max(1));
            let monitor = monitor.map(ratio)?;
            let wide = ratio(res);
            NATIVE
                .into_iter()
                .filter(|&(w, h)| if monitor > wide { h == res.1 } else { w == res.0 })
                .filter(|&size| (ratio(size) / monitor - 1.0).abs() < 0.05)
                .min_by(|&a, &b| (ratio(a) - monitor).abs().total_cmp(&(ratio(b) - monitor).abs()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_leaves_every_size_to_the_engine() {
        for res in NATIVE.into_iter().chain(TITLE) {
            for picked in [false, true] {
                assert_eq!(shape("auto", res, picked, Some((3440, 1440))), None);
            }
        }
    }

    #[test]
    fn on_gives_a_16_9_size_the_monitors_shape() {
        for (monitor, res, to) in [
            ((3440, 1440), (2560, 1440), Some((3440, 1440))),
            ((3440, 1440), (1920, 1080), Some((2560, 1080))),
            ((5120, 1440), (2560, 1440), Some((5120, 1440))),
            ((5120, 2160), (3840, 2160), Some((5120, 2160))),
            ((3840, 1600), (2560, 1440), Some((3440, 1440))),
            ((2560, 1600), (2560, 1440), Some((2560, 1600))),
            ((3840, 2400), (3840, 2160), Some((3840, 2400))),
            ((1920, 1200), (1920, 1080), Some((1920, 1200))),
            ((1280, 800), (1280, 720), Some((1280, 800))),
            ((2560, 1440), (2560, 1440), None),
            ((3840, 2160), (2560, 1440), None),
            // No native output 1080 high on a 32:9 screen.
            ((5120, 1440), (1920, 1080), None),
        ] {
            assert_eq!(shape("on", res, true, Some(monitor)), to, "{res:?} on {monitor:?}");
        }
        assert_eq!(shape("on", (3440, 1440), true, Some((5120, 1440))), None, "a wide size stays as picked");
        assert_eq!(shape("on", (2560, 1440), true, None), None, "no monitor known");
    }

    #[test]
    fn off_keeps_a_16_9_picture_on_a_wide_screen_unless_the_size_was_picked() {
        assert_eq!(shape("off", (3440, 1440), false, Some((3440, 1440))), Some((2560, 1440)));
        assert_eq!(shape("off", (5120, 2160), false, None), Some((3840, 2160)));
        assert_eq!(shape("off", (1920, 1200), false, None), Some((1920, 1080)));
        assert_eq!(shape("off", (3440, 1440), true, Some((3440, 1440))), None);
        assert_eq!(shape("off", (2560, 1440), false, Some((2560, 1440))), None);
    }

    #[test]
    fn every_size_the_resolution_option_offers_can_be_made() {
        use suspect_settings_core::registry::{Kind, SettingId, setting};
        let Kind::Enum(sizes) = setting(SettingId::Resolution).kind else { panic!("sizes") };
        for size in sizes.iter().filter(|size| size.text != "match_monitor") {
            let (w, h) = suspect_game::settings::size_of(size.value);
            assert_eq!(size.text, format!("{w}x{h}"));
            assert!(TITLE.contains(&(w, h)) || is_native((w, h)), "{}", size.text);
        }
        assert_eq!(sizes.len(), 1 + TITLE.len() + NATIVE.len());
    }
}