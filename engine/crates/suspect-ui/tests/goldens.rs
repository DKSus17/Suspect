use suspect_ui::backdrop;
use suspect_ui::primitives::{FramePacket, OutputSpec};
use suspect_ui::raster::render;
use suspect_ui::shade::UiParams;
use suspect_ui::text::{ATLAS_SIZE, TextSystem};
use suspect_ui::views::{Scene, SceneState, build};
use sha2::{Digest, Sha256};

const GOLDENS_1080P: [(Scene, &str); 4] = [
    (
        Scene::LauncherHome,
        "6da0b42095551f9de59b9662c2a9291ea9d378b76eef30cde6457174a6c5c01d",
    ),
    (
        Scene::LauncherGraphics,
        "3ce37780debf9dfc51191786c3ada546691d18815ddd14b368fd432a3a4737cb",
    ),
    (
        Scene::IngameQuicksheetHud,
        "fe9a5af3d335d9dc2311096afee4f0858490ae0dc8846fdc347d2689ee32965c",
    ),
    (
        Scene::IngameCompactHud,
        "19491bec5ee22e1d00d801e758cc2d3435d1d144929dabfda60b735484ffbb7b",
    ),
];

fn rendered_hash(scene: Scene, width: u32, height: u32) -> String {
    let mut text = TextSystem::new();
    let mut packet = FramePacket::with_capacity();
    build(
        scene,
        &mut packet,
        &mut text,
        OutputSpec::new(width, height, 1),
        1,
        &SceneState::default(),
    )
    .unwrap();
    let bg = backdrop::for_scene(scene.is_launcher(), width, height, None);
    let image = render(
        &packet,
        &bg,
        text.atlas().pixels(),
        ATLAS_SIZE,
        UiParams::default(),
    );
    Sha256::digest(&image.rgba)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn procedural_1080p_scenes_match_their_goldens() {
    let mismatches: Vec<String> = GOLDENS_1080P
        .iter()
        .filter_map(|(scene, golden)| {
            let actual = rendered_hash(*scene, 1920, 1080);
            (actual != *golden).then(|| format!("{}: {actual}", scene.file_name()))
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "golden mismatch:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn rendering_twice_is_bit_identical() {
    assert_eq!(
        rendered_hash(Scene::IngameQuicksheetHud, 640, 360),
        rendered_hash(Scene::IngameQuicksheetHud, 640, 360)
    );
}
