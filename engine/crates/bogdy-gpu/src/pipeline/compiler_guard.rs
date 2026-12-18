//! The one place the host's pipelines are created, with the shader's name for the log.

use bogdy_shader::HwStage;
use bogdy_shader::emit::host::{PipelineDesc, create_pipeline};
use windows::Win32::Graphics::Direct3D12::ID3D12PipelineState;
use windows::core::Result;

thread_local! {
    // The shared Host calls its creator synchronously on the preparation worker.
    // Keep only the container identity, never a driver blob or live pipeline key.
    static OFFLINE: std::cell::Cell<Option<(u64, HwStage)>> = const { std::cell::Cell::new(None) };
}

/// Identify the shader under test for one offline check, including replacements.
pub fn with_offline_shader<T>(hash: &str, stage: HwStage, check: impl FnOnce() -> T) -> T {
    struct Restore(Option<(u64, HwStage)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OFFLINE.set(self.0);
        }
    }
    let id = u64::from_str_radix(hash, 16).ok().filter(|_| hash.len() == 16);
    let _restore = Restore(OFFLINE.replace(id.map(|id| (id, stage))));
    check()
}

// Format only on a fault or an explicitly traced native call. The partner
// follows translate::check_pipeline and has no source container of its own.
#[cfg(any(test, feature = "diagnostics"))]
fn shader_label(blob: Option<&str>) -> String {
    if blob.is_some() {
        return crate::pipeline::blobs::label_now();
    }
    let Some((hash, stage)) = OFFLINE.get() else {
        return "offline (container unavailable)".into();
    };
    let partner = match stage {
        HwStage::Cs => "",
        HwStage::Vs | HwStage::Ms => " + stub pixel",
        _ => " + stub vertex",
    };
    match crate::shader_replace::stage_name(stage) {
        Some(name) => format!("{name} container={hash:016x}{partner}"),
        None => format!("{stage:?} container={hash:016x}{partner}"),
    }
}

/// The offline host uses the selected hardware device. WARP uses the
/// shader crate's direct creator and never enters this function.
pub(crate) unsafe fn offline(desc: PipelineDesc<'_>) -> Result<ID3D12PipelineState> {
    #[cfg(feature = "diagnostics")]
    tracing::trace!(shaders = %shader_label(None), "offline pipeline: entering driver");
    // SAFETY: the offline host keeps the descriptor and its data live.
    let result = unsafe { create_inner(desc, None, "offline") };
    #[cfg(feature = "diagnostics")]
    tracing::trace!(shaders = %shader_label(None), success = result.is_ok(), "offline pipeline: driver returned");
    result
}

/// The caller must supply a valid, live D3D12 descriptor and device.
pub(crate) unsafe fn create(
    desc: PipelineDesc<'_>,
    name: &str,
    mode: &str,
) -> Result<ID3D12PipelineState> {
    // SAFETY: the caller keeps the descriptor and its data live.
    unsafe { create_inner(desc, Some(name), mode) }
}

unsafe fn create_inner(
    desc: PipelineDesc<'_>,
    _blob: Option<&str>,
    _mode: &str,
) -> Result<ID3D12PipelineState> {
    // SAFETY: the caller keeps the referenced data alive.
    unsafe { create_pipeline(desc) }
}

#[cfg(test)]
mod tests {
    use super::{HwStage, shader_label, with_offline_shader};

    #[test]
    fn compiler_guard_offline_labels_only_the_checked_container_and_its_stub() {
        let hash = blake3::hash(b"");
        for (stage, expected) in [
            (HwStage::Cs, "compute container=af1349b9f5f9a1a6"),
            (HwStage::Vs, "vertex container=af1349b9f5f9a1a6 + stub pixel"),
            (HwStage::Ms, "mesh container=af1349b9f5f9a1a6 + stub pixel"),
            (HwStage::Ps, "pixel container=af1349b9f5f9a1a6 + stub vertex"),
        ] {
            let label = with_offline_shader(&hash.to_hex()[..16], stage, || shader_label(None));
            assert_eq!(label, expected);
        }
    }

    #[test]
    fn compiler_guard_offline_context_is_scoped_and_separate_from_live_labels() {
        let live = crate::pipeline::blobs::label_now();
        with_offline_shader("0000000000000002", HwStage::Cs, || {
            let outer = shader_label(None);
            assert_eq!(outer, "compute container=0000000000000002");
            let result = with_offline_shader("0098123456789abc", HwStage::Ps, || {
                assert_ne!(shader_label(None), outer);
                assert_eq!(shader_label(Some("driver blob")), live);
                Err::<(), _>("refused")
            });
            assert_eq!(result, Err("refused"));
            assert_eq!(shader_label(None), outer);
        });
        assert_eq!(shader_label(None), "offline (container unavailable)");
    }
}
