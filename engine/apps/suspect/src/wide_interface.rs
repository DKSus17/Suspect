//! What the title lays out, draws and shows for 16:9 keeps its place and its shape on a wider picture, once
//! [`crate::hud_virtual`] has given that an interface as wide as itself: `suspect-wide`, which Suspect Native has as well.
//! Here is what it needs of this version.

use suspect_wide::{Loader, Picture};

const LOADER: Loader = Loader {
    // SAFETY (all three): as the callers have it, which is what these ask for.
    call_site: |site, old, ours| unsafe { suspect_loader::call_site(site, old, ours) }.map_err(|e| e.to_string()),
    call_stub: |at, old, code| unsafe { suspect_loader::call_stub(at, old, code) }.map_err(|e| e.to_string()),
    detour: |at, entry, ours, original| {
        unsafe { suspect_loader::detour(at, entry, &[], ours, original) }.map_err(|e| e.to_string())
    },
};

/// For a picture of the size `output` with an interface laid out for `interface`. What does not fit the title is left as
/// the title has it, and so is everything on a picture that is not wider than 16:9.
///
/// # Safety
/// The title of [`suspect_wide::PROGRAM`] is mapped at `base`, none of its code runs yet, and [`crate::hud_virtual`]
/// has given it an interface of that size.
pub unsafe fn install(base: usize, output: (u32, u32), interface: (u32, u32)) {
    let edges = suspect_hle::modules::d3d12x::selected_edges();
    // SAFETY: by contract.
    for (part, done) in unsafe { suspect_wide::install(base, &LOADER, &Picture { output, interface, edges }) } {
        match done {
            Ok(()) => {
                if part == suspect_wide::BARS {
                    crate::letterbox::at_the_sides_gone();
                }
                tracing::info!("ultrawide: {part}");
            }
            Err(why) => tracing::warn!("ultrawide: not so that {part}: {why}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SUSPECT_TITLE_EXE=<the title's exe>`: laid out in memory, where none of it runs, with this version's own changes for a wide
    /// picture and then these, in the order of a start. So each place has the bytes that whatever goes there expects.
    #[test]
    #[ignore = "requires the retail scarlett.exe via SUSPECT_TITLE_EXE"]
    fn all_of_a_wide_picture_fits_the_title_and_this_versions_other_changes() {
        let file = std::fs::read(std::env::var("SUSPECT_TITLE_EXE").unwrap()).unwrap();
        let hash = blake3::hash(&file).to_hex();
        assert_eq!(hash.as_str(), suspect_wide::PROGRAM);
        for (i, output) in [(5120, 1440), (3440, 1440), (2560, 1080), (3840, 1600), (3840, 1200), (3840, 1080), (5120, 2160), (3840, 2400)].into_iter().enumerate() {
            let base = laid_out(&file);
            crate::hud_virtual::install(base, &hash, &file, output).unwrap();
            let stage = suspect_hle::modules::d3d12x::selected_virtual_size(output).unwrap();
            // SAFETY: memory laid out like the title, of which nothing ever runs.
            let parts = unsafe {
                crate::hooks::ultrawide_output(&hash, base, false, output, stage).unwrap();
                crate::loading_art::install(&hash, base);
                suspect_wide::install(base, &LOADER, &Picture { output, interface: stage, edges: i % 2 == 1 })
            };
            assert_eq!(!parts.is_empty(), suspect_wide::wide(output), "{output:?}");
            parts.iter().for_each(|(part, done)| assert_eq!(done, &Ok(()), "{output:?}: {part}"));
        }
    }

    /// The title in memory as Windows would lay it out, for good.
    fn laid_out(file: &[u8]) -> usize {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
        const PREFERRED: u64 = 0x1_4000_0000;
        let info = suspect_pe::ImageInfo::parse(file).unwrap();
        // SAFETY: memory of the test's own, as large as the title says.
        let base = unsafe { VirtualAlloc(std::ptr::null(), info.size_of_image as usize, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE) } as usize;
        assert_ne!(base, 0);
        // SAFETY: the headers and the sections lie in the title.
        let put = |at: usize, bytes: &[u8]| unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (base + at) as *mut u8, bytes.len()) };
        let held = |s: &suspect_pe::SectionInfo| &file[s.file_offset as usize..][..s.file_size.min(s.virtual_size) as usize];
        put(0, &file[..0x400]);
        info.sections.iter().for_each(|s| put(s.rva as usize, held(s)));
        // Its own addresses, for where it lies now.
        let mut blocks = held(info.sections.iter().find(|s| s.name.starts_with(".reloc")).expect("it can be moved"));
        while let Some((head, rest)) = blocks.split_first_chunk::<8>() {
            let [page, bytes] = [0, 4].map(|at| u32::from_le_bytes(head[at..at + 4].try_into().unwrap()) as usize);
            if bytes < 8 {
                break;
            }
            for entry in rest[..bytes - 8].chunks_exact(2).map(|e| u16::from_le_bytes([e[0], e[1]])).filter(|e| e >> 12 == 10) {
                let place = (base + page + usize::from(entry & 0xFFF)) as *mut u64;
                // SAFETY: the table names places in the title.
                unsafe { place.write_unaligned(place.read_unaligned() - PREFERRED + base as u64) };
            }
            blocks = &rest[bytes - 8..];
        }
        base
    }
}
