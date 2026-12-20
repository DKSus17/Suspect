// SPDX-License-Identifier: GPL-3.0-or-later
//! The PC's facts on Linux, read from /proc, /sys and the programs the system has.

use crate::gpu::{self, Pc};
use crate::linux::output_of;
use crate::platform;
use std::path::{Path, PathBuf};

pub fn free_gb(path: &Path) -> Option<u64> {
    let mut at = path;
    while !at.exists() {
        at = at.parent()?;
    }
    platform::parse_df_free_gb(&output_of("df", &["-Pk", "--", &at.to_string_lossy()]))
}

fn drm_mode() -> Option<(u32, u32, u32)> {
    let mut connectors: Vec<PathBuf> = std::fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("card") && n.contains('-')))
        .collect();
    connectors.sort();
    connectors.iter().find_map(|c| {
        let read = |name: &str| std::fs::read_to_string(c.join(name)).ok();
        platform::parse_drm_mode(&read("status")?, &read("modes")?).map(|(w, h)| (w, h, 0))
    })
}

pub fn read() -> Pc {
    let vk = platform::parse_vulkaninfo(&output_of("vulkaninfo", &["--summary"]));
    let smi = platform::parse_nvidia_smi(&output_of("nvidia-smi", &[platform::SMI_QUERY, "--format=csv,noheader,nounits"]));
    let mut pc = gpu::of_cards(platform::cards_of(&vk, &smi), None);
    if let Some((w, h, hz)) = platform::parse_xrandr_mode(&output_of("xrandr", &["--current"])).or_else(drm_mode) {
        (pc.width, pc.height, pc.refresh) = (w, h, hz);
    }
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    pc.cpu = platform::parse_cpu_name(&cpuinfo).unwrap_or_default();
    (pc.cores, pc.threads) = platform::parse_cpu_counts(&cpuinfo);
    if let Some((total, available, swap)) = std::fs::read_to_string("/proc/meminfo").ok().as_deref().and_then(platform::parse_meminfo) {
        (pc.ram_mb, pc.free_ram_mb, pc.commit_free_mb) = (total, available, available + swap);
    }
    pc.windows = format!("Linux {}", std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim());
    pc
}
