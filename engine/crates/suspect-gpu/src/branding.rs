//! VIctory Suspect's visible identity. The notices of the projects it comes from stay unchanged.

/// The product name shown to the player (overlay headers, message boxes).
pub const PRODUCT_NAME: &str = "VICTORY SUSPECT";
pub const EDITION: &str = "NVIDIA Edition";
/// The release's, engine and launcher alike: the workspace's own, so a release cannot show an older one.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The version as it is shown.
pub const LABEL: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// The caption of the title's window: the edition is named on the cards it is made for.
fn window_title(nvidia: bool) -> String {
    if nvidia { format!("VIctory Suspect - {EDITION} {LABEL}") } else { format!("VIctory Suspect {LABEL}") }
}

/// [`window_title`] on this PC, ended with a NUL.
pub fn window_title_wide() -> &'static [u16] {
    static WORDS: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| wide(&window_title(crate::hardware::nvidia())))
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The caption with the title's own rate, before any generated frames. A Windows title has
/// exactly one final NUL.
pub(crate) fn real_fps_caption(fps: f64) -> Vec<u16> {
    caption(&window_title(crate::hardware::nvidia()), fps)
}

fn caption(title: &str, fps: f64) -> Vec<u16> {
    if fps.is_finite() && fps > 0.0 {
        wide(&format!("{title} | {fps:.1} Real FPS"))
    } else {
        wide(&format!("{title} | -- Real FPS"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_title_has_the_version_and_the_edition_only_on_its_cards() {
        assert_eq!(LABEL, format!("v{VERSION}"));
        assert_eq!(window_title(true), format!("VIctory Suspect - NVIDIA Edition {LABEL}"));
        assert_eq!(window_title(false), format!("VIctory Suspect {LABEL}"));
    }

    #[test]
    fn one_terminator_and_decimal_dot() {
        let v = caption(&window_title(true), 26.236);
        assert_eq!(v.last(), Some(&0));
        assert_eq!(v.iter().filter(|&&c| c == 0).count(), 1);
        assert_eq!(
            String::from_utf16(&v[..v.len() - 1]).unwrap(),
            format!("VIctory Suspect - NVIDIA Edition {LABEL} | 26.2 Real FPS")
        );
    }

    #[test]
    fn no_bogus_frame_rate_during_startup() {
        for fps in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(caption("x", fps), caption("x", 0.0));
            assert!(String::from_utf16_lossy(&caption("x", fps)).contains("-- Real FPS"));
        }
    }
}
