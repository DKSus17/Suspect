//! VIctory Suspect's visible identity. The notices of the projects it comes from stay unchanged.

pub const WINDOW_TITLE: &str = "VIctory Suspect - NVIDIA Edition";

/// The product name shown to the player (overlay headers, message boxes).
pub const PRODUCT_NAME: &str = "VICTORY SUSPECT";
pub const EDITION: &str = "NVIDIA Edition";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

static BUILD: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// The program's build: `<version>-<commit>` in a release build, `dev` otherwise.
pub fn set_build(id: &'static str) {
    let _ = BUILD.set(id);
}

/// The commit this build was made from; `None` in a build that does not say.
pub fn commit() -> Option<&'static str> {
    BUILD.get()?.strip_prefix(VERSION)?.strip_prefix('-').filter(|c| !c.is_empty())
}
/// The version as it is shown: [`VERSION`] is the same one as tools order it.
pub const LABEL: &str = match (
    env!("CARGO_PKG_VERSION_PATCH").as_bytes(),
    env!("CARGO_PKG_VERSION_PRE").as_bytes(),
) {
    ([b'0'], []) => concat!("v", env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR")),
    _ => concat!("v", env!("CARGO_PKG_VERSION")),
};

pub fn window_title_wide() -> &'static [u16] {
    static WORDS: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| WINDOW_TITLE.encode_utf16().chain([0]).collect())
}

/// The VIctory Suspect logo (project artwork, multi-size ICO: 16 to 256 px, PNG
/// frames) used as the program's icon resource.
pub fn icon_file() -> Vec<u8> {
    include_bytes!("../assets/victory-suspect.ico").to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_multi_size_ico() {
        let ico = icon_file();
        assert_eq!(&ico[..4], &[0, 0, 1, 0], "ICO header");
        let images = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
        assert!(images >= 4, "{images} images");
        for i in 0..images {
            let entry = &ico[6 + 16 * i..22 + 16 * i];
            let size = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
            let at = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
            assert!(size > 0 && at + size <= ico.len(), "image {i} inside the file");
        }
    }

    #[test]
    fn the_shown_version_is_the_packages() {
        let shown = LABEL.strip_prefix('v').unwrap();
        assert!(shown == VERSION || format!("{shown}.0") == VERSION);
    }

    #[test]
    fn the_window_title_is_unchanged() {
        assert_eq!(WINDOW_TITLE, "VIctory Suspect - NVIDIA Edition");
    }
}