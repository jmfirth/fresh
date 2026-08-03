// Consolidated visual regression tests
// These two tests exercise as many UI states as possible in minimal screenshots
// Additional functional tests preserve important assertions from original tests

use crate::common::fake_lsp::FakeLspServer;
use crate::common::harness::{copy_plugin, copy_plugin_lib, EditorTestHarness};
use crate::common::tracing::init_tracing_from_env;
use crate::common::visual_testing::{
    canonical_dark_desktop_scenarios, representative_light_desktop_scenarios,
    write_canonical_desktop_project, CanonicalDesktopScenario, DesktopFocusOwner,
    DesktopProofScene, DesktopReviewTheme, ReviewReference, VisualFlow,
};
use crossterm::event::{KeyCode, KeyModifiers};
use fresh::config::{
    Config, ExplorerWidth, FileExplorerSide, StatusBarElement, TerminalShellConfig,
};
use fresh::model::event::{Event, OverlayFace, SplitDirection};
use fresh::test_api::Action;
use fresh::view::overlay::OverlayNamespace;
use fresh::view::ui::FileExplorerLayout;
use fresh_core::api::PluginCommand;
use portable_pty::{native_pty_system, PtySize};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::fs;
use std::path::Path;
use std::process::Command;

// These are migration-only old-shell witnesses. Delete them together with the
// old shell and its migration gate at the daily-driver cutover (#3BDF); their purpose
// is rollback confidence while the desktop shell is being introduced, not a
// permanent classic/desktop regression matrix.

const LEGACY_MIGRATION_TERMINAL_READY: &str = "LEGACY_MIGRATION_TERMINAL_READY";
const CANONICAL_DESKTOP_TERMINAL_READY: &str = "CANONICAL_DESKTOP_TERMINAL_READY";
const CANONICAL_DESKTOP_SURVIVAL_STAGING_WIDTH: u16 = 120;
const CANONICAL_DESKTOP_SURVIVAL_STAGING_HEIGHT: u16 = 35;
const ETV8_BEFORE_COMMIT: &str = "52fcf23587df55eecdba1d22f21998255eceae83";
const BOTTOM_PANEL_REVIEW_BEFORE_COMMIT: &str = "d24cbd733";
const BOTTOM_PANEL_REVIEW_SOURCE_COMMIT: &str = "6284420c5";
const UTILITY_POLICY_REVIEW_BEFORE_COMMIT: &str = "0c92614e5";
const UTILITY_POLICY_REVIEW_SOURCE_COMMIT: &str = "f125e9778";
const UTILITY_MODES_REVIEW_BEFORE_COMMIT: &str = "2381088f60a63e3350bd65ea10847c2c4e3cd489";
const UTILITY_MODES_REVIEW_SOURCE_COMMIT: &str = "57fe396eb";
const TERMINAL_RAIL_REVIEW_BEFORE_COMMIT: &str = "eb64cdc073b9c6a5ce9df1300e29c8833ca9de7c";
const TERMINAL_RAIL_REVIEW_SOURCE_COMMIT: &str = "d0fcf659c";
const TRANSIENT_SURFACES_REVIEW_BEFORE_COMMIT: &str = "c5925d5f992b39a0e89fbc5d84a63c1a7018cbbf";
const TRANSIENT_SURFACES_REVIEW_SOURCE_COMMIT: &str = "0f539345c3fbf5300a91d17192ca6678cfebd357";
const TRANSIENT_SURFACES_REVIEW_HANDOFF_COMMIT: &str = "be8ccdcec8ab2c96afedebe3bdb1bc7d84d55b46";
const PERSISTENT_WORKBENCH_REVIEW_BEFORE_COMMIT: &str = "acce29b50cc504cb36eb337fe87d14586ab91960";
const APPLICATION_FRAME_REVIEW_BEFORE_COMMIT: &str = "24831ecf4";
const SIDEBAR_HEADER_REVIEW_BEFORE_COMMIT: &str = "b422894eb8d63bbfc0bf1ae8847fe557fe0528a4";
const CHANGES_SIDEBAR_REVIEW_BEFORE_COMMIT: &str = "6e63cac01";
const FIND_SIDEBAR_REVIEW_BEFORE_COMMIT: &str = "f8fcde4935395122eb7963d7b0096d5b9fe0d0af";
const CUSTOM_BACKGROUND_THEME: &str = r#"{
  "name": "5jkr-opaque-rgb",
  "editor": {
    "bg": [7, 17, 27],
    "fg": [220, 225, 230],
    "selection_bg": [47, 67, 87],
    "current_line_bg": [17, 27, 37],
    "line_number_bg": [7, 17, 27],
    "after_eof_bg": [7, 17, 27]
  },
  "ui": {
    "compose_margin_bg": [7, 17, 27],
    "terminal_bg": [7, 17, 27]
  }
}"#;

fn persistent_workbench_review_flow(
    scenario: &CanonicalDesktopScenario,
    after_commit: &str,
    flow_suffix: Option<&str>,
) -> anyhow::Result<VisualFlow> {
    let mut review_context =
        scenario.review_context(PERSISTENT_WORKBENCH_REVIEW_BEFORE_COMMIT, after_commit);
    review_context.scene = format!("#56C4 {}", review_context.scene);
    review_context.focus_owner = "step-specific workbench region".into();
    review_context.references.extend([
        ReviewReference::identifier("ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e"),
        ReviewReference::identifier("ttt.mp4 sha256:fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72 timestamps:03.500,04.500,05.500,07.500,09.500,11.500,14.500,16.500,22.500"),
        ReviewReference::identifier("fresh-demo2.gif sha256:31ef71464e9748ce446fe8506129dde7d69c025b9a26b159e59a13721dcd402b timestamps:00.500,07.500,08.500,12.500,15.500,21.500,24.500"),
        ReviewReference::identifier("#56C4:one-quiet-desktop-editor"),
        ReviewReference::identifier("#56C4:2026-07-23-live-build-refinement"),
        ReviewReference::identifier(
            "Persistent Workbench #56C4:identical integrated before fixture",
        ),
    ]);
    review_context.constitution_clauses = vec![
        "Hierarchy before decoration".into(),
        "Border budget".into(),
        "Spacing and alignment".into(),
        "Focus grammar".into(),
        "Sidebar".into(),
        "Document tabs and splits".into(),
        "Bottom panel".into(),
        "Status and command surfaces".into(),
        "Canonical proof scenes".into(),
        "Editor-first survival policy".into(),
    ];

    let flow_name = flow_suffix.map_or_else(
        || format!("Persistent Workbench #56C4 {}", scenario.id),
        |suffix| format!("Persistent Workbench #56C4 {suffix}"),
    );
    Ok(VisualFlow::new(
        &flow_name,
        "Persistent Workbench #56C4 Review",
        "Identical integrated-fixture evidence for the targeted persistent-chrome refinement.",
    )
    .with_review_context(review_context)?)
}

fn persistent_workbench_review_scenarios() -> Vec<CanonicalDesktopScenario> {
    let mut scenarios = canonical_dark_desktop_scenarios()
        .into_iter()
        .chain(representative_light_desktop_scenarios())
        .collect::<Vec<_>>();
    let mut light_modality = scenarios
        .iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::Modality
                && scenario.theme == DesktopReviewTheme::Dark
        })
        .expect("dark modality supplies the identical canonical fixture")
        .clone();
    light_modality.id = "light-modality-120x35-command-palette".into();
    light_modality.theme = DesktopReviewTheme::Light;
    scenarios.push(light_modality);

    // The default theme is the real out-of-box experience. Keep a constrained
    // two-pane + utility-panel witness matching the remote/mobile live-build
    // state that exposed the saturated focused-tab slab and clipped fragments.
    let mut default_constrained = scenarios
        .iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::FocusTransfer
                && scenario.focus_owner == DesktopFocusOwner::Panel
                && scenario.grid == crate::common::visual_testing::CellGrid::new(80, 24)
                && scenario.theme == DesktopReviewTheme::Dark
        })
        .expect("dark constrained panel scene supplies identical fixture")
        .clone();
    default_constrained.id = "high-contrast-focus-transfer-80x24-bottom-panel".into();
    default_constrained.theme = DesktopReviewTheme::HighContrast;
    scenarios.push(default_constrained);
    scenarios
}

fn terminal_background_review_scenarios() -> Vec<CanonicalDesktopScenario> {
    let canonical = persistent_workbench_review_scenarios();
    let clone_scene = |theme: DesktopReviewTheme,
                       scene: DesktopProofScene,
                       focus: DesktopFocusOwner,
                       grid: crate::common::visual_testing::CellGrid,
                       id: &str| {
        let mut scenario = canonical
            .iter()
            .find(|candidate| {
                candidate.scene == scene && candidate.focus_owner == focus && candidate.grid == grid
            })
            .expect("background proof reuses an accepted canonical geometry")
            .clone();
        scenario.theme = theme;
        scenario.id = id.into();
        scenario
    };

    let mut mosh_composition = clone_scene(
        DesktopReviewTheme::Terminal,
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Panel,
        crate::common::visual_testing::CellGrid::new(120, 35),
        "terminal-host-blue-mosh-composition-92x40",
    );
    mosh_composition.grid = crate::common::visual_testing::CellGrid::new(92, 40);
    mosh_composition.surfaces.side_by_side_split = false;

    vec![
        clone_scene(
            DesktopReviewTheme::Terminal,
            DesktopProofScene::IntendedComposition,
            DesktopFocusOwner::Editor,
            crate::common::visual_testing::CellGrid::new(120, 35),
            "terminal-host-blue-intended-composition-120x35",
        ),
        clone_scene(
            DesktopReviewTheme::Terminal,
            DesktopProofScene::FocusTransfer,
            DesktopFocusOwner::Panel,
            crate::common::visual_testing::CellGrid::new(80, 24),
            "terminal-host-blue-utility-80x24",
        ),
        mosh_composition,
        clone_scene(
            DesktopReviewTheme::Terminal,
            DesktopProofScene::Survival,
            DesktopFocusOwner::Editor,
            crate::common::visual_testing::CellGrid::new(60, 16),
            "terminal-host-blue-survival-60x16",
        ),
        clone_scene(
            DesktopReviewTheme::Dark,
            DesktopProofScene::IntendedComposition,
            DesktopFocusOwner::Editor,
            crate::common::visual_testing::CellGrid::new(120, 35),
            "opaque-dark-intended-composition-120x35",
        ),
        clone_scene(
            DesktopReviewTheme::Light,
            DesktopProofScene::FocusTransfer,
            DesktopFocusOwner::Sidebar,
            crate::common::visual_testing::CellGrid::new(80, 24),
            "opaque-light-focus-80x24",
        ),
        clone_scene(
            DesktopReviewTheme::HighContrast,
            DesktopProofScene::Survival,
            DesktopFocusOwner::Editor,
            crate::common::visual_testing::CellGrid::new(60, 16),
            "opaque-high-contrast-survival-60x16",
        ),
    ]
}

fn application_frame_review_scenarios() -> Vec<CanonicalDesktopScenario> {
    let mut scenarios = terminal_background_review_scenarios();
    let canonical = persistent_workbench_review_scenarios();
    let mut clone = |scene, focus, id: &str, theme| {
        let mut scenario = canonical
            .iter()
            .find(|candidate| {
                candidate.grid == crate::common::visual_testing::CellGrid::new(120, 35)
                    && candidate.scene == scene
                    && candidate.focus_owner == focus
            })
            .expect("application-frame proof reuses canonical 120x35 geometry")
            .clone();
        scenario.id = id.into();
        scenario.theme = theme;
        scenarios.push(scenario);
    };
    clone(
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Editor,
        "terminal-host-blue-utility-120x35-editor",
        DesktopReviewTheme::Terminal,
    );
    clone(
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Panel,
        "terminal-host-blue-utility-120x35-panel",
        DesktopReviewTheme::Terminal,
    );

    let mut pressure = canonical
        .iter()
        .find(|candidate| {
            candidate.grid == crate::common::visual_testing::CellGrid::new(80, 24)
                && candidate.scene == DesktopProofScene::ConstrainedDailyUse
        })
        .expect("application-frame proof reuses canonical status-pressure geometry")
        .clone();
    pressure.id = "opaque-dark-status-pressure-80x24".into();
    pressure.theme = DesktopReviewTheme::Dark;
    scenarios.push(pressure);
    scenarios
}

fn transient_surfaces_review_flow(
    scenario: &CanonicalDesktopScenario,
    suffix: &str,
) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        TRANSIENT_SURFACES_REVIEW_BEFORE_COMMIT,
        TRANSIENT_SURFACES_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#4659 {suffix}");
    review_context.focus_owner = "step-specific transient surface".into();
    review_context.references.extend([
        ReviewReference::identifier("#4659:transient-desktop-surfaces"),
        ReviewReference::identifier(format!(
            "source-review-handoff:{TRANSIENT_SURFACES_REVIEW_HANDOFF_COMMIT}"
        )),
        ReviewReference::identifier("#ETV8:canonical-desktop-matrix"),
        ReviewReference::identifier("#8YZW:terminal-first-bottom-panel"),
    ]);
    review_context.constitution_clauses = vec![
        "Product silhouette".into(),
        "Sidebar".into(),
        "Canonical proof scenes".into(),
        "Focus grammar".into(),
        "Overlays".into(),
        "Status and command surfaces".into(),
        "Editor-first survival policy".into(),
    ];

    Ok(VisualFlow::new(
        &format!("Transient Surfaces #4659 {suffix}"),
        "Transient Surfaces #4659 Review",
        "Corrected-source evidence layered onto the unchanged #ETV8/#8YZW canonical matrix.",
    )
    .with_review_context(review_context)?)
}

/// Keep #8YZW's review artifacts distinct from the prior #ETV8 canonical
/// publication. The scene fixture remains the same ratified matrix, while the
/// flow name, provenance, and reference make this panel-specific evidence
/// independently reviewable.
fn bottom_panel_review_flow(scenario: &CanonicalDesktopScenario) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        BOTTOM_PANEL_REVIEW_BEFORE_COMMIT,
        BOTTOM_PANEL_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#8YZW {}", review_context.scene);
    review_context.references.push(ReviewReference::identifier(
        "#8YZW:terminal-first-bottom-panel",
    ));

    let flow_name = format!("Bottom Panel #8YZW {}", scenario.id);
    Ok(VisualFlow::new(
        &flow_name,
        "Bottom Panel #8YZW Review",
        "Task-specific canonical evidence. Ratatui text is authoritative and SVG is review-only.",
    )
    .with_review_context(review_context)?)
}

/// The pointer sequence is an additional flow, not a second capture of the
/// panel-focused canonical scene. Its own flow name prevents publication from
/// overwriting that one member of the 12-scene matrix.
fn bottom_panel_pointer_review_flow(
    scenario: &CanonicalDesktopScenario,
) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        BOTTOM_PANEL_REVIEW_BEFORE_COMMIT,
        BOTTOM_PANEL_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#8YZW pointer flow {}", review_context.scene);
    review_context.references.push(ReviewReference::identifier(
        "#8YZW:terminal-first-bottom-panel-pointer-flow",
    ));

    let flow_name = format!("Bottom Panel #8YZW Pointer {}", scenario.id);
    Ok(VisualFlow::new(
        &flow_name,
        "Bottom Panel #8YZW Pointer Review",
        "Dark pointer-driven evidence for the task-specific action rail and shared separator.",
    )
    .with_review_context(review_context)?)
}

/// Keep QPSD's evidence separate from the original panel publication. Its
/// fixtures exercise the same canonical scenes, but populate the single dock
/// with the terminal plus stable Problems and References targets.
fn utility_policy_review_flow(scenario: &CanonicalDesktopScenario) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        UTILITY_POLICY_REVIEW_BEFORE_COMMIT,
        UTILITY_POLICY_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#QPSD {}", review_context.scene);
    review_context
        .references
        .push(ReviewReference::identifier("#QPSD:utility-target-policy"));

    let flow_name = format!("Utility Policy #QPSD {}", scenario.id);
    Ok(VisualFlow::new(
        &flow_name,
        "Utility Policy #QPSD Review",
        "Task-specific utility-target evidence. Ratatui text is authoritative and SVG is review-only.",
    )
    .with_review_context(review_context)?)
}

/// The arbitration sequence is intentionally distinct from the matrix: it
/// proves the visible order and MRU fallback for heterogeneous dock targets.
fn utility_policy_arbitration_review_flow(
    scenario: &CanonicalDesktopScenario,
) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        UTILITY_POLICY_REVIEW_BEFORE_COMMIT,
        UTILITY_POLICY_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#QPSD arbitration {}", review_context.scene);
    review_context.references.push(ReviewReference::identifier(
        "#QPSD:terminal-problems-references-arbitration",
    ));

    let flow_name = format!("Utility Policy #QPSD Arbitration {}", scenario.id);
    Ok(VisualFlow::new(
        &flow_name,
        "Utility Policy #QPSD Arbitration Review",
        "Dark terminal, Problems, and References selection/close sequence.",
    )
    .with_review_context(review_context)?)
}

fn utility_modes_review_flow(scenario: &CanonicalDesktopScenario) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        UTILITY_MODES_REVIEW_BEFORE_COMMIT,
        UTILITY_MODES_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#VYAF {}", review_context.scene);
    review_context.references.extend([
        ReviewReference::identifier("#VYAF:output-issues-terminal-modes"),
        ReviewReference::identifier(
            "ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e",
        ),
    ]);
    review_context.constitution_clauses.extend([
        "Bottom panel".into(),
        "Adaptive desktop tabs".into(),
        "Hierarchy before decoration".into(),
    ]);
    VisualFlow::new(
        &format!("Utility Modes #VYAF {}", scenario.id),
        "Utility Modes #VYAF Review",
        "Stable Output, Issues, and Terminal selectors over the singleton UtilityDock.",
    )
    .with_review_context(review_context)
    .map_err(Into::into)
}

fn terminal_rail_review_flow(scenario: &CanonicalDesktopScenario) -> anyhow::Result<VisualFlow> {
    let mut review_context = scenario.review_context(
        TERMINAL_RAIL_REVIEW_BEFORE_COMMIT,
        TERMINAL_RAIL_REVIEW_SOURCE_COMMIT,
    );
    review_context.scene = format!("#CFCX {}", review_context.scene);
    review_context.references.extend([
        ReviewReference::identifier("#CFCX:vertical-terminal-session-rail"),
        ReviewReference::identifier(
            "ttt.mp4 sha256:fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72 timestamps:15.500,16.500,17.500",
        ),
    ]);
    review_context.constitution_clauses.extend([
        "Bottom panel".into(),
        "Border budget".into(),
        "Hierarchy before decoration".into(),
        "Editor-first survival policy".into(),
    ]);
    VisualFlow::new(
        &format!("Terminal Rail #CFCX {}", scenario.id),
        "Terminal Rail #CFCX Review",
        "Plural live PTYs nested behind the fixed Terminal mode using one content-local rail.",
    )
    .with_review_context(review_context)
    .map_err(Into::into)
}

/// The migration witness is expected to run on supported Unix CI/dev hosts.
/// Windows is explicitly ignored at the test declaration; other missing
/// terminal prerequisites are a broken test environment, not a green skip.
fn require_legacy_migration_terminal_support() {
    native_pty_system()
        .openpty(PtySize {
            rows: 1,
            cols: 1,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("legacy migration terminal witness requires a usable PTY on supported Unix hosts");
    assert!(
        Path::new("/bin/cat").exists(),
        "legacy migration terminal witness requires /bin/cat on supported Unix hosts"
    );
}

fn create_utility_policy_target(harness: &mut EditorTestHarness, name: &str, panel_id: &str) {
    let mode = if name.contains("Problems") || name.contains("Issues") {
        "diagnostics-list"
    } else {
        "utility-policy-review"
    };
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: name.into(),
            mode: mode.into(),
            read_only: true,
            entries: Vec::new(),
            ratio: 0.7,
            direction: Some("horizontal".into()),
            panel_id: Some(panel_id.into()),
            show_line_numbers: false,
            show_cursors: false,
            editing_disabled: true,
            line_wrap: Some(false),
            before: false,
            role: Some("utility_dock".into()),
            scrollable: Some(false),
            request_id: None,
        })
        .unwrap();
}

/// Add stable targets only to scenes where the canonical contract explicitly
/// asks for an open panel. This makes non-panel cells an exact shell-regression
/// witness while publishing the heterogeneous dock hierarchy where it belongs.
fn realize_utility_policy_scenario(scenario: &CanonicalDesktopScenario) -> EditorTestHarness {
    let mut harness = realize_canonical_desktop_scenario(scenario);
    if !scenario.surfaces.panel_desired_open {
        return harness;
    }

    create_utility_policy_target(&mut harness, "*Problems*", "qpsd-problems");
    create_utility_policy_target(&mut harness, "*References*", "qpsd-references");
    match scenario.focus_owner {
        DesktopFocusOwner::Editor => harness.api_mut().dispatch(Action::FocusEditor),
        DesktopFocusOwner::Sidebar => harness.api_mut().dispatch(Action::FocusFileExplorer),
        DesktopFocusOwner::Panel => {}
        DesktopFocusOwner::Palette => {}
    }
    harness.render().unwrap();
    harness
}

/// Realize semantic desktop-scene inputs through the public harness/editor
/// flows available before #732W/#ETV8 land. This deliberately does not assert
/// legacy effective visibility or capture a permanent desktop baseline.
fn realize_canonical_desktop_scenario(scenario: &CanonicalDesktopScenario) -> EditorTestHarness {
    let mut config = Config::default();
    config.editor.animations = false;
    // Occurrence highlighting has its own focused witnesses. Keeping it off
    // from construction makes canonical visual scenes deterministic: no
    // debounce started during file-open can later repaint an unrelated raw
    // background-oracle cell.
    config.editor.highlight_occurrences = false;
    config.theme = scenario.theme.as_config_name().into();
    config.file_explorer.width = ExplorerWidth::Columns(scenario.surfaces.sidebar_width);
    if scenario.scene == DesktopProofScene::ConstrainedDailyUse {
        // Deliberately over-subscribe the right rail. The screenshot must show
        // critical Local/Trusted state surviving while low-value Palette/Clock
        // hints disappear, rather than merely exercising status code with a
        // layout that happens to fit.
        config.editor.status_bar.left = vec![StatusBarElement::Filename, StatusBarElement::Cursor];
        config.editor.status_bar.right = vec![
            StatusBarElement::Palette,
            StatusBarElement::Clock,
            StatusBarElement::LineEnding,
            StatusBarElement::Encoding,
            StatusBarElement::Language,
            StatusBarElement::RemoteIndicator,
            StatusBarElement::WorkspaceTrust,
        ];
        config.editor.status_bar.separator = " | ".to_string();
    }
    if scenario.surfaces.panel_desired_open {
        config.terminal.shell = Some(TerminalShellConfig {
            command: "/bin/cat".to_string(),
            args: Vec::new(),
        });
    }

    // Survival starts roomy so every desired region and the live PTY can be
    // proven before the 60x16 policy is allowed to collapse presentation.
    // Waiting for panel output after shrinking would hang once #732W hides it.
    let initial_grid = if scenario.survival.is_some() {
        (
            CANONICAL_DESKTOP_SURVIVAL_STAGING_WIDTH,
            CANONICAL_DESKTOP_SURVIVAL_STAGING_HEIGHT,
        )
    } else {
        (scenario.grid.width, scenario.grid.height)
    };
    let mut harness =
        EditorTestHarness::with_temp_project_and_config(initial_grid.0, initial_grid.1, config)
            .unwrap();
    let project_dir = harness.project_dir().unwrap();
    write_canonical_desktop_project(&project_dir).unwrap();

    // Open the selected explorer document last. The one dirty document is
    // edited through real input and remains dirty when focus moves elsewhere.
    for document in scenario
        .documents
        .documents()
        .iter()
        .filter(|document| document.relative_path != "src/workbench.rs")
    {
        harness
            .open_file(&project_dir.join(document.relative_path))
            .unwrap();
        if document.dirty {
            harness.type_text("// unsaved canonical edit\n").unwrap();
        }
    }
    harness
        .open_file(&project_dir.join("src/workbench.rs"))
        .unwrap();

    if scenario.surfaces.side_by_side_split {
        harness.api_mut().dispatch(Action::SplitVertical);
        harness.render().unwrap();
    }

    if scenario.surfaces.sidebar_desired_open {
        harness.api_mut().dispatch(Action::FocusFileExplorer);
        let selection_bg = harness.editor().theme().selection_bg;
        harness
            .wait_until(|h| {
                find_text_in_file_explorer(h, scenario.selected_explorer_row)
                    .and_then(|(x, y)| h.get_cell_style(x, y))
                    .is_some_and(|style| style.bg == Some(selection_bg))
            })
            .unwrap();
    }

    if scenario.surfaces.panel_desired_open {
        // Production action: create/reuse the real UtilityDock leaf and attach
        // a real PTY. /bin/cat keeps output deterministic and the session live.
        harness.api_mut().dispatch(Action::OpenTerminalInDock);
        let terminal_buffer = harness.editor().active_buffer_id();
        let terminal_id = harness
            .editor()
            .active_window()
            .get_terminal_id(terminal_buffer)
            .expect("canonical panel input requires a live terminal in UtilityDock");
        harness
            .editor()
            .terminal_manager()
            .get(terminal_id)
            .expect("canonical UtilityDock terminal handle must exist")
            .write(format!("{CANONICAL_DESKTOP_TERMINAL_READY}\n").as_bytes());
        harness
            .wait_until(|h| {
                h.screen_to_string()
                    .matches(CANONICAL_DESKTOP_TERMINAL_READY)
                    .count()
                    == 2
            })
            .unwrap();
    }

    match scenario.focus_owner {
        DesktopFocusOwner::Editor => {
            if scenario.surfaces.panel_desired_open {
                // Leave the desired panel open and move from its leaf to a
                // regular editor leaf through the production split action.
                harness.api_mut().dispatch(Action::NextSplit);
            }
            harness.api_mut().dispatch(Action::FocusEditor);
        }
        DesktopFocusOwner::Sidebar => {
            assert!(
                harness.editor().file_explorer_visible(),
                "canonical sidebar must remain visible before refocusing"
            );
            if scenario.surfaces.panel_desired_open {
                // Terminal output can legitimately re-enter terminal mode
                // while its leaf is active. Move to a workbench leaf first,
                // then prove the public explorer action owns focus.
                harness.api_mut().dispatch(Action::NextSplit);
            }
            harness.api_mut().dispatch(Action::FocusFileExplorer);
            assert!(
                harness.editor().file_explorer_is_focused(),
                "public FocusFileExplorer must synchronously transfer focus"
            );
        }
        DesktopFocusOwner::Panel => {
            // OpenTerminalInDock already focuses the existing UtilityDock leaf.
            assert!(scenario.surfaces.panel_desired_open);
        }
        DesktopFocusOwner::Palette => {
            harness.api_mut().dispatch(Action::FocusEditor);
            harness.api_mut().dispatch(Action::CommandPalette);
            harness.type_text("split").unwrap();
        }
    }
    harness.render().unwrap();
    if scenario.surfaces.sidebar_desired_open {
        harness
            .wait_until(|h| find_text_in_file_explorer(h, scenario.selected_explorer_row).is_some())
            .unwrap();
    }
    if scenario.focus_owner == DesktopFocusOwner::Sidebar {
        assert!(
            harness.editor().file_explorer_is_focused(),
            "sidebar scenario must finish with public FocusFileExplorer applied"
        );
    }
    if scenario.survival.is_some() {
        harness
            .resize(scenario.grid.width, scenario.grid.height)
            .unwrap();
    }
    harness
}

fn realize_custom_background_scenario(use_terminal_bg: bool) -> EditorTestHarness {
    let scenario = terminal_background_review_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.theme == DesktopReviewTheme::Dark
                && scenario.scene == DesktopProofScene::IntendedComposition
        })
        .expect("custom witness reuses intended-composition geometry");
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let themes_dir = harness.editor().dir_context().themes_dir();
    fs::create_dir_all(&themes_dir).unwrap();
    fs::write(
        themes_dir.join("5jkr-opaque-rgb.json"),
        CUSTOM_BACKGROUND_THEME,
    )
    .unwrap();
    harness.editor_mut().config_mut().editor.use_terminal_bg = use_terminal_bg;
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::ReloadThemes {
            apply_theme: Some("5jkr-opaque-rgb".into()),
        })
        .unwrap();
    harness.render().unwrap();
    assert_eq!(harness.editor().theme().name, "5jkr-opaque-rgb");
    harness
}

#[test]
#[cfg_attr(windows, ignore)]
fn desktop_application_frame_shares_the_adaptive_chrome_top_axis() {
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.grid == crate::common::visual_testing::CellGrid::new(120, 35)
                && scenario.scene == DesktopProofScene::IntendedComposition
                && scenario.focus_owner == DesktopFocusOwner::Editor
        })
        .expect("canonical 120x35 composition fixture");
    let harness = realize_canonical_desktop_scenario(&scenario);

    assert_eq!(harness.get_cell(0, 1).as_deref(), Some("┌"));
    assert_eq!(
        harness.get_cell(119, 1).as_deref(),
        Some(" "),
        "the editor must not outline empty chrome above its document tabs"
    );
    assert_eq!(harness.get_cell(0, 33).as_deref(), Some("└"));
    assert_eq!(harness.get_cell(119, 33).as_deref(), Some("┘"));

    // The sidebar retains its structural top edge while document tabs own
    // only their actual contours. Empty editor chrome after those contours is
    // deliberately open rather than connected by an ornamental rule.
    let top_axis = (0..120)
        .map(|x| harness.get_cell(x, 1).unwrap_or_default())
        .collect::<String>();
    assert!(top_axis.starts_with('┌') && top_axis.ends_with(' '));
    let frame_fg = harness.editor().theme().split_separator_fg;
    for x in 0..120 {
        let symbol = harness.get_cell(x, 1).unwrap_or_default();
        if matches!(symbol.as_str(), "─" | "┌" | "┐" | "┬" | "┼") {
            assert_eq!(
                harness.get_cell_style(x, 1).and_then(|style| style.fg),
                Some(frame_fg),
                "top-frame cell at x={x} must use the quiet structural color"
            );
        }
    }
    assert!(
        harness
            .screen_to_string()
            .lines()
            .nth(2)
            .is_some_and(|row| row.contains("Explor") && row.contains("workbench.rs")),
        "the padded Explorer/document identities must remain on the row immediately below the shared top axis"
    );

    // Global chrome aligns to the body interior instead of receiving another
    // box. The terminal edge cells on the open status footer stay empty.
    assert_eq!(harness.get_cell(0, 34).as_deref(), Some(" "));
    assert_eq!(harness.get_cell(119, 34).as_deref(), Some(" "));
}

fn rendered_explorer_axis(harness: &EditorTestHarness) -> (u16, u16) {
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rendered desktop shell");
    let explorer = shell.file_explorer.expect("visible Explorer geometry");
    let axis = match harness.editor().active_window().file_explorer_side {
        FileExplorerSide::Left => explorer.right().saturating_sub(1),
        FileExplorerSide::Right => explorer.x,
    };
    (axis, shell.main.y)
}

#[test]
#[cfg_attr(windows, ignore)]
fn desktop_frame_uses_actual_arms_at_split_to_utility_boundary() {
    let scenario = application_frame_review_scenarios()
        .into_iter()
        .find(|scenario| scenario.id == "terminal-host-blue-utility-120x35-editor")
        .expect("120x35 side-by-side UtilityDock fixture");
    let mut harness = realize_canonical_desktop_scenario(&scenario);

    for expected_side in [FileExplorerSide::Left, FileExplorerSide::Right] {
        if harness.editor().active_window().file_explorer_side != expected_side {
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
        }
        let terminal = canonical_terminal_content_rect(&harness);
        let utility = canonical_utility_boundary(&harness, terminal);
        let split_x = harness
            .editor()
            .get_separator_areas()
            .iter()
            .find(|(_, direction, _, y, length)| {
                *direction == SplitDirection::Vertical && y.saturating_add(*length) == utility.y
            })
            .map(|(_, _, x, _, _)| *x)
            .expect("editor vertical split must terminate at UtilityDock boundary");

        assert_eq!(
            harness.get_cell(split_x, utility.y).as_deref(),
            Some("┴"),
            "vertical editor split must contribute only an upward arm where it terminates at the horizontal UtilityDock boundary on the {expected_side:?} Explorer layout"
        );
    }
}

#[test]
#[cfg_attr(windows, ignore)]
fn compact_frame_explorer_top_divider_has_no_upward_arm() {
    let scenario = application_frame_review_scenarios()
        .into_iter()
        .find(|scenario| scenario.id == "opaque-dark-status-pressure-80x24")
        .expect("compact 80x24 Explorer fixture");
    let mut harness = realize_canonical_desktop_scenario(&scenario);

    for expected_side in [FileExplorerSide::Left, FileExplorerSide::Right] {
        if harness.editor().active_window().file_explorer_side != expected_side {
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
        }
        let (axis, top) = rendered_explorer_axis(&harness);
        assert_eq!(
            harness.get_cell(axis, top).as_deref(),
            Some("┬"),
            "the compact top perimeter has left/right/down arms but no upward arm on the {expected_side:?} Explorer layout"
        );
    }
}

fn find_ascii_text_in_rect(
    harness: &EditorTestHarness,
    text: &str,
    area: Rect,
) -> Option<(u16, u16)> {
    assert!(text.is_ascii(), "region text witness must be ASCII");
    let buffer = harness.buffer();
    let text_width = u16::try_from(text.len()).ok()?;
    if text_width > area.width {
        return None;
    }

    for y in area.y..area.bottom() {
        for x in area.x..=area.right() - text_width {
            let matches = text.bytes().enumerate().all(|(offset, byte)| {
                buffer[(x + offset as u16, y)].symbol() == (byte as char).to_string()
            });
            if matches {
                return Some((x, y));
            }
        }
    }
    None
}

fn find_text_in_file_explorer(harness: &EditorTestHarness, text: &str) -> Option<(u16, u16)> {
    let area = harness.editor().shell_layout_for_tests()?.file_explorer?;
    find_ascii_text_in_rect(harness, text, area)
}

fn select_file_browser_row(harness: &mut EditorTestHarness, text: &str) {
    harness
        .wait_until(|h| {
            h.editor()
                .active_window()
                .file_browser_layout
                .as_ref()
                .and_then(|layout| find_ascii_text_in_rect(h, text, layout.list_area))
                .is_some()
        })
        .unwrap();
    let list = harness
        .editor()
        .active_window()
        .file_browser_layout
        .as_ref()
        .expect("file picker publishes its painted layout")
        .list_area;
    let (x, y) = find_ascii_text_in_rect(harness, text, list)
        .unwrap_or_else(|| panic!("file picker list should contain {text:?}"));
    harness.mouse_click(x, y).unwrap();
}

fn normalize_file_browser_review_path(harness: &mut EditorTestHarness) {
    harness
        .editor_mut()
        .active_window_mut()
        .file_open_state
        .as_mut()
        .expect("file picker state is active")
        .current_dir = Path::new("/workspace/fresh-canonical/src").to_path_buf();
}

fn find_text_in_workbench(harness: &EditorTestHarness, text: &str) -> Option<(u16, u16)> {
    let area = harness.editor().shell_layout_for_tests()?.workbench;
    find_ascii_text_in_rect(harness, text, area)
}

fn find_workbench_vertical_boundary(harness: &EditorTestHarness) -> (u16, u16) {
    let workbench = harness
        .editor()
        .shell_layout_for_tests()
        .expect("canonical frame must cache authoritative shell geometry")
        .workbench;
    let boundaries: Vec<_> = harness
        .editor()
        .get_separator_areas()
        .iter()
        .filter(|(_, direction, x, _, _)| {
            *direction == fresh::model::event::SplitDirection::Vertical
                && *x >= workbench.x
                && *x < workbench.right()
        })
        .collect();
    assert_eq!(
        boundaries.len(),
        1,
        "canonical side-by-side workbench must expose exactly one authoritative vertical separator beyond the sidebar; got {boundaries:?}\n{}",
        harness.screen_to_string()
    );
    let (_, _, x, y, length) = **boundaries.first().unwrap();
    let witness_y = y + length / 2;
    assert_eq!(
        harness.buffer()[(x, witness_y)].symbol(),
        "│",
        "cached hit-test geometry must identify the rendered workbench boundary"
    );
    (x, witness_y)
}

fn selected_explorer_row_style(harness: &EditorTestHarness, selected_row: &str) -> Style {
    let (x, y) = find_text_in_file_explorer(harness, selected_row).unwrap_or_else(|| {
        panic!(
            "expected selected explorer row {selected_row:?} within cached sidebar geometry\n{}",
            harness.screen_to_string()
        )
    });
    harness
        .get_cell_style(x, y)
        .expect("selected explorer row cell must have rendered style")
}

fn explorer_title_style(harness: &EditorTestHarness) -> Style {
    let (x, y) = find_text_in_file_explorer(harness, "Explore")
        .expect("canonical sidebar must render its title");
    harness
        .get_cell_style(x, y)
        .expect("explorer title cell must have rendered style")
}

fn canonical_terminal_marker_count(harness: &EditorTestHarness) -> usize {
    harness
        .screen_to_string()
        .matches(CANONICAL_DESKTOP_TERMINAL_READY)
        .count()
}

fn canonical_terminal_content_rect(harness: &EditorTestHarness) -> Rect {
    harness
        .editor()
        .get_split_areas()
        .iter()
        .find(|(_, buffer, _, _, _, _)| {
            harness
                .editor()
                .active_window()
                .get_terminal_id(*buffer)
                .is_some()
        })
        .map(|(_, _, content, _, _, _)| *content)
        .expect("canonical utility dock terminal has rendered content geometry")
}

fn canonical_utility_boundary(harness: &EditorTestHarness, terminal_content: Rect) -> Rect {
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("canonical shell layout");
    let workbench = shell.workbench;
    let chrome_height = shell.desktop_chrome_height;
    harness
        .editor()
        .get_separator_areas()
        .iter()
        .find(|(_, direction, x, y, length)| {
            *direction == fresh::model::event::SplitDirection::Horizontal
                && *x == workbench.x
                && *length == workbench.width
                && y.saturating_add(1 + chrome_height) == terminal_content.y
        })
        .map(|(_, _, x, y, length)| Rect::new(*x, *y, *length, 1))
        .expect("UtilityDock must share one workbench-width boundary")
}

fn assert_split_tab_targets_are_pairwise_disjoint(harness: &EditorTestHarness) -> usize {
    let intersects = |a: Rect, b: Rect| {
        a.width > 0
            && a.height > 0
            && b.width > 0
            && b.height > 0
            && a.x < b.right()
            && a.right() > b.x
            && a.y < b.bottom()
            && a.bottom() > b.y
    };
    let mut control_count = 0;
    for geometry in harness.editor().split_tab_geometry_for_tests() {
        let mut targets = geometry
            .tabs
            .iter()
            .enumerate()
            .flat_map(|(index, (tab, close))| {
                [
                    (format!("tab-{index}"), *tab),
                    (format!("tab-close-{index}"), *close),
                ]
            })
            .collect::<Vec<_>>();
        for (name, rect) in [
            ("overflow-left", geometry.left_scroll),
            ("overflow-right", geometry.right_scroll),
            ("new-tab", geometry.new_tab),
            ("new-terminal", geometry.new_terminal),
            ("collapse-panel", geometry.collapse_panel),
            ("maximize", geometry.maximize_split),
            ("split-close", geometry.close_split),
        ] {
            if let Some(rect) = rect {
                if matches!(name, "maximize" | "split-close") {
                    control_count += 1;
                }
                targets.push((name.to_string(), rect));
            }
        }
        for left in 0..targets.len() {
            for right in left + 1..targets.len() {
                assert!(
                    !intersects(targets[left].1, targets[right].1),
                    "tab target {} {:?} overlaps {} {:?}",
                    targets[left].0,
                    targets[left].1,
                    targets[right].0,
                    targets[right].1
                );
            }
        }
    }
    control_count
}

#[test]
fn canonical_desktop_fixture_realizes_the_representative_editor_scene() {
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.scene == DesktopProofScene::IntendedComposition)
        .unwrap();
    let harness = realize_canonical_desktop_scenario(&scenario);

    assert_eq!(harness.buffer().area.width, 120);
    assert_eq!(harness.buffer().area.height, 35);
    let screen = harness.screen_to_string();
    let shell = harness.editor().shell_layout_for_tests().unwrap();
    assert_eq!(shell.menu_bar, Some(Rect::new(1, 0, 118, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(1, 1, 24, 32)));
    assert_eq!(shell.workbench, Rect::new(25, 1, 94, 32));
    assert_eq!(shell.status_bar, Some(Rect::new(1, 34, 118, 1)));
    for document in ["README.md", "commands.rs", "workbench.rs"] {
        assert!(
            screen.contains(document),
            "canonical three-document scene must render {document}\n{screen}"
        );
    }
    let (dirty_tab_x, dirty_tab_y) =
        find_text_in_workbench(&harness, "commands.rs").expect("commands.rs tab in workbench");
    assert_eq!(
        harness.buffer()[(dirty_tab_x + "commands.rs".len() as u16, dirty_tab_y)].symbol(),
        "●",
        "the production-edited commands.rs tab must retain its own visible dirty marker in the workbench\n{screen}"
    );
    assert!(
        screen.contains('▸') && screen.contains('▾'),
        "canonical Explorer must show the matched caret pair\n{screen}"
    );
    assert!(
        !screen
            .lines()
            .any(|line| line.trim_start().starts_with('~')),
        "the default document surface must stay quiet below EOF\n{screen}"
    );
}

#[test]
fn canonical_desktop_fixture_realizes_palette_overlay_input() {
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.scene == DesktopProofScene::Modality)
        .unwrap();
    assert!(scenario.surfaces.palette_open);
    let harness = realize_canonical_desktop_scenario(&scenario);

    assert_eq!(harness.buffer().area.width, 120);
    assert_eq!(harness.buffer().area.height, 35);
    harness.assert_screen_contains("split");
    harness.assert_screen_contains("Split Vertical");
    harness.assert_screen_contains("workbench.rs");
    let palette = harness.editor().palette_view().unwrap();
    let outer = palette
        .outer_rect
        .expect("desktop palette has an outer rect");
    assert_eq!((outer.x, outer.y, outer.w, outer.h), (30, 9, 60, 16));
    let input = palette
        .input_rect
        .expect("desktop palette has an input row");
    assert_eq!((input.x, input.y, input.w, input.h), (31, 10, 58, 1));
    let list = palette.list_rect.expect("desktop palette has a list rect");
    assert!(list.x >= outer.x && list.y > input.y);
    assert!(list.x + list.w <= outer.x + outer.w);
    assert!(list.y + list.h <= outer.y + outer.h);
    assert_eq!(
        harness
            .editor()
            .shell_layout_for_tests()
            .unwrap()
            .status_bar,
        Some(Rect::new(1, 34, 118, 1)),
        "opening the palette must not move shell rows"
    );
}

#[test]
fn canonical_desktop_palette_border_click_is_modal_and_does_not_fall_through() {
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.scene == DesktopProofScene::Modality)
        .unwrap();
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let outer = harness.editor().palette_view().unwrap().outer_rect.unwrap();
    harness.mouse_click(outer.x, outer.y).unwrap();
    harness.assert_screen_contains("Command Palette");
    harness.assert_screen_contains("Split Vertical");
}

#[test]
fn canonical_desktop_fixture_realizes_constrained_pressure_inputs() {
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.scene == DesktopProofScene::ConstrainedDailyUse)
        .unwrap();
    assert!(scenario.surfaces.force_tab_overflow);
    let harness = realize_canonical_desktop_scenario(&scenario);

    assert_eq!(harness.buffer().area.width, 80);
    assert_eq!(harness.buffer().area.height, 24);
    let screen = harness.screen_to_string();
    let shell = harness.editor().shell_layout_for_tests().unwrap();
    assert_eq!(shell.file_explorer, Some(Rect::new(1, 1, 24, 21)));
    assert_eq!(shell.workbench, Rect::new(25, 1, 54, 21));
    assert_eq!(
        shell.desktop_chrome_height, 1,
        "Auto must choose the honest one-row grammar when three rows would violate the survival budget"
    );
    assert_eq!(shell.status_bar, Some(Rect::new(1, 23, 78, 1)));
    assert!(screen.contains("workbench.rs"));
    let status = harness.get_row_text(shell.status_bar.unwrap().y);
    assert!(
        status.contains("Local") && status.contains("Trusted"),
        "critical authority/trust segments must survive constrained status pressure: {status:?}"
    );
    assert!(
        !status.contains("Ctrl+P") && !status.contains(":"),
        "low-value palette/clock hints should be dropped before critical state: {status:?}"
    );
    assert!(
        screen.contains('‹'),
        "the deliberately long seven-document set must pressure the current tab strip enough to expose its overflow affordance\n{screen}"
    );
    assert_split_tab_targets_are_pairwise_disjoint(&harness);
    assert!(
        !screen.contains('▏') && !screen.contains('▕'),
        "compact tabs must not fake a framed joint with half-height side glyphs\n{screen}"
    );
}

#[test]
#[cfg_attr(windows, ignore)] // The deterministic /bin/cat fixture is Unix-only.
fn canonical_desktop_fixture_realizes_existing_utility_dock_terminal() {
    require_legacy_migration_terminal_support();
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| {
            scene.scene == DesktopProofScene::UtilityHierarchy
                && scene.focus_owner == DesktopFocusOwner::Panel
        })
        .unwrap();
    let harness = realize_canonical_desktop_scenario(&scenario);

    assert_eq!(harness.buffer().area.width, 120);
    assert_eq!(harness.buffer().area.height, 35);
    assert_eq!(
        harness
            .screen_to_string()
            .matches(CANONICAL_DESKTOP_TERMINAL_READY)
            .count(),
        2,
        "production OpenTerminalInDock must host the stable live PTY marker"
    );
    assert!(harness.screen_to_string().contains("workbench.rs"));
    let terminal_content = canonical_terminal_content_rect(&harness);
    assert_eq!(
        terminal_content.height, 7,
        "ten-row leaf includes the normal three-row tab band"
    );
    assert_eq!(terminal_content.bottom(), 33);
    assert!(
        assert_split_tab_targets_are_pairwise_disjoint(&harness) >= 2,
        "side-by-side utility scene must expose split controls"
    );
    find_workbench_vertical_boundary(&harness);
}

#[test]
#[cfg_attr(windows, ignore)] // The deterministic /bin/cat fixture is Unix-only.
fn light_desktop_split_control_rail_owns_its_complete_surface() {
    require_legacy_migration_terminal_support();
    let scenario = representative_light_desktop_scenarios()
        .into_iter()
        .find(|scene| {
            scene.scene == DesktopProofScene::UtilityHierarchy
                && scene.focus_owner == DesktopFocusOwner::Editor
        })
        .expect("representative light side-by-side scene");
    let harness = realize_canonical_desktop_scenario(&scenario);
    let expected_bg = harness.editor().theme().tab_separator_bg;
    let mut document_rails = 0;

    for geometry in harness.editor().split_tab_geometry_for_tests() {
        if geometry.presentation != fresh::view::ui::tabs::TabBarPresentation::Document {
            continue;
        }
        let (Some(maximize), Some(close)) = (geometry.maximize_split, geometry.close_split) else {
            continue;
        };
        document_rails += 1;
        let rail = Rect::new(geometry.bar.right(), geometry.bar.y, 5, geometry.bar.height);
        let label_y = if rail.height >= 3 {
            rail.bottom() - 2
        } else {
            rail.bottom() - 1
        };
        assert_eq!(maximize, Rect::new(rail.x + 1, label_y, 1, 1));
        assert_eq!(close, Rect::new(rail.x + 3, label_y, 1, 1));
        for y in rail.y..rail.bottom() {
            for x in rail.x..rail.right() {
                assert_eq!(
                    harness.get_cell_style(x, y).and_then(|style| style.bg),
                    Some(expected_bg),
                    "every reserved control-rail cell must own the light tab surface at ({x}, {y})"
                );
            }
        }
    }

    assert_eq!(
        document_rails, 2,
        "the side-by-side fixture must exercise both document control rails"
    );
    assert_split_tab_targets_are_pairwise_disjoint(&harness);
}

#[test]
#[cfg_attr(windows, ignore)] // The deterministic /bin/cat fixture is Unix-only.
fn canonical_desktop_panel_focus_uses_surface_depth_and_local_cursor() {
    require_legacy_migration_terminal_support();
    let scenarios = canonical_dark_desktop_scenarios();
    let editor_scenario = scenarios
        .iter()
        .find(|scene| {
            scene.scene == DesktopProofScene::UtilityHierarchy
                && scene.focus_owner == DesktopFocusOwner::Editor
        })
        .cloned()
        .unwrap();
    let panel_scenario = scenarios
        .into_iter()
        .find(|scene| {
            scene.scene == DesktopProofScene::UtilityHierarchy
                && scene.focus_owner == DesktopFocusOwner::Panel
        })
        .unwrap();

    let editor = realize_canonical_desktop_scenario(&editor_scenario);
    let mut panel = realize_canonical_desktop_scenario(&panel_scenario);
    let editor_terminal = canonical_terminal_content_rect(&editor);
    let panel_terminal = canonical_terminal_content_rect(&panel);
    assert_eq!(
        editor_terminal, panel_terminal,
        "focus must not move panel geometry"
    );
    let editor_boundary = canonical_utility_boundary(&editor, editor_terminal);
    let panel_boundary = canonical_utility_boundary(&panel, panel_terminal);
    assert_eq!(
        editor_boundary, panel_boundary,
        "focus must not move the shared boundary"
    );

    let assert_utility_boundary = |harness: &EditorTestHarness, boundary: Rect| {
        let terminating_verticals = harness
            .editor()
            .get_separator_areas()
            .iter()
            .filter(|(_, direction, _, y, length)| {
                *direction == SplitDirection::Vertical && y.saturating_add(*length) == boundary.y
            })
            .map(|(_, _, x, _, _)| *x)
            .collect::<Vec<_>>();
        assert!(!terminating_verticals.is_empty());
        for x in boundary.x..boundary.right() {
            let expected = if terminating_verticals.contains(&x) {
                "┴"
            } else {
                "─"
            };
            assert_eq!(
                harness.buffer()[(x, boundary.y)].symbol(),
                expected,
                "UtilityDock boundary glyph at ({x}, {}) must reflect its actual connected arms",
                boundary.y
            );
        }
    };
    assert_utility_boundary(&editor, editor_boundary);
    assert_utility_boundary(&panel, panel_boundary);
    assert!((editor_boundary.x..editor_boundary.right()).all(|x| {
        editor.buffer()[(x, editor_boundary.y)].fg == editor.editor().theme().split_separator_fg
    }));
    assert!((panel_boundary.x..panel_boundary.right()).all(|x| {
        panel.buffer()[(x, panel_boundary.y)].fg == panel.editor().theme().split_separator_fg
    }));

    let panel_header = panel
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .expect("focused panel publishes its document-style header");
    let active_tab = panel_header
        .utility_modes
        .iter()
        .find(|(mode, _)| *mode == fresh::view::ui::tabs::UtilityMode::Terminal)
        .map(|(_, rect)| *rect)
        .expect("panel has a Terminal mode");
    let editor_header = editor
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .expect("editor-focused scene retains the panel header");
    let inactive_tab = editor_header
        .utility_modes
        .iter()
        .find(|(mode, _)| *mode == fresh::view::ui::tabs::UtilityMode::Terminal)
        .map(|(_, rect)| *rect)
        .expect("panel has a Terminal mode");
    let active_label_x = active_tab.x;
    assert!(
        !panel.buffer()[(active_label_x, active_tab.y)]
            .modifier
            .contains(ratatui::style::Modifier::UNDERLINED),
        "the selected utility mode uses restrained text emphasis, not an underline\n{}",
        panel.screen_to_string()
    );
    assert!(
        panel.buffer()[(active_label_x, active_tab.y)]
            .modifier
            .contains(ratatui::style::Modifier::BOLD),
        "the selected utility mode must remain legible without a tab frame"
    );
    assert_eq!(
        panel.buffer()[(active_label_x, active_tab.y)].bg,
        panel.editor().theme().tab_separator_bg,
        "the selected utility mode remains plain text on the shared header surface"
    );
    assert_eq!(
        editor.buffer()[(inactive_tab.x, inactive_tab.y)].bg,
        editor.editor().theme().tab_separator_bg,
        "the inactive utility selector shares the quiet header surface"
    );

    let panel_cursor_cells = (panel_terminal.y..panel_terminal.bottom())
        .flat_map(|y| (panel_terminal.x..panel_terminal.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            panel.buffer()[(x, y)]
                .modifier
                .contains(ratatui::style::Modifier::REVERSED)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        panel_cursor_cells.len(),
        1,
        "the focused live terminal must expose one local software cursor: {panel_cursor_cells:?}"
    );
    assert_eq!(
        panel.render_observing_cursor().unwrap(),
        None,
        "a software terminal cursor must not be paired with a stale hardware cursor"
    );
}

#[test]
#[cfg_attr(windows, ignore)] // The deterministic /bin/cat fixture is Unix-only.
fn canonical_desktop_survival_stages_and_restores_live_desired_regions() {
    require_legacy_migration_terminal_support();
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.scene == DesktopProofScene::Survival)
        .unwrap();
    let survival = scenario
        .survival
        .expect("survival scene must carry its contract");
    assert!(scenario.surfaces.sidebar_desired_open);
    assert!(scenario.surfaces.panel_desired_open);
    assert!(!survival.sidebar_effectively_open);
    assert!(!survival.panel_effectively_open);
    assert!(survival.restore_desired_regions_when_space_returns);
    assert!(survival.restore_without_stealing_focus);

    let mut harness = realize_canonical_desktop_scenario(&scenario);
    assert_eq!(harness.buffer().area.width, 60);
    assert_eq!(harness.buffer().area.height, 16);
    let survival_shell = harness.editor().shell_layout_for_tests().unwrap();
    assert_eq!(survival_shell.menu_bar, Some(Rect::new(1, 0, 58, 1)));
    assert_eq!(survival_shell.workbench, Rect::new(1, 1, 58, 13));
    assert_eq!(survival_shell.status_bar, Some(Rect::new(1, 15, 58, 1)));
    let target_panel_markers = canonical_terminal_marker_count(&harness);
    let target_sidebar_visible =
        find_text_in_file_explorer(&harness, scenario.selected_explorer_row).is_some();
    assert_eq!(
        target_panel_markers,
        0,
        "60x16 must effectively collapse the desired-open panel before reducing editor content below eight rows\n{}",
        harness.screen_to_string()
    );
    assert!(
        !target_sidebar_visible,
        "60x16 must effectively collapse the desired-open sidebar before reducing the workbench below forty columns\n{}",
        harness.screen_to_string()
    );
    let regular_content = harness
        .editor()
        .get_split_areas()
        .iter()
        .filter(|(_, buffer, _, _, _, _)| {
            harness
                .editor()
                .active_window()
                .get_terminal_id(*buffer)
                .is_none()
        })
        .map(|(_, _, content, _, _, _)| *content)
        .collect::<Vec<_>>();
    assert!(
        regular_content
            .iter()
            .all(|content| content.width >= 40 && content.height >= 8),
        "surviving editor leaves must retain at least 40x8 actual content cells; got {regular_content:?}\n{}",
        harness.screen_to_string()
    );

    // Returning to a roomy grid must restore both desired regions and the
    // original PTY session rather than opening a replacement terminal.
    harness
        .resize(
            CANONICAL_DESKTOP_SURVIVAL_STAGING_WIDTH,
            CANONICAL_DESKTOP_SURVIVAL_STAGING_HEIGHT,
        )
        .unwrap();
    harness
        .wait_until(|h| canonical_terminal_marker_count(h) == 2)
        .unwrap();
    harness
        .wait_until(|h| find_text_in_file_explorer(h, scenario.selected_explorer_row).is_some())
        .unwrap();
    assert!(
        find_text_in_file_explorer(&harness, scenario.selected_explorer_row).is_some(),
        "the desired sidebar must return when the roomy grid is restored\n{}",
        harness.screen_to_string()
    );
    let active_buffer = harness.editor().active_buffer_id();
    assert!(
        harness
            .editor()
            .active_window()
            .get_terminal_id(active_buffer)
            .is_none(),
        "restoring desired regions must not steal focus from the editor"
    );
    assert!(
        !harness.editor().file_explorer_is_focused(),
        "restoring the sidebar must not transfer focus to it"
    );

    harness
        .resize(scenario.grid.width, scenario.grid.height)
        .unwrap();
    let final_panel_markers = canonical_terminal_marker_count(&harness);
    let final_sidebar_visible =
        find_text_in_file_explorer(&harness, scenario.selected_explorer_row).is_some();
    assert_eq!(
        final_panel_markers, target_panel_markers,
        "after roomy restoration, returning to 60x16 must reproduce the panel's independent effective state"
    );
    assert_eq!(
        final_sidebar_visible, target_sidebar_visible,
        "after roomy restoration, returning to 60x16 must reproduce the sidebar's independent effective state"
    );
}

#[test]
#[cfg_attr(windows, ignore)] // Light/dark panel scenes use deterministic /bin/cat.
fn canonical_desktop_focus_and_boundaries_are_palette_independent() {
    require_legacy_migration_terminal_support();
    let dark = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scene| {
            scene.scene == DesktopProofScene::FocusTransfer
                && scene.focus_owner == DesktopFocusOwner::Sidebar
        })
        .unwrap();
    let light = representative_light_desktop_scenarios()
        .into_iter()
        .find(|scene| scene.focus_owner == DesktopFocusOwner::Sidebar)
        .unwrap();
    let mut terminal = dark.clone();
    terminal.theme = DesktopReviewTheme::Terminal;
    terminal.id = "terminal-focus-transfer-80x24-sidebar".into();

    for scenario in [dark, light, terminal] {
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        let focused_style = selected_explorer_row_style(&harness, scenario.selected_explorer_row);
        let focused_title_style = explorer_title_style(&harness);
        let (selection_bg, current_line_bg, selection_modifier) = {
            let theme = harness.editor().theme();
            (
                theme.selection_bg,
                theme.current_line_bg,
                theme.selection_modifier,
            )
        };
        assert_eq!(
            focused_style.bg,
            Some(selection_bg),
            "focused selected explorer row must use the theme selection background under {}",
            scenario.theme.as_config_name()
        );
        assert!(
            focused_style.add_modifier.contains(selection_modifier),
            "focused Explorer selection must retain its semantic modifier under {}",
            scenario.theme.as_config_name()
        );

        let (boundary_x, boundary_y) = find_workbench_vertical_boundary(&harness);
        let boundary_style = harness.get_cell_style(boundary_x, boundary_y).unwrap();
        let (expected_boundary_fg, expected_boundary_bg) = {
            let theme = harness.editor().theme();
            (theme.split_separator_fg, theme.editor_bg)
        };
        assert_eq!(boundary_style.fg, Some(expected_boundary_fg));
        assert_eq!(boundary_style.bg, Some(expected_boundary_bg));

        harness
            .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
            .unwrap();
        let blurred_style = selected_explorer_row_style(&harness, scenario.selected_explorer_row);
        let blurred_title_style = explorer_title_style(&harness);
        assert_eq!(
            focused_title_style,
            blurred_title_style,
            "workspace-mode identity is stable typography; the selected tree row, not the header, carries focus under {}",
            scenario.theme.as_config_name()
        );
        assert_eq!(
            blurred_style.bg,
            Some(current_line_bg),
            "blurred selected row must retain the theme orientation cue under {}",
            scenario.theme.as_config_name()
        );
        assert!(
            blurred_style.add_modifier.contains(selection_modifier),
            "blurred Explorer selection must retain its semantic modifier under {}",
            scenario.theme.as_config_name()
        );
    }
}

fn rect_backgrounds(area: Rect, harness: &EditorTestHarness) -> Vec<Option<ratatui::style::Color>> {
    let buffer = harness.buffer();
    (area.y..area.bottom())
        .flat_map(|y| (area.x..area.right()).map(move |x| (x, y)))
        .map(|(x, y)| buffer[(x, y)].style().bg)
        .collect()
}

fn authoritative_content_backgrounds(
    harness: &EditorTestHarness,
) -> Vec<(String, Rect, Vec<Option<ratatui::style::Color>>)> {
    let mut planes = harness
        .editor()
        .get_split_areas()
        .iter()
        .map(|(leaf, buffer, content, _, _, _)| {
            (
                format!("split-{leaf:?}-buffer-{buffer:?}"),
                *content,
                rect_backgrounds(*content, harness),
            )
        })
        .collect::<Vec<_>>();
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rendered shell geometry");
    if let Some(outer) = shell.file_explorer {
        let layout = FileExplorerLayout::desktop(
            outer,
            harness.editor().active_window().file_explorer_side,
            shell.desktop_chrome_height,
        );
        planes.push((
            "explorer-content".into(),
            layout.content,
            rect_backgrounds(layout.content, harness),
        ));
    }
    planes
}

fn assert_authoritative_backgrounds_equal(
    expected: &[(String, Rect, Vec<Option<ratatui::style::Color>>)],
    harness: &EditorTestHarness,
    transition: &str,
) {
    let actual = authoritative_content_backgrounds(harness);
    assert_eq!(
        actual.len(),
        expected.len(),
        "{transition} changed the number of authoritative content planes"
    );
    for ((expected_name, expected_rect, expected_cells), (name, rect, cells)) in
        expected.iter().zip(&actual)
    {
        assert_eq!((name, rect), (expected_name, expected_rect), "{transition}");
        if let Some(index) = cells
            .iter()
            .zip(expected_cells)
            .position(|(actual, expected)| actual != expected)
        {
            let x = rect.x + index as u16 % rect.width;
            let y = rect.y + index as u16 / rect.width;
            panic!(
                "{transition} changed {name} background at ({x}, {y}) from {:?} to {:?}",
                expected_cells[index], cells[index]
            );
        }
    }
}

fn assert_content_bottom_perimeters_use(
    harness: &EditorTestHarness,
    expected: ratatui::style::Color,
    label: &str,
) {
    for (name, rect, _) in authoritative_content_backgrounds(harness) {
        if rect.width == 0 || rect.height == 0 {
            continue;
        }
        let y = rect.bottom() - 1;
        for x in rect.x..rect.right() {
            assert_eq!(
                harness.buffer()[(x, y)].style().bg,
                Some(expected),
                "{label} content perimeter mismatch in {name} at ({x}, {y})"
            );
        }
    }
}

fn prepare_background_oracle_state(harness: &mut EditorTestHarness) {
    // Cursor/focus styling is itself semantic background content. Put both the
    // independent oracle and transitioned subject in the same stable editor-
    // focused state instead of treating any cursor/highlight color as globally
    // interchangeable. Occurrence discovery is asynchronous and current-line
    // paint depends on the exact cursor leaf; both have dedicated witnesses.
    // Disable them through production actions so this raw-cell oracle isolates
    // the background resolver rather than racing unrelated semantic overlays.
    // Split-area traversal is a rendering detail, so choose the lowest stable
    // leaf id rather than whichever regular leaf appears first in that
    // traversal.
    let editor_leaf = harness
        .editor()
        .get_split_areas()
        .iter()
        .filter(|(_, buffer, _, _, _, _)| {
            harness
                .editor()
                .active_window()
                .get_terminal_id(*buffer)
                .is_none()
        })
        .min_by_key(|(leaf, _, _, _, _, _)| leaf.0 .0)
        .map(|(leaf, _, _, _, _, _)| leaf.0)
        .expect("background oracle requires a regular editor leaf");
    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::FocusSplit {
            split_id: editor_leaf,
        })
        .unwrap();
    harness.api_mut().dispatch(Action::FocusEditor);

    if harness.editor().config().editor.highlight_occurrences {
        harness
            .api_mut()
            .dispatch(Action::ToggleOccurrenceHighlight);
    }
    harness.wait_for_async_quiescence(2).unwrap();
    // An occurrence response already in flight when the first toggle cleared
    // overlays may land during the quiescence wait. Cycle the production
    // switch once more to clear that late result while preserving disabled
    // final state.
    harness
        .api_mut()
        .dispatch(Action::ToggleOccurrenceHighlight);
    harness
        .api_mut()
        .dispatch(Action::ToggleOccurrenceHighlight);
    if harness.editor().config().editor.highlight_current_line {
        harness
            .api_mut()
            .dispatch(Action::ToggleCurrentLineHighlight);
    }
    harness.render().unwrap();
}

#[test]
#[cfg_attr(windows, ignore)]
fn desktop_content_backgrounds_follow_one_resolved_policy() {
    require_legacy_migration_terminal_support();
    for scenario in terminal_background_review_scenarios() {
        // The oracle is independently constructed at the final geometry and
        // semantic focus state. Transition output is compared against its raw
        // cell backgrounds; no color value is globally normalized or exempted.
        let mut expected_harness = realize_canonical_desktop_scenario(&scenario);
        prepare_background_oracle_state(&mut expected_harness);
        let expected_backgrounds = authoritative_content_backgrounds(&expected_harness);
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        prepare_background_oracle_state(&mut harness);
        let theme = harness.editor().theme().clone();
        let expected = theme.editor_bg;
        assert_authoritative_backgrounds_equal(
            &expected_backgrounds,
            &harness,
            &format!("{} independent initial oracle", scenario.id),
        );

        if scenario.theme == DesktopReviewTheme::Terminal {
            assert_eq!(expected, ratatui::style::Color::Reset);
            assert_content_bottom_perimeters_use(&harness, expected, &scenario.id);
        } else {
            assert_ne!(expected, ratatui::style::Color::Reset);
        }

        harness
            .editor_mut()
            .handle_plugin_command(PluginCommand::ReloadThemes {
                apply_theme: Some(scenario.theme.as_config_name().into()),
            })
            .unwrap();
        harness.render().unwrap();
        prepare_background_oracle_state(&mut harness);
        assert_authoritative_backgrounds_equal(
            &expected_backgrounds,
            &harness,
            &format!("{} theme reload", scenario.id),
        );
        if scenario.theme == DesktopReviewTheme::Terminal {
            assert_content_bottom_perimeters_use(
                &harness,
                expected,
                &format!("{} theme reload", scenario.id),
            );
        }

        if scenario.theme == DesktopReviewTheme::Terminal
            && scenario.scene == DesktopProofScene::IntendedComposition
        {
            harness
                .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
                .unwrap();
            harness.render().unwrap();
            harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
            harness.render().unwrap();
            assert_authoritative_backgrounds_equal(
                &expected_backgrounds,
                &harness,
                "overlay dismissal",
            );
            assert_content_bottom_perimeters_use(&harness, expected, "overlay dismissal");
        }

        // Repaint from a different geometry and back, then compare every cell
        // in every authoritative content rectangle. This catches even a
        // one-cell seam or stale slab instead of relying on a dominant-color
        // threshold.
        let original = (scenario.grid.width, scenario.grid.height);
        let intermediate = if original == (60, 16) {
            (120, 35)
        } else {
            (60, 16)
        };
        harness.resize(intermediate.0, intermediate.1).unwrap();
        harness.resize(original.0, original.1).unwrap();
        prepare_background_oracle_state(&mut harness);
        assert_authoritative_backgrounds_equal(
            &expected_backgrounds,
            &harness,
            &format!("{} collapse/resize restoration", scenario.id),
        );
        if scenario.theme == DesktopReviewTheme::Terminal {
            assert_content_bottom_perimeters_use(
                &harness,
                expected,
                &format!("{} collapse/resize restoration", scenario.id),
            );
        }
    }

    // The opt-in switch overrides an opaque theme without mutating its chrome.
    let scenario = terminal_background_review_scenarios()
        .into_iter()
        .find(|scene| scene.theme == DesktopReviewTheme::Dark)
        .unwrap();
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let tab_bg = harness.editor().theme().tab_separator_bg;
    harness.editor_mut().config_mut().editor.use_terminal_bg = true;
    harness.render().unwrap();
    let mut expected_override = realize_canonical_desktop_scenario(&scenario);
    expected_override
        .editor_mut()
        .config_mut()
        .editor
        .use_terminal_bg = true;
    expected_override.render().unwrap();
    let expected_override_backgrounds = authoritative_content_backgrounds(&expected_override);
    assert_authoritative_backgrounds_equal(
        &expected_override_backgrounds,
        &harness,
        "explicit terminal-background override independent oracle",
    );
    assert_content_bottom_perimeters_use(
        &harness,
        ratatui::style::Color::Reset,
        "explicit terminal-background override",
    );
    assert_eq!(harness.editor().theme().tab_separator_bg, tab_bg);

    let opaque_rgb = ratatui::style::Color::Rgb(7, 17, 27);
    let opaque = realize_custom_background_scenario(false);
    let expected_opaque = realize_custom_background_scenario(false);
    assert_eq!(opaque.editor().theme().editor_bg, opaque_rgb);
    assert_eq!(opaque.editor().theme().terminal_bg, opaque_rgb);
    assert_content_bottom_perimeters_use(&opaque, opaque_rgb, "custom opaque theme");
    assert_authoritative_backgrounds_equal(
        &authoritative_content_backgrounds(&expected_opaque),
        &opaque,
        "custom opaque independent oracle",
    );

    let inherited = realize_custom_background_scenario(true);
    let expected_inherited = realize_custom_background_scenario(true);
    assert_eq!(inherited.editor().theme().editor_bg, opaque_rgb);
    assert_content_bottom_perimeters_use(
        &inherited,
        ratatui::style::Color::Reset,
        "custom explicit terminal-background override",
    );
    assert_authoritative_backgrounds_equal(
        &authoritative_content_backgrounds(&expected_inherited),
        &inherited,
        "custom override independent oracle",
    );
}

#[test]
#[cfg_attr(windows, ignore)]
fn terminal_mosh_composition_owns_header_and_opens_active_tabs() {
    require_legacy_migration_terminal_support();
    let scenario = terminal_background_review_scenarios()
        .into_iter()
        .find(|scenario| scenario.id == "terminal-host-blue-mosh-composition-92x40")
        .expect("fixed Mosh-like terminal composition");
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let editor_fg = harness.editor().theme().editor_fg;
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rendered shell geometry");
    let left_explorer = shell.file_explorer.expect("Explorer remains visible");
    assert!(
        left_explorer.right() <= shell.workbench.x,
        "canonical Mosh witness starts with a left Explorer"
    );

    let (title_x, title_y) = harness
        .find_text_on_screen("Explor")
        .expect("owned Explorer header title");
    let title_style = harness
        .get_cell_style(title_x, title_y)
        .expect("Explorer title style");
    assert_eq!(title_style.fg, Some(editor_fg));
    assert_eq!(title_style.bg, Some(ratatui::style::Color::Reset));

    let geometries = harness.editor().split_tab_geometry_for_tests();
    assert_eq!(
        geometries
            .iter()
            .filter(|geometry| geometry.presentation
                == fresh::view::ui::tabs::TabBarPresentation::Document)
            .count(),
        1,
        "Mosh witness deliberately has one document region"
    );
    assert_eq!(
        geometries
            .iter()
            .filter(|geometry| geometry.presentation
                == fresh::view::ui::tabs::TabBarPresentation::BottomPanel)
            .count(),
        1,
        "Mosh witness includes the UtilityDock"
    );

    for geometry in &geometries {
        if geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel {
            let rect = geometry
                .utility_modes
                .iter()
                .find(|(mode, _)| *mode == fresh::view::ui::tabs::UtilityMode::Terminal)
                .map(|(_, rect)| *rect)
                .expect("utility header has Terminal mode");
            let painted = harness
                .get_screen_row(rect.y as usize)
                .chars()
                .skip(rect.x as usize)
                .take(rect.width as usize)
                .collect::<String>();
            assert!(painted.contains("Terminal"));
            assert!(painted.chars().all(|ch| !"┌┐└┘│".contains(ch)));
            for x in rect.x..rect.right() {
                assert_eq!(
                    harness.get_cell(x, rect.y + 1).as_deref(),
                    Some("─"),
                    "utility selectors must not open or reshape the shared baseline"
                );
            }
            continue;
        }

        let (tab, close) = geometry
            .tabs
            .iter()
            .find(|(tab, close)| {
                harness.get_cell(tab.x, tab.y).as_deref() == Some("│")
                    && harness
                        .get_cell(close.right().saturating_sub(1), close.y)
                        .as_deref()
                        == Some("│")
            })
            .expect("document active label row has both side walls");
        let tab = *tab;
        let right_joint = close.right().saturating_sub(1);
        let baseline_y = tab.y + 1;
        assert_eq!(harness.get_cell(tab.x, baseline_y).as_deref(), Some("┘"));
        assert_eq!(
            harness.get_cell(right_joint, baseline_y).as_deref(),
            Some("└")
        );
        for x in tab.x + 1..right_joint {
            assert_eq!(
                harness.get_cell(x, baseline_y).as_deref(),
                Some(" "),
                "active tab baseline must open into content"
            );
            let style = harness
                .get_cell_style(x, baseline_y)
                .expect("active tab opening style");
            assert!(
                !style.add_modifier.contains(Modifier::UNDERLINED),
                "active tab must open cleanly into content at ({x},{})",
                baseline_y
            );
        }
        if right_joint + 1 < geometry.bar.right() {
            assert_eq!(
                harness.get_cell(right_joint + 1, baseline_y).as_deref(),
                Some("─"),
                "true shared baseline must resume immediately outside the active tab"
            );
        }
    }

    let document_tab = geometries
        .iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::Document
        })
        .and_then(|geometry| geometry.tabs.first())
        .map(|(tab, _)| *tab)
        .expect("document tab pointer target");
    harness
        .mouse_click(document_tab.x + 1, document_tab.y)
        .unwrap();
    assert!(
        harness
            .editor()
            .active_window()
            .get_terminal_id(harness.editor().active_buffer_id())
            .is_none(),
        "published document-tab geometry must focus the document leaf"
    );

    let panel_tab = geometries
        .iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .and_then(|geometry| {
            geometry
                .utility_modes
                .iter()
                .find(|(mode, _)| *mode == fresh::view::ui::tabs::UtilityMode::Terminal)
        })
        .map(|(_, rect)| *rect)
        .expect("UtilityDock Terminal-mode pointer target");
    harness.mouse_click(panel_tab.x + 1, panel_tab.y).unwrap();
    assert!(
        harness
            .editor()
            .active_window()
            .get_terminal_id(harness.editor().active_buffer_id())
            .is_some(),
        "published UtilityDock-tab geometry must focus its live terminal"
    );

    harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
    harness.render().unwrap();
    let right_shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("right-side shell geometry");
    let right_explorer = right_shell
        .file_explorer
        .expect("right-side Explorer remains visible");
    assert!(
        right_explorer.x >= right_shell.workbench.right(),
        "production side toggle moves Explorer to the right of the workbench"
    );
    let (_, right_title_y) = harness
        .find_text_on_screen("Explore")
        .expect("right-side Explorer title remains owned by its header");
    assert_eq!(
        right_title_y,
        right_explorer.y + 1,
        "normal-height right Explorer retains the three-row title grammar"
    );
}

#[test]
fn document_frame_starts_at_its_real_tab_baseline_without_empty_top_outline() {
    let scenario = application_frame_review_scenarios()
        .into_iter()
        .find(|scenario| scenario.id == "opaque-dark-intended-composition-120x35")
        .expect("fixed opaque-dark application-frame witness");
    let harness = realize_canonical_desktop_scenario(&scenario);
    let shell = harness
        .editor()
        .shell_layout_for_tests()
        .expect("rendered shell geometry");
    let document = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::Document
        })
        .expect("document header geometry");
    let baseline_y = document.bar.bottom().saturating_sub(1);
    let right = shell.main.right().saturating_sub(1);
    let sidebar_axis = shell
        .file_explorer
        .expect("left sidebar in canonical witness")
        .right()
        .saturating_sub(1);

    assert_eq!(
        harness.get_cell(sidebar_axis, shell.main.y).as_deref(),
        Some("┐"),
        "the sidebar top must turn cleanly into its shared vertical axis"
    );

    for y in shell.main.y..baseline_y {
        assert_eq!(
            harness.get_cell(right, y).as_deref(),
            Some(" "),
            "the editor right perimeter must not outline empty chrome above its real baseline at ({right},{y})"
        );
    }
    assert_eq!(
        harness.get_cell(right, baseline_y).as_deref(),
        Some("┐"),
        "the editor right edge must begin at the document baseline relationship\n{}",
        harness.screen_to_string()
    );

    let (_, close) = document.tabs.first().expect("real document tab");
    let empty_top_x = close.right().saturating_add(1).min(right.saturating_sub(1));
    assert_eq!(
        harness.get_cell(empty_top_x, document.bar.y).as_deref(),
        Some(" "),
        "empty chrome after the real document tab must not acquire a horizontal rule"
    );
}

#[test]
#[ignore = "writes the #5JKR terminal-background review pack"]
#[cfg_attr(windows, ignore)]
fn terminal_background_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_5JKR_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_5JKR_REVIEW_AFTER_COMMIT to the source commit");
    let host_background = ratatui::style::Color::Rgb(24, 42, 61);

    for scenario in terminal_background_review_scenarios() {
        let mut context = scenario.review_context(
            PERSISTENT_WORKBENCH_REVIEW_BEFORE_COMMIT,
            after_commit.as_str(),
        );
        context.scene = format!("#5JKR {}", scenario.id);
        context.references.extend([
            ReviewReference::identifier(
                "ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e",
            ),
            ReviewReference::identifier(
                "docs/desktop-shell/visual-language.md#background-composition",
            ),
            ReviewReference::identifier("simulated-host-background:#182a3d"),
        ]);
        context.constitution_clauses = vec![
            "Background composition".into(),
            "Hierarchy before decoration".into(),
            "Canonical proof scenes".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Terminal Background #5JKR {}", scenario.id),
            "Terminal-aware desktop background review",
            "Color::Reset is projected onto a non-black #182a3d host background; Ratatui cell styles remain authoritative.",
        )
        .with_host_background(host_background)
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        harness
            .capture_visual_step(
                &mut flow,
                "resolved_background",
                "Resolved content plane with theme-owned chrome, focus, selection, status, and overlay contrast preserved.",
            )
            .unwrap();
        if scenario.theme == DesktopReviewTheme::Terminal
            && scenario.scene == DesktopProofScene::IntendedComposition
        {
            harness.api_mut().dispatch(Action::FocusFileExplorer);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explorer_focused",
                    "Terminal-native Explorer selection remains visible through the theme's semantic reversed modifier while the sidebar owns focus.",
                )
                .unwrap();
            harness.api_mut().dispatch(Action::FocusEditor);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explorer_blurred",
                    "The selected Explorer row retains its non-color orientation cue after focus returns to the editor.",
                )
                .unwrap();
            harness
                .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
                .unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "overlay_open",
                    "Bounded Quick Open remains legible above the simulated non-black host background.",
                )
                .unwrap();
            harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "overlay_dismissed",
                    "Dismissal repaints the inherited content plane without a stale opaque rectangle.",
                )
                .unwrap();
            harness
                .editor_mut()
                .handle_plugin_command(PluginCommand::ReloadThemes {
                    apply_theme: Some("terminal".into()),
                })
                .unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "theme_reloaded",
                    "Theme-registry reload preserves the same resolved host-background composition.",
                )
                .unwrap();
        }
        if scenario.id == "terminal-host-blue-mosh-composition-92x40" {
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explorer_right",
                    "The production side toggle preserves the normal-height Explorer and open-tab grammar on the right edge.",
                )
                .unwrap();
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
        }
        if scenario.theme == DesktopReviewTheme::Terminal {
            let original = (scenario.grid.width, scenario.grid.height);
            let intermediate = if original == (60, 16) {
                (120, 35)
            } else {
                (60, 16)
            };
            harness.resize(intermediate.0, intermediate.1).unwrap();
            harness.resize(original.0, original.1).unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "resize_restored",
                    "Exact geometry restoration repaints every authoritative content perimeter without a seam or stale slab.",
                )
                .unwrap();
        }
        flow.try_finalize().unwrap();
    }

    let scenario = terminal_background_review_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.theme == DesktopReviewTheme::Dark
                && scenario.scene == DesktopProofScene::IntendedComposition
        })
        .unwrap();
    let mut context = scenario.review_context(
        PERSISTENT_WORKBENCH_REVIEW_BEFORE_COMMIT,
        after_commit.as_str(),
    );
    context.scene = "#5JKR custom-opaque-rgb-120x35".into();
    context.references.extend([
        ReviewReference::identifier("docs/desktop-shell/visual-language.md#background-composition"),
        ReviewReference::identifier("custom-rgb-content-background:#07111b"),
        ReviewReference::identifier("simulated-host-background:#182a3d"),
    ]);
    context.constitution_clauses = vec![
        "Background composition".into(),
        "Hierarchy before decoration".into(),
        "Canonical proof scenes".into(),
    ];
    let mut flow = VisualFlow::new(
        "Terminal Background #5JKR custom-opaque-rgb-120x35",
        "Terminal-aware desktop background review",
        "A fixed custom RGB theme remains opaque by default and inherits the simulated host only under the explicit content override.",
    )
    .with_host_background(host_background)
    .with_review_context(context)
    .unwrap();
    let mut harness = realize_custom_background_scenario(false);
    harness
        .capture_visual_step(
            &mut flow,
            "opaque_custom",
            "Explicit custom #07111b content backgrounds remain authoritative by default.",
        )
        .unwrap();
    harness.editor_mut().config_mut().editor.use_terminal_bg = true;
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "terminal_override",
            "The explicit use_terminal_bg override replaces only custom content backgrounds with the simulated host plane.",
        )
        .unwrap();
    flow.try_finalize().unwrap();
}

#[test]
#[ignore = "writes the #7KVH continuous-application-frame review pack"]
#[cfg_attr(windows, ignore)]
fn application_frame_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_7KVH_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_7KVH_REVIEW_AFTER_COMMIT to the source commit");
    let host_background = ratatui::style::Color::Rgb(24, 42, 61);

    for scenario in application_frame_review_scenarios() {
        let mut context = scenario.review_context(
            APPLICATION_FRAME_REVIEW_BEFORE_COMMIT,
            after_commit.as_str(),
        );
        context.scene = format!("#7KVH {}", scenario.id);
        context.references.extend([
            ReviewReference::identifier("ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e"),
            ReviewReference::identifier("ttt.mp4 sha256:fe09fd0f2315bad5e16cb79034647b2e11337a984b911a9b0d8ef383f1b4ec72 timestamps:02.000,06.000,10.000,14.000,18.000,22.000"),
            ReviewReference::identifier("docs/desktop-shell/visual-language.md#the-product-silhouette"),
            ReviewReference::identifier("#7KVH:fixed-cell-target-checkpoint"),
        ]);
        context.constitution_clauses = vec![
            "Product silhouette".into(),
            "Border budget".into(),
            "Spacing and alignment".into(),
            "Document tabs and splits".into(),
            "Bottom panel".into(),
            "Status and command surfaces".into(),
            "Overlays".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Application Frame #7KVH {}", scenario.id),
            "Continuous desktop application frame review",
            "One quiet square workspace-body perimeter shares the adaptive-chrome top axis, with open aligned global menu/status surfaces.",
        )
        .with_host_background(host_background)
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        harness
            .capture_visual_step(
                &mut flow,
                "framed_body",
                "Menu above, one joined sidebar/editor/UtilityDock body, and open status footer below.",
            )
            .unwrap();

        if scenario.theme == DesktopReviewTheme::Terminal
            && scenario.scene == DesktopProofScene::IntendedComposition
        {
            harness.api_mut().dispatch(Action::FocusFileExplorer);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "sidebar_focus",
                    "Explorer focus remains restrained inside the shared perimeter.",
                )
                .unwrap();
            harness.api_mut().dispatch(Action::FocusEditor);
            harness.api_mut().dispatch(Action::Search);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "inline_prompt",
                    "The transient command row sits between the body and open status footer without breaking the silhouette.",
                )
                .unwrap();
            harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
            harness.api_mut().dispatch(Action::CommandPalette);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "modal_overlay",
                    "The centered modal clamps inside the framed body and preserves the surrounding axes.",
                )
                .unwrap();
        }

        if scenario.id == "terminal-host-blue-mosh-composition-92x40" {
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "sidebar_right",
                    "Right-side Explorer mirrors the same joined perimeter and workbench-owned UtilityDock.",
                )
                .unwrap();
        }

        flow.try_finalize().unwrap();
    }
}

#[test]
#[ignore = "writes the #S01H workspace-sidebar local-mode review pack"]
#[cfg_attr(windows, ignore)]
fn sidebar_header_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_S01H_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_S01H_REVIEW_AFTER_COMMIT to the source commit");
    let host_background = ratatui::style::Color::Rgb(24, 42, 61);

    for scenario in application_frame_review_scenarios() {
        let mut context =
            scenario.review_context(SIDEBAR_HEADER_REVIEW_BEFORE_COMMIT, after_commit.as_str());
        context.scene = format!("#S01H {}", scenario.id);
        context.references.extend([
            ReviewReference::identifier(
                "ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e",
            ),
            ReviewReference::identifier("docs/desktop-shell/visual-language.md#sidebar"),
            ReviewReference::identifier("#7KVH:accepted-continuous-application-frame"),
            ReviewReference::identifier("#S01H:explore-only-local-mode-header"),
        ]);
        context.constitution_clauses = vec![
            "Product silhouette".into(),
            "Hierarchy before decoration".into(),
            "Spacing and alignment".into(),
            "Focus grammar".into(),
            "Sidebar".into(),
            "Document tabs and splits".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Sidebar Header #S01H {}", scenario.id),
            "Workspace sidebar local-mode header review",
            "Explore is the only real sidebar mode and shares the accepted adaptive document-tab band, stable trailing action rail, and continuous application frame.",
        )
        .with_host_background(host_background)
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        harness
            .capture_visual_step(
                &mut flow,
                "explore_mode",
                "The real Explore mode is composed as a selected local peer; no inert Find or Changes cells are reserved.",
            )
            .unwrap();

        if scenario.theme == DesktopReviewTheme::Terminal
            && scenario.scene == DesktopProofScene::IntendedComposition
        {
            harness.api_mut().dispatch(Action::FocusFileExplorer);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explore_focused",
                    "Focused Explore gains restrained semantic emphasis while the tree cursor remains the immediate local target.",
                )
                .unwrap();
            harness.api_mut().dispatch(Action::ToggleCompactChrome);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explore_compact",
                    "Forced compact chrome keeps one flat padded Explore peer and the stable close action without consuming another row.",
                )
                .unwrap();
        }

        if scenario.id == "terminal-host-blue-mosh-composition-92x40" {
            harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "explore_right",
                    "Right placement mirrors the same local-mode relationships and leaves the panel workbench-owned.",
                )
                .unwrap();
        }

        flow.try_finalize().unwrap();
    }
}

fn git_for_visual_review(project: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(project)
        .output()
        .expect("git must be available for Changes visual review");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn seed_changes_visual_review(harness: &mut EditorTestHarness) {
    let project = harness.project_dir().unwrap().to_path_buf();
    git_for_visual_review(&project, &["init", "-q"]);
    git_for_visual_review(&project, &["config", "user.email", "fresh@example.test"]);
    git_for_visual_review(&project, &["config", "user.name", "Fresh Review"]);
    fs::write(project.join("src/changed.rs"), "// tracked baseline\n").unwrap();
    fs::write(
        project.join("src/deleted.rs"),
        "pub fn deleted_truth() {}\n",
    )
    .unwrap();
    git_for_visual_review(&project, &["add", "--", "."]);
    git_for_visual_review(&project, &["commit", "-qm", "canonical baseline"]);

    fs::write(
        project.join("README.md"),
        "# Fresh desktop shell\n\nA staged visual-review change.\n",
    )
    .unwrap();
    git_for_visual_review(&project, &["add", "--", "README.md"]);
    fs::write(
        project.join("src/changed.rs"),
        "pub fn changed() {\n    // unstaged visual-review change\n}\n",
    )
    .unwrap();
    fs::write(
        project.join("新規-theme.rs"),
        "// Unicode untracked visual-review change\n",
    )
    .unwrap();
    fs::remove_file(project.join("src/deleted.rs")).unwrap();
}

#[test]
#[ignore = "writes the #K16H Changes workspace-sidebar review pack"]
#[cfg_attr(windows, ignore)]
fn changes_sidebar_publish_review_pack() {
    let after_commit = std::env::var("FRESH_K16H_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_K16H_REVIEW_AFTER_COMMIT to the source commit");
    let wanted = [
        "terminal-host-blue-intended-composition-120x35",
        "terminal-host-blue-mosh-composition-92x40",
        "terminal-host-blue-utility-80x24",
        "terminal-host-blue-survival-60x16",
        "opaque-dark-intended-composition-120x35",
        "opaque-light-focus-80x24",
        "opaque-high-contrast-survival-60x16",
    ];
    let scenarios = application_frame_review_scenarios()
        .into_iter()
        .filter(|scenario| wanted.contains(&scenario.id.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(scenarios.len(), wanted.len());

    for scenario in scenarios {
        let mut context =
            scenario.review_context(CHANGES_SIDEBAR_REVIEW_BEFORE_COMMIT, after_commit.as_str());
        context.scene = format!("#K16H {}", scenario.id);
        context.focus_owner = "Changes workspace sidebar".into();
        context.references.extend([
            ReviewReference::identifier("#K16H:persistent-changes-sidebar"),
            ReviewReference::identifier("#S01H:workspace-sidebar-local-mode-header"),
            ReviewReference::identifier("#7KVH:continuous-application-frame"),
        ]);
        context.constitution_clauses = vec![
            "Product silhouette".into(),
            "Hierarchy before decoration".into(),
            "Spacing and alignment".into(),
            "Focus grammar".into(),
            "Sidebar".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Changes Sidebar #K16H {}", scenario.id),
            "Changes Sidebar #K16H Review",
            "Real repository state projected through the persistent workspace sidebar with file-scoped safe index actions.",
        )
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        seed_changes_visual_review(&mut harness);
        harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
        if scenario.survival.is_none() {
            harness.wait_for_screen_contains("Staged (1)").unwrap();
        } else {
            harness.render().unwrap();
        }
        harness
            .capture_visual_step(
                &mut flow,
                "repository_groups",
                if scenario.survival.is_some() {
                    "The editor-first survival policy hides the sidebar projection without losing its persisted Changes mode."
                } else {
                    "Staged, unstaged, and Unicode untracked paths are grouped inside the shared sidebar frame with Changes owning the header baseline."
                },
            )
            .unwrap();

        if scenario.id == "terminal-host-blue-intended-composition-120x35" {
            harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
            harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
            harness
                .send_key(KeyCode::Enter, KeyModifiers::NONE)
                .unwrap();
            harness.wait_for_screen_contains("Review Diff").unwrap();
            harness.wait_for_screen_contains("deleted_truth").unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "review_diff_activation",
                    "Keyboard activation enters Fresh's existing Review Diff composite on the selected deleted file; the old-side content remains truthful and the ordinary editor leaf is preserved behind the review tab.",
                )
                .unwrap();
        }
        flow.try_finalize().unwrap();
    }
}

#[test]
#[ignore = "writes the #QYFD Find workspace-sidebar review pack"]
#[cfg_attr(windows, ignore)]
fn find_sidebar_publish_review_pack() {
    let after_commit = std::env::var("FRESH_QYFD_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_QYFD_REVIEW_AFTER_COMMIT to the source commit");
    let wanted = [
        "terminal-host-blue-intended-composition-120x35",
        "terminal-host-blue-mosh-composition-92x40",
        "terminal-host-blue-utility-80x24",
        "terminal-host-blue-survival-60x16",
        "opaque-light-focus-80x24",
    ];
    let scenarios = application_frame_review_scenarios()
        .into_iter()
        .filter(|scenario| wanted.contains(&scenario.id.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(scenarios.len(), wanted.len());

    for scenario in scenarios {
        let mut context =
            scenario.review_context(FIND_SIDEBAR_REVIEW_BEFORE_COMMIT, after_commit.as_str());
        context.scene = format!("#QYFD {}", scenario.id);
        context.focus_owner = "Find workspace sidebar".into();
        context.references.extend([
            ReviewReference::identifier("#QYFD:persistent-find-sidebar"),
            ReviewReference::identifier("#S01H:workspace-sidebar-local-mode-header"),
            ReviewReference::identifier("#7KVH:continuous-application-frame"),
        ]);
        context.constitution_clauses = vec![
            "Product silhouette".into(),
            "Hierarchy before decoration".into(),
            "Spacing and alignment".into(),
            "Focus grammar".into(),
            "Sidebar".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Find Sidebar #QYFD {}", scenario.id),
            "Find Sidebar #QYFD Review",
            "Persistent workspace search projected through the shared sidebar frame and Fresh's existing Live Grep providers.",
        )
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        harness.api_mut().dispatch(Action::ShowWorkspaceFind);
        harness.render().unwrap();

        if scenario.survival.is_none() {
            harness
                .find_text_on_screen("Find")
                .expect("active Find tab must retain its complete label and joint");
        }

        if scenario.survival.is_none() {
            let content = harness.workspace_sidebar_geometry().unwrap()[2];
            harness.mouse_click(content.x + 1, content.y).unwrap();
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "empty_query",
                    "Find owns the shared local-mode baseline and presents an explicit, padded empty-query state.",
                )
                .unwrap();
            if scenario.surfaces.panel_desired_open {
                if scenario.id == "terminal-host-blue-mosh-composition-92x40" {
                    harness.api_mut().dispatch(Action::ToggleFileExplorerSide);
                    harness.render().unwrap();
                    harness
                        .capture_visual_step(
                            &mut flow,
                            "find_right_with_utility",
                            "Right placement mirrors the three-peer Find header while the persistent utility panel remains on the workbench axis.",
                        )
                        .unwrap();
                }
                flow.try_finalize().unwrap();
                continue;
            }
            harness.type_text("desktop review").unwrap();
            harness.wait_for_screen_contains("┬ README.md").unwrap();

            harness
                .capture_visual_step(
                    &mut flow,
                    "persistent_results",
                    "Live Grep results remain visible beside the editor with the query, selected row, exact location, and provider state composed as one durable mode.",
                )
                .unwrap();
            if scenario.id == "terminal-host-blue-intended-composition-120x35" {
                harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();
                harness.type_text("definitely-no-qyfd-match").unwrap();
                harness.wait_for_screen_contains("No results").unwrap();
                harness
                    .capture_visual_step(
                        &mut flow,
                        "no_results",
                        "A completed zero-match search is distinct from empty, searching, and provider-error states.",
                    )
                    .unwrap();
            }
        } else {
            harness
                .capture_visual_step(
                    &mut flow,
                    "editor_first_survival",
                    "The persisted Find mode yields its sidebar cells at the ratified survival size so the editor remains usable.",
                )
                .unwrap();
        }

        flow.try_finalize().unwrap();
    }
}

/// Publish the complete permanent desktop-shell evidence pack. This is
/// explicit because it writes SVG, Markdown, manifest, and insta artifacts;
/// normal test runs verify the focused contracts without rewriting evidence.
#[test]
#[ignore = "writes the 12-scene #ETV8 canonical review pack"]
#[cfg_attr(windows, ignore)] // Panel scenes use deterministic /bin/cat.
fn canonical_desktop_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("ETV8_REVIEW_AFTER_COMMIT")
        .expect("set ETV8_REVIEW_AFTER_COMMIT to the tested implementation commit");
    let scenarios = canonical_dark_desktop_scenarios()
        .into_iter()
        .chain(representative_light_desktop_scenarios())
        .collect::<Vec<_>>();
    assert_eq!(
        scenarios.len(),
        12,
        "ratified review matrix is 9 dark + 3 light"
    );

    for scenario in scenarios {
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        let mut flow = scenario
            .review_flow(ETV8_BEFORE_COMMIT, after_commit.as_str())
            .unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                &format!("{}_focused", scenario.focus_owner.as_str()),
                &format!(
                    "Desktop {} scene with {} focus at {}x{}",
                    scenario.scene.as_str(),
                    scenario.focus_owner.as_str(),
                    scenario.grid.width,
                    scenario.grid.height
                ),
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }
}

/// Publish #56C4's identical integrated-fixture canonical matrix, its required
/// light modality witness, and a direct keyboard/mouse interaction sequence.
/// The prior #56C4 artifacts at the pinned integrated commit remain the before
/// side of this targeted live-build refinement.
#[test]
#[ignore = "writes the #56C4 persistent-workbench review pack"]
#[cfg_attr(windows, ignore)]
fn persistent_workbench_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_56C4_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_56C4_REVIEW_AFTER_COMMIT to the source commit");
    let scenarios = persistent_workbench_review_scenarios();
    assert_eq!(scenarios.len(), 14);

    for scenario in &scenarios {
        let mut harness = realize_canonical_desktop_scenario(scenario);
        let mut flow = persistent_workbench_review_flow(scenario, &after_commit, None).unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                &format!("{}_focused", scenario.focus_owner.as_str()),
                &format!(
                    "#56C4 {} with {} focus at {}x{}",
                    scenario.scene.as_str(),
                    scenario.focus_owner.as_str(),
                    scenario.grid.width,
                    scenario.grid.height
                ),
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }

    let interaction_scenario = scenarios
        .iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::IntendedComposition
                && scenario.theme.as_config_name() == "dark"
        })
        .expect("dark intended composition")
        .clone();
    let mut flow = persistent_workbench_review_flow(
        &interaction_scenario,
        &after_commit,
        Some("dark-120x35-interactions"),
    )
    .unwrap();
    let mut harness = realize_canonical_desktop_scenario(&interaction_scenario);

    harness.api_mut().dispatch(Action::FocusFileExplorer);
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "explorer_focused_carets",
            "Explorer owns input through its composed title rule, row cursor, restrained selection, and matched carets.",
        )
        .unwrap();

    harness.api_mut().dispatch(Action::FocusEditor);
    harness.api_mut().dispatch(Action::SplitVertical);
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "two_pane_first_focus",
            "Two sibling document surfaces with quiet one-cell tab boundaries and the first pane carrying the raised active tab.",
        )
        .unwrap();
    harness.api_mut().dispatch(Action::NextSplit);
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "two_pane_transferred_focus",
            "Production focus transfer moves the raised document ownership cue without changing geometry.",
        )
        .unwrap();

    harness.api_mut().dispatch(Action::AddCursorBelow);
    harness.api_mut().dispatch(Action::AddCursorBelow);
    harness.send_key(KeyCode::End, KeyModifiers::SHIFT).unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "multicursor_multiline_selection",
            "Three cursors and line selections retain code contrast without an accent wall.",
        )
        .unwrap();

    harness
        .apply_event(Event::AddOverlay {
            namespace: Some(OverlayNamespace::from_string("56c4-diagnostic".into())),
            range: 0..3,
            face: OverlayFace::Background {
                color: (70, 30, 30),
            },
            priority: 100,
            message: Some("semantic diagnostic contrast".into()),
            extend_to_line_end: true,
            url: None,
        })
        .unwrap();
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "semantic_diagnostic_contrast",
            "Semantic diagnostic contrast remains stronger than ordinary focus and chrome.",
        )
        .unwrap();

    harness
        .send_key(KeyCode::Char('f'), KeyModifiers::ALT)
        .unwrap();
    harness.assert_screen_contains("New File");
    harness
        .capture_visual_step(
            &mut flow,
            "menu_over_workbench",
            "The File menu uses the same restrained surface family over the stable workbench.",
        )
        .unwrap();

    let panel_scenario = scenarios
        .iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::UtilityHierarchy
                && scenario.focus_owner == DesktopFocusOwner::Panel
                && scenario.theme.as_config_name() == "dark"
        })
        .expect("dark panel-focused scene");
    let mut panel = realize_canonical_desktop_scenario(panel_scenario);
    let terminal = canonical_terminal_content_rect(&panel);
    let boundary = canonical_utility_boundary(&panel, terminal);
    panel
        .mouse_drag(
            boundary.x,
            boundary.y,
            boundary.x,
            boundary.y.saturating_add(panel_scenario.grid.height),
        )
        .unwrap();
    panel
        .capture_visual_step(
            &mut flow,
            "real_terminal_panel_resized",
            "Pointer drag resizes the real PTY panel to its minimum while preserving the quiet shared edge.",
        )
        .unwrap();

    let collapse = panel
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .and_then(|geometry| geometry.collapse_panel)
        .expect("resized panel retains its cached collapse action");
    panel.mouse_click(collapse.x, collapse.y).unwrap();
    panel
        .capture_visual_step(
            &mut flow,
            "panel_collapsed_by_pointer",
            "Cached trailing action collapses panel presentation without stranded chrome.",
        )
        .unwrap();
    flow.try_finalize().unwrap();
}

/// Publish the compact #4659 delta pack. The permanent #ETV8 canonical matrix
/// and #8YZW panel pack remain untouched; these six witnesses cover only the
/// transient surfaces changed by the corrected source candidate.
#[test]
#[ignore = "writes the compact corrected-source #4659 transient-surface review pack"]
#[cfg_attr(windows, ignore)] // Light/survival canonical fixtures use deterministic /bin/cat.
fn transient_surfaces_publish_review_pack() {
    use fresh::services::fs::SlowFsConfig;
    use std::time::Duration;

    require_legacy_migration_terminal_support();

    let dark_main = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.grid == crate::common::visual_testing::CellGrid::new(120, 35)
                && scenario.scene == DesktopProofScene::IntendedComposition
        })
        .expect("canonical matrix includes the dark 120x35 composition");
    let mut harness = realize_canonical_desktop_scenario(&dark_main);
    let mut dark_flow = transient_surfaces_review_flow(&dark_main, "dark-120x35").unwrap();

    harness.api_mut().dispatch(Action::GotoLine);
    harness.type_text("3").unwrap();
    harness.assert_screen_contains("Go to line:");
    harness
        .capture_visual_step(
            &mut dark_flow,
            "command_row_goto_line",
            "Dark one-row Go to Line command surface above the persistent status row.",
        )
        .unwrap();
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();

    harness.api_mut().dispatch(Action::Open);
    harness
        .wait_until(|h| h.screen_to_string().contains("Navigation:"))
        .unwrap();
    normalize_file_browser_review_path(&mut harness);
    select_file_browser_row(&mut harness, "commands.rs");
    harness
        .capture_visual_step(
            &mut dark_flow,
            "file_picker_selected",
            "Dark centered Open File picker with command row, selected result, bounded frame, and workbench preserved beneath it.",
        )
        .unwrap();
    harness.send_key(KeyCode::Esc, KeyModifiers::NONE).unwrap();

    let (explorer_x, explorer_y) =
        find_text_in_file_explorer(&harness, dark_main.selected_explorer_row)
            .expect("canonical selected explorer row is visible");
    harness.mouse_right_click(explorer_x, explorer_y).unwrap();
    harness.assert_screen_contains("New File");
    harness
        .capture_visual_step(
            &mut dark_flow,
            "explorer_context_menu",
            "Dark explorer context menu anchored to its selected tree row with a visible focused action.",
        )
        .unwrap();

    let mut slow = SlowFsConfig::none();
    slow.read_dir_delay = Duration::from_secs(2);
    let mut loading = EditorTestHarness::with_slow_fs(120, 35, slow).unwrap();
    fs::write(
        loading.temp_dir_path().unwrap().join("landed_marker.txt"),
        "loading proof\n",
    )
    .unwrap();
    loading
        .send_key(KeyCode::Char('b'), KeyModifiers::CONTROL)
        .unwrap();
    loading.render().unwrap();
    loading.assert_screen_contains("Loading");
    loading
        .capture_visual_step(
            &mut dark_flow,
            "explorer_loading",
            "Dark explorer loading state retains the populated tree content origin and final sidebar chrome.",
        )
        .unwrap();
    dark_flow.try_finalize().unwrap();

    let light = representative_light_desktop_scenarios()
        .into_iter()
        .find(|scenario| scenario.grid.width == 80 && scenario.grid.height == 24)
        .expect("canonical matrix includes the representative light 80x24 scene");
    let mut light_harness = realize_canonical_desktop_scenario(&light);
    let mut light_flow = transient_surfaces_review_flow(&light, "light-80x24").unwrap();
    light_harness.api_mut().dispatch(Action::Open);
    light_harness
        .wait_until(|h| h.screen_to_string().contains("Navigation:"))
        .unwrap();
    normalize_file_browser_review_path(&mut light_harness);
    select_file_browser_row(&mut light_harness, "commands.rs");
    light_harness
        .capture_visual_step(
            &mut light_flow,
            "file_picker_selected",
            "Light centered picker proves selection, focus, and boundary hierarchy without relying on the dark palette.",
        )
        .unwrap();
    light_flow.try_finalize().unwrap();

    let survival = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scenario| scenario.scene == DesktopProofScene::Survival)
        .expect("canonical matrix includes the dark 60x16 survival scene");
    let mut survival_harness = realize_canonical_desktop_scenario(&survival);
    let mut survival_flow = transient_surfaces_review_flow(&survival, "dark-60x16").unwrap();
    survival_harness.api_mut().dispatch(Action::Open);
    survival_harness
        .wait_until(|h| h.screen_to_string().contains("Open file:"))
        .unwrap();
    normalize_file_browser_review_path(&mut survival_harness);
    select_file_browser_row(&mut survival_harness, "commands.rs");
    survival_harness
        .capture_visual_step(
            &mut survival_flow,
            "file_picker_survival",
            "At 60x16 the bounded picker clamps on-screen while editor-first sidebar/panel survival remains intact.",
        )
        .unwrap();
    survival_flow.try_finalize().unwrap();
}

/// Publish task-specific evidence for the terminal-first panel without
/// rewriting the permanent #ETV8 artifacts. The matrix is intentionally the
/// same 9 dark + 3 representative-light canonical scenes, now carrying the
/// exact source commit that adds the one-row panel header and action rail.
#[test]
#[ignore = "writes the 12-scene #8YZW bottom-panel review pack"]
#[cfg_attr(windows, ignore)] // Panel scenes use deterministic /bin/cat.
fn bottom_panel_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let scenarios = canonical_dark_desktop_scenarios()
        .into_iter()
        .chain(representative_light_desktop_scenarios())
        .collect::<Vec<_>>();
    assert_eq!(
        scenarios.len(),
        12,
        "ratified review matrix is 9 dark + 3 light"
    );

    for scenario in scenarios {
        let mut harness = realize_canonical_desktop_scenario(&scenario);
        let mut flow = bottom_panel_review_flow(&scenario).unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                &format!("{}_focused", scenario.focus_owner.as_str()),
                &format!(
                    "#8YZW desktop {} scene with {} focus at {}x{}",
                    scenario.scene.as_str(),
                    scenario.focus_owner.as_str(),
                    scenario.grid.width,
                    scenario.grid.height
                ),
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }
}

/// Capture the rail and divider through real mouse input. This flow is
/// deliberately dark-only and records the exact order a user sees: hover the
/// terminal action, add a terminal, hover then drag the shared separator down
/// to the five-row minimum, and collapse without destroying the utility leaf.
#[test]
#[ignore = "writes the pointer-driven #8YZW bottom-panel review flow"]
#[cfg_attr(windows, ignore)] // The deterministic terminal fixture is Unix-only.
fn bottom_panel_publish_pointer_review_flow() {
    require_legacy_migration_terminal_support();
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::UtilityHierarchy
                && scenario.focus_owner == DesktopFocusOwner::Panel
        })
        .expect("the dark canonical matrix includes a panel-focused utility scene");
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let mut flow = bottom_panel_pointer_review_flow(&scenario).unwrap();

    let panel = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .expect("the panel-focused fixture renders the bottom-panel header");
    let new_terminal = panel
        .new_terminal
        .expect("the panel publishes the cached terminal action");
    harness.mouse_move(new_terminal.x, new_terminal.y).unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "new_terminal_hover",
            "Pointer hover on the cached panel + action.",
        )
        .unwrap();

    harness.mouse_click(new_terminal.x, new_terminal.y).unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "new_terminal_created",
            "The same cached + cell adds a terminal tab in the singleton utility leaf.",
        )
        .unwrap();

    let dock_leaf = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(fresh::view::split::SplitRole::UtilityDock)
        .expect("the pointer flow retains its utility leaf");
    let dock_container = harness
        .editor()
        .split_manager_for_tests()
        .parent_container_of(dock_leaf)
        .expect("the utility leaf has a parent separator");
    let (_, _, separator_x, separator_y, _) = harness
        .editor()
        .get_separator_areas()
        .iter()
        .copied()
        .find(|(container, direction, _, _, _)| {
            *container == dock_container && *direction == SplitDirection::Horizontal
        })
        .expect("the visible panel publishes its shared horizontal separator");
    harness.mouse_move(separator_x, separator_y).unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "separator_hover",
            "Pointer hover on the workbench-scoped panel separator.",
        )
        .unwrap();

    harness
        .mouse_drag(
            separator_x,
            separator_y,
            separator_x,
            separator_y.saturating_add(scenario.grid.height),
        )
        .unwrap();
    assert_eq!(
        harness
            .editor()
            .active_window()
            .bottom_panel
            .preferred_height_rows(),
        5,
        "dragging the panel separator down clamps at the ratified five-row minimum"
    );
    harness
        .capture_visual_step(
            &mut flow,
            "separator_dragged_to_minimum",
            "The shared separator reaches the persisted five-row panel minimum.",
        )
        .unwrap();

    let collapse = harness
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .and_then(|geometry| geometry.collapse_panel)
        .expect("the minimum-height panel retains its cached collapse action");
    harness.mouse_click(collapse.x, collapse.y).unwrap();
    assert!(
        harness
            .editor()
            .get_split_areas()
            .iter()
            .all(|(split, _, _, _, _, _)| *split != dock_leaf),
        "the pointer collapse removes presented geometry without removing the leaf"
    );
    harness
        .capture_visual_step(
            &mut flow,
            "collapsed",
            "The trailing collapse action hides presentation while retaining the dock state.",
        )
        .unwrap();
    flow.try_finalize().unwrap();
}

/// Republish the canonical 12-scene matrix under QPSD provenance. Utility
/// scenes must visibly carry a heterogeneous dock; every non-panel scene is
/// checked byte-for-byte against its ordinary canonical realization.
#[test]
#[ignore = "writes the 12-scene #QPSD utility-target review pack"]
#[cfg_attr(windows, ignore)] // Panel scenes use deterministic /bin/cat.
fn utility_policy_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let scenarios = canonical_dark_desktop_scenarios()
        .into_iter()
        .chain(representative_light_desktop_scenarios())
        .collect::<Vec<_>>();
    assert_eq!(
        scenarios.len(),
        12,
        "ratified review matrix is 9 dark + 3 light"
    );

    for scenario in scenarios {
        let mut harness = realize_utility_policy_scenario(&scenario);
        if scenario.surfaces.panel_desired_open {
            if scenario.survival.is_some() {
                let dock = harness
                    .editor()
                    .split_manager_for_tests()
                    .find_leaf_by_role(fresh::view::split::SplitRole::UtilityDock)
                    .expect("the hidden survival panel retains its dock leaf");
                assert_eq!(
                    harness
                        .editor()
                        .split_view_state_for_tests(dock)
                        .expect("the retained dock has target state")
                        .buffer_tab_ids_vec()
                        .len(),
                    3,
                    "60x16 hides presentation without discarding utility targets"
                );
            } else {
                for label in ["Output", "Issues", "Terminal"] {
                    harness.assert_screen_contains(label);
                }
            }
        } else {
            let baseline = realize_canonical_desktop_scenario(&scenario);
            assert_eq!(
                harness.screen_to_string(),
                baseline.screen_to_string(),
                "QPSD must leave non-panel canonical scene {} unchanged",
                scenario.id
            );
        }

        let mut flow = utility_policy_review_flow(&scenario).unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                &format!("{}_focused", scenario.focus_owner.as_str()),
                &format!(
                    "#QPSD desktop {} scene with {} focus at {}x{}",
                    scenario.scene.as_str(),
                    scenario.focus_owner.as_str(),
                    scenario.grid.width,
                    scenario.grid.height
                ),
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }
}

/// Publish the first-class utility-mode matrix with normal, Mosh-like,
/// constrained, survival, and representative opaque palettes. Each visible
/// panel captures all three real selections through production actions.
#[test]
#[ignore = "writes the #VYAF first-class utility-mode review pack"]
#[cfg_attr(windows, ignore)]
fn utility_modes_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let application = application_frame_review_scenarios();
    let find = |id: &str| {
        application
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing canonical scenario {id}"))
            .clone()
    };
    let terminal_panel = find("terminal-host-blue-utility-120x35-panel");
    let mut dark_panel = terminal_panel.clone();
    dark_panel.id = "vyaf-opaque-dark-utility-120x35".into();
    dark_panel.theme = DesktopReviewTheme::Dark;
    let mut light_panel = find("terminal-host-blue-utility-80x24");
    light_panel.id = "vyaf-opaque-light-utility-80x24".into();
    light_panel.theme = DesktopReviewTheme::Light;
    let mut contrast_panel = light_panel.clone();
    contrast_panel.id = "vyaf-high-contrast-utility-80x24".into();
    contrast_panel.theme = DesktopReviewTheme::HighContrast;

    let scenarios = vec![
        terminal_panel,
        find("terminal-host-blue-mosh-composition-92x40"),
        find("terminal-host-blue-utility-80x24"),
        find("terminal-host-blue-survival-60x16"),
        dark_panel,
        light_panel,
        contrast_panel,
    ];

    for scenario in scenarios {
        let mut harness = realize_utility_policy_scenario(&scenario);
        let mut flow = utility_modes_review_flow(&scenario).unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                "output",
                if scenario.survival.is_some() {
                    "At 60x16 the desired utility targets survive while the panel and its selectors are intentionally absent."
                } else {
                    "Output is active over the fixture's intentionally empty References producer; nested identity is retained without invented content."
                },
            )
            .unwrap();
        if scenario.survival.is_none() {
            harness.api_mut().dispatch(Action::ShowUtilityIssues);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "issues",
                    "Issues selects the fixture's intentionally empty diagnostics target without adding a second panel or header row.",
                )
                .unwrap();
            harness.api_mut().dispatch(Action::ShowUtilityTerminal);
            harness.render().unwrap();
            harness
                .capture_visual_step(
                    &mut flow,
                    "terminal",
                    "Terminal selects the existing live PTY collection; sessions remain nested for #CFCX.",
                )
                .unwrap();
        } else {
            assert!(
                harness
                    .editor()
                    .split_tab_geometry_for_tests()
                    .iter()
                    .all(|geometry| geometry.presentation
                        != fresh::view::ui::tabs::TabBarPresentation::BottomPanel),
                "60x16 survival keeps targets while hiding panel presentation"
            );
        }
        flow.try_finalize().unwrap();
    }

    // Honest named-channel lifecycle: this uses the production Output seam and
    // stable mode action, not a synthetic plugin buffer.
    let mut output_scenario = find("terminal-host-blue-utility-120x35-panel");
    output_scenario.id = "vyaf-named-output-lifecycle-120x35".into();
    let mut output = realize_canonical_desktop_scenario(&output_scenario);
    output
        .editor_mut()
        .replace_output_channel_for_tests("Build", "", true);
    output.api_mut().dispatch(Action::ShowUtilityOutput);
    output.render().unwrap();
    let mut output_flow = utility_modes_review_flow(&output_scenario).unwrap();
    output
        .capture_visual_step(
            &mut output_flow,
            "empty",
            "The named Build channel is selected through the real Output mode and states that it has no output yet.",
        )
        .unwrap();
    output.editor_mut().append_output_channel_for_tests(
        "Build",
        "Compiling fresh-editor\nFinished dev profile in 4.2s\n",
        false,
    );
    output.render().unwrap();
    output
        .capture_visual_step(
            &mut output_flow,
            "appended",
            "A background append preserves the selected channel identity and displays the incoming suffix in order.",
        )
        .unwrap();
    output.editor_mut().replace_output_channel_for_tests(
        "Build",
        "Build succeeded\n0 warnings, 0 errors\n",
        false,
    );
    output.render().unwrap();
    output
        .capture_visual_step(
            &mut output_flow,
            "replaced",
            "An explicit update replaces Build's body without changing its named channel or Output selection.",
        )
        .unwrap();
    output_flow.try_finalize().unwrap();

    // Real diagnostics producer: a fake language server publishes navigable
    // diagnostics, and the shipped plugin creates/populates the Issues target.
    let temp_dir = tempfile::TempDir::new().unwrap();
    let _fake_server = FakeLspServer::spawn_many_diagnostics(temp_dir.path(), 3).unwrap();
    let project_root = temp_dir.path().to_path_buf();
    let plugins_dir = project_root.join("plugins");
    fs::create_dir(&plugins_dir).unwrap();
    copy_plugin(&plugins_dir, "diagnostics_panel");
    copy_plugin_lib(&plugins_dir);
    let test_file = project_root.join("utility_modes_diagnostics.rs");
    fs::write(
        &test_file,
        (0..30)
            .map(|line| format!("line {line:02} content here\n"))
            .collect::<String>(),
    )
    .unwrap();
    let mut config = Config::default();
    config.editor.animations = false;
    config.lsp.insert(
        "rust".into(),
        fresh::types::LspLanguageConfig::Multi(vec![fresh::services::lsp::LspServerConfig {
            command: FakeLspServer::many_diagnostics_script_path(temp_dir.path())
                .to_string_lossy()
                .to_string(),
            args: Some(Vec::new()),
            enabled: true,
            auto_start: true,
            process_limits: fresh::services::process_limits::ProcessLimits::default(),
            initialization_options: None,
            env: Default::default(),
            language_id_overrides: Default::default(),
            root_markers: Default::default(),
            name: None,
            only_features: None,
            except_features: None,
        }]),
    );
    let mut issues =
        EditorTestHarness::with_config_and_working_dir(120, 35, config, project_root).unwrap();
    issues.open_file(&test_file).unwrap();
    issues.render().unwrap();
    issues
        .wait_until(|h| {
            let diagnostic_ns = fresh::services::lsp::diagnostics::lsp_diagnostic_namespace();
            h.editor()
                .active_state()
                .overlays
                .all()
                .iter()
                .any(|overlay| overlay.namespace.as_ref() == Some(&diagnostic_ns))
        })
        .unwrap();
    issues.api_mut().dispatch(Action::ShowUtilityIssues);
    issues
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("Diagnostics (") && screen.contains("[E]")
        })
        .unwrap();
    let mut issues_scenario = find("terminal-host-blue-utility-120x35-panel");
    issues_scenario.id = "vyaf-real-diagnostics-issues-120x35".into();
    let mut issues_flow = utility_modes_review_flow(&issues_scenario).unwrap();
    issues
        .capture_visual_step(
            &mut issues_flow,
            "populated",
            "Issues is populated by the shipped diagnostics plugin from three real LSP diagnostics; each entry carries its source location for editor navigation.",
        )
        .unwrap();
    issues_flow.try_finalize().unwrap();
}

/// Publish the corrected selector grammar against the accepted continuous
/// application frame. This deliberately combines a populated Changes sidebar
/// with the real UtilityDock so one artifact exposes both selector bands and
/// the document-tab/top-perimeter relationship.
#[test]
#[ignore = "writes the #K7FY quiet-selector review pack"]
#[cfg_attr(windows, ignore)]
fn quiet_selectors_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_K7FY_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_K7FY_REVIEW_AFTER_COMMIT to the source commit");
    let wanted = [
        "terminal-host-blue-utility-120x35-panel",
        "terminal-host-blue-utility-80x24",
        "terminal-host-blue-survival-60x16",
    ];
    let mut scenarios = application_frame_review_scenarios()
        .into_iter()
        .filter(|scenario| wanted.contains(&scenario.id.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(scenarios.len(), wanted.len());
    for scenario in &mut scenarios {
        scenario.theme = DesktopReviewTheme::Dark;
        scenario.id = format!("k7fy-dark-{}x{}", scenario.grid.width, scenario.grid.height);
    }

    for scenario in scenarios {
        let mut context = scenario.review_context("93a73275d", after_commit.as_str());
        context.scene = format!("#K7FY {}", scenario.id);
        context.references.extend([
            ReviewReference::identifier("#K7FY:quiet-fixed-position-selectors"),
            ReviewReference::identifier("#7KVH:accepted-continuous-application-frame"),
            ReviewReference::identifier(
                "ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e",
            ),
        ]);
        context.constitution_clauses = vec![
            "Product silhouette".into(),
            "Hierarchy before decoration".into(),
            "Spacing and alignment".into(),
            "Sidebar".into(),
            "Document tabs and splits".into(),
            "Bottom panel".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Quiet Selectors #K7FY {}", scenario.id),
            "Quiet selectors and document-frame joint review",
            "Explore/Find/Changes and Output/Issues/Terminal remain fixed text selectors; only documents retain tab contours.",
        )
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_utility_policy_scenario(&scenario);
        seed_changes_visual_review(&mut harness);
        harness.api_mut().dispatch(Action::ShowWorkspaceChanges);
        if scenario.survival.is_none() {
            harness.wait_for_screen_contains("Staged (1)").unwrap();
        } else {
            harness.render().unwrap();
        }
        harness
            .capture_visual_step(
                &mut flow,
                "fixed_text_selectors",
                if scenario.survival.is_some() {
                    "At 60x16 the populated editor survives while editor-first policy hides complete sidebar and UtilityDock projections; no selector fragments remain."
                } else {
                    "Populated Changes and UtilityDock surfaces use quiet fixed-position selectors beneath the accepted outer frame; the document tab alone opens through its baseline."
                },
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }
}

/// Publish the final TTT-comparison chrome pass: real inner document-tab
/// padding, bright typographic workspace selection, and the quiet `»  ⋮`
/// sidebar action rail. The same canonical sizes make this directly
/// comparable with #K7FY rather than introducing a friendlier one-off scene.
#[test]
#[ignore = "writes the #99CJ chrome-rhythm review pack"]
#[cfg_attr(windows, ignore)]
fn chrome_rhythm_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let after_commit = std::env::var("FRESH_99CJ_REVIEW_AFTER_COMMIT")
        .expect("set FRESH_99CJ_REVIEW_AFTER_COMMIT to the source commit");
    let wanted = [
        "terminal-host-blue-utility-120x35-panel",
        "terminal-host-blue-utility-80x24",
        "terminal-host-blue-survival-60x16",
    ];
    let mut scenarios = application_frame_review_scenarios()
        .into_iter()
        .filter(|scenario| wanted.contains(&scenario.id.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(scenarios.len(), wanted.len());
    for scenario in &mut scenarios {
        scenario.theme = DesktopReviewTheme::Dark;
        scenario.id = format!("99cj-dark-{}x{}", scenario.grid.width, scenario.grid.height);
        if scenario.grid.width == 120 {
            // The full-size proof must exercise the complete fixed-position
            // mode row. The canonical fixture's older 24-cell sidebar is the
            // constrained case; 28 cells leaves Explore, Find, Changes and
            // the quiet action rail simultaneously visible.
            scenario.surfaces.sidebar_width = 28;
        }
    }

    for scenario in scenarios {
        let mut context = scenario.review_context("ece821481", after_commit.as_str());
        context.scene = format!("#99CJ {}", scenario.id);
        context.references.extend([
            ReviewReference::identifier("#99CJ:ttt-tab-and-sidebar-rhythm"),
            ReviewReference::identifier("#K7FY:quiet-fixed-position-selectors"),
            ReviewReference::identifier(
                "ttt.png sha256:16b21721ef5ec8fef3d82b5220e44aa3b2058378214332cf7a93a79f27414e5e",
            ),
        ]);
        context.constitution_clauses = vec![
            "Hierarchy before decoration".into(),
            "Spacing and alignment".into(),
            "Sidebar".into(),
            "Document tabs and splits".into(),
            "Geometry is behavior".into(),
            "Editor-first survival policy".into(),
        ];
        let mut flow = VisualFlow::new(
            &format!("Chrome Rhythm #99CJ {}", scenario.id),
            "TTT document-tab and workspace-header rhythm review",
            "Document tabs carry symmetric inner padding; workspace modes remain typographic and the sidebar action rail degrades to functional overflow/menu controls.",
        )
        .with_review_context(context)
        .unwrap();
        let mut harness = realize_utility_policy_scenario(&scenario);
        seed_changes_visual_review(&mut harness);
        harness.api_mut().dispatch(Action::ShowWorkspaceExplore);
        harness.render().unwrap();
        if scenario.grid.width == 120 {
            assert!(
                harness.find_text_on_screen("Changes").is_some(),
                "full-size sidebar must retain all fixed workspace modes"
            );
        }
        if scenario.survival.is_none() {
            assert!(harness.find_text_on_screen("»").is_some());
            assert!(harness.find_text_on_screen("⋮").is_some());

            let tab_geometry = harness.editor().split_tab_geometry_for_tests();
            let padded_active_tab = tab_geometry
                .iter()
                .filter(|geometry| {
                    geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::Document
                })
                .flat_map(|geometry| geometry.tabs.iter().copied())
                .find(|(label, close)| label.width >= 4 && close.width == 3)
                .unwrap_or_else(|| {
                    panic!("proof publishes padded document-tab hit geometry: {tab_geometry:?}")
                });
            let (label, close) = padded_active_tab;
            assert_eq!(label.right(), close.x);
            assert_eq!(
                close.width, 3,
                "×, inner padding, and the ownership wall remain one contiguous pointer target"
            );
        }
        harness
            .capture_visual_step(
                &mut flow,
                "tab_and_sidebar_rhythm",
                if scenario.survival.is_some() {
                    "At 60x16 the editor-first survival policy still removes complete secondary surfaces; expanded-tab padding cannot strand clipped chrome."
                } else if scenario.grid.width == 80 {
                    "At 80x24 complete leading workspace modes remain fixed while `»` reaches the hidden peer and `⋮` exposes sidebar actions; the document tab keeps symmetric inner padding."
                } else {
                    "At 120x35 Explore/Find/Changes, `»  ⋮`, the continuous frame, and the symmetrically padded active document tab all remain simultaneously legible."
                },
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }
}

#[test]
#[ignore = "writes the #CFCX vertical terminal-session rail review pack"]
#[cfg_attr(windows, ignore)]
fn terminal_session_rail_publish_review_pack() {
    require_legacy_migration_terminal_support();
    let application = application_frame_review_scenarios();
    let find = |id: &str| {
        application
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing canonical scenario {id}"))
            .clone()
    };
    let base = find("terminal-host-blue-utility-120x35-panel");
    let mut dark = base.clone();
    dark.id = "cfcx-opaque-dark-utility-120x35".into();
    dark.theme = DesktopReviewTheme::Dark;
    let mut light = find("terminal-host-blue-utility-80x24");
    light.id = "cfcx-opaque-light-utility-80x24".into();
    light.theme = DesktopReviewTheme::Light;
    let mut contrast = light.clone();
    contrast.id = "cfcx-high-contrast-utility-80x24".into();
    contrast.theme = DesktopReviewTheme::HighContrast;
    let scenarios = vec![
        base.clone(),
        find("terminal-host-blue-mosh-composition-92x40"),
        find("terminal-host-blue-utility-80x24"),
        find("terminal-host-blue-survival-60x16"),
        dark,
        light,
        contrast,
    ];

    for scenario in scenarios {
        let mut harness = realize_utility_policy_scenario(&scenario);
        harness.api_mut().dispatch(Action::ShowUtilityTerminal);
        harness.api_mut().dispatch(Action::OpenTerminalInDock);
        harness.render().unwrap();
        if scenario.survival.is_none() {
            let rail = harness
                .editor()
                .split_tab_geometry_for_tests()
                .into_iter()
                .find(|geometry| {
                    geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
                })
                .and_then(|geometry| geometry.terminal_session_rail)
                .expect("visible plural Terminal fixture publishes its rail");
            assert_eq!(rail.items.len(), 2);
            assert!(rail.items[1].active);
        } else {
            assert!(harness
                .editor()
                .split_tab_geometry_for_tests()
                .iter()
                .all(|geometry| geometry.presentation
                    != fresh::view::ui::tabs::TabBarPresentation::BottomPanel));
        }
        let mut flow = terminal_rail_review_flow(&scenario).unwrap();
        harness
            .capture_visual_step(
                &mut flow,
                "two_sessions",
                if scenario.survival.is_some() {
                    "At 60x16 both live PTYs survive while editor-first policy hides the complete utility projection and exposes no stale rail target."
                } else {
                    "Two live PTYs remain nested behind fixed Output/Issues/Terminal modes; the selected ordinal opens directly into the inset PTY grid."
                },
            )
            .unwrap();
        flow.try_finalize().unwrap();
    }

    // Overflow is a separate 120x35 composition so the canonical two-session
    // captures remain easy to compare. The active final session must stay in
    // view and only the truthful upward overflow affordance is painted.
    let mut overflow_scenario = base;
    overflow_scenario.id = "cfcx-overflow-utility-120x35".into();
    let mut overflow = realize_utility_policy_scenario(&overflow_scenario);
    overflow.api_mut().dispatch(Action::ShowUtilityTerminal);
    for _ in 0..9 {
        overflow.api_mut().dispatch(Action::OpenTerminalInDock);
    }
    overflow.render().unwrap();
    let rail = overflow
        .editor()
        .split_tab_geometry_for_tests()
        .into_iter()
        .find(|geometry| {
            geometry.presentation == fresh::view::ui::tabs::TabBarPresentation::BottomPanel
        })
        .and_then(|geometry| geometry.terminal_session_rail)
        .expect("overflow fixture publishes the terminal rail");
    assert!(rail.scroll_up.is_some());
    assert!(rail.scroll_down.is_none());
    assert!(rail.items.iter().any(|item| item.active));
    let mut overflow_flow = terminal_rail_review_flow(&overflow_scenario).unwrap();
    overflow
        .capture_visual_step(
            &mut overflow_flow,
            "active_visible",
            "Ten live PTYs overflow the rail; the active final session remains visible and the upward marker truthfully identifies hidden earlier sessions.",
        )
        .unwrap();
    overflow_flow.try_finalize().unwrap();
}

/// A direct selection/close sequence provides visual evidence that all three
/// utilities are peers in one dock and that closing References restores the
/// most-recent remaining utility instead of destroying the dock or PTY.
#[test]
#[ignore = "writes the #QPSD utility-target arbitration review flow"]
#[cfg_attr(windows, ignore)] // The deterministic terminal fixture is Unix-only.
fn utility_policy_publish_arbitration_review_flow() {
    require_legacy_migration_terminal_support();
    let scenario = canonical_dark_desktop_scenarios()
        .into_iter()
        .find(|scenario| {
            scenario.scene == DesktopProofScene::UtilityHierarchy
                && scenario.focus_owner == DesktopFocusOwner::Panel
        })
        .expect("the dark canonical matrix includes a panel-focused utility scene");
    let mut harness = realize_canonical_desktop_scenario(&scenario);
    let mut flow = utility_policy_arbitration_review_flow(&scenario).unwrap();
    let dock = harness
        .editor()
        .split_manager_for_tests()
        .find_leaf_by_role(fresh::view::split::SplitRole::UtilityDock)
        .expect("the canonical fixture creates the utility dock");
    let terminal = harness
        .editor()
        .split_view_state_for_tests(dock)
        .expect("terminal has dock target state")
        .buffer_tab_ids_vec()
        .into_iter()
        .next()
        .expect("terminal fixture creates its first target");
    harness
        .capture_visual_step(
            &mut flow,
            "terminal_active",
            "The canonical live terminal is the first dock target.",
        )
        .unwrap();

    create_utility_policy_target(&mut harness, "*Problems*", "qpsd-arbitration-problems");
    let problems = *harness
        .editor()
        .panel_ids_for_test()
        .get("qpsd-arbitration-problems")
        .expect("Problems stable target is registered");
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "problems_selected",
            "Explicit Problems selection reuses its stable dock target.",
        )
        .unwrap();

    create_utility_policy_target(&mut harness, "*References*", "qpsd-arbitration-references");
    let references = *harness
        .editor()
        .panel_ids_for_test()
        .get("qpsd-arbitration-references")
        .expect("References stable target is registered");
    harness.render().unwrap();
    harness
        .capture_visual_step(
            &mut flow,
            "references_selected",
            "References joins the same terminal and Problems dock hierarchy.",
        )
        .unwrap();

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::CloseBuffer {
            buffer_id: references,
        })
        .unwrap();
    harness.render().unwrap();
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(problems),
        "closing the active References target returns to Problems by MRU"
    );
    harness
        .capture_visual_step(
            &mut flow,
            "references_closed_mru_problems",
            "Closing References retains the dock and restores Problems.",
        )
        .unwrap();

    harness
        .editor_mut()
        .handle_plugin_command(PluginCommand::ShowBuffer {
            buffer_id: terminal,
        })
        .unwrap();
    harness.render().unwrap();
    assert_eq!(
        harness
            .editor()
            .split_manager_for_tests()
            .buffer_for_split(dock),
        Some(terminal),
        "ShowBuffer routes the still-live terminal back to its owning dock"
    );
    harness
        .capture_visual_step(
            &mut flow,
            "terminal_still_live",
            "Returning to Terminal 0 preserves the original PTY target.",
        )
        .unwrap();
    flow.try_finalize().unwrap();
}

/// Comprehensive visual test A:
/// - File explorer: OPEN
/// - Line wrapping: ON (default)
/// - Multiple cursors: YES (3 cursors selecting "hello")
/// - Syntax highlighting: YES (Rust code)
/// - LSP diagnostics: YES (margin bullets)
/// - Vertical scroll: YES (buffer scrolled partway)
/// - Split view: NO
/// - Command palette: CLOSED
#[test]
#[cfg_attr(windows, ignore)] // Visual regression tests require consistent terminal rendering
fn visual_comprehensive_a() {
    init_tracing_from_env();
    let mut harness = EditorTestHarness::with_temp_project(100, 30).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create test files for the file explorer
    fs::create_dir_all(project_dir.join("src")).unwrap();
    fs::write(
        project_dir.join("src/main.rs"),
        r#"// Main entry point
fn main() {
    let hello = "world";
    let hello = "again";
    let hello = "once more";
    println!("{}", hello);
}

// Helper function
fn helper(x: i32) -> i32 {
    let unused_var = 5;
    let another_unused = 10;
    x * 2
}

// More code to enable scrolling
fn long_function() {
    println!("Line 1");
    println!("Line 2");
    println!("Line 3");
    println!("Line 4");
    println!("Line 5");
}
"#,
    )
    .unwrap();
    fs::write(
        project_dir.join("README.md"),
        "# Test Project\n\nA test project for visual regression.\n",
    )
    .unwrap();
    fs::write(
        project_dir.join("Cargo.toml"),
        "[package]\nname = \"test\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    let mut flow = VisualFlow::new(
        "Comprehensive UI A",
        "Visual Regression",
        "File explorer open, line wrap on, multicursors, diagnostics, scrolled",
    );

    // Open the Rust file
    harness.open_file(&project_dir.join("src/main.rs")).unwrap();
    harness.render().unwrap();

    // Open file explorer with Ctrl+E
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Wait for file explorer to load and auto-expand to show the current
    // file (issue #1569): `src/` is expanded automatically, no manual
    // navigation required. The presence of `main.rs` (the active file)
    // in the explorer pane is the persistent proof the auto-expand
    // happened. Originally also matched the transient
    // "File explorer ready" status message, but at 100×30 — the
    // canonical visual-regression terminal size — that message is
    // truncated to "File explor..." when the `{remote}` indicator
    // is on the bar, leaving the wait blocked forever.
    let _ = harness.wait_until(|h| {
        let s = h.screen_to_string();
        s.contains("main.rs")
    });
    harness.render().unwrap();

    // Focus back on the editor pane (Ctrl+E when in file explorer focuses editor)
    harness
        .send_key(KeyCode::Char('e'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Add LSP diagnostic markers (simulated)
    {
        // Add diagnostic overlay for "unused_var" on line 11
        harness
            .apply_event(Event::AddOverlay {
                namespace: Some(OverlayNamespace::from_string("lsp-diagnostic".to_string())),
                range: 230..240,
                face: OverlayFace::Background {
                    color: (60, 20, 20),
                },
                priority: 100,
                message: Some("unused variable: `unused_var`".to_string()),
                extend_to_line_end: false,
                url: None,
            })
            .unwrap();
    }

    // Scroll down a bit to show scrolled state
    for _ in 0..5 {
        harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    }
    harness.render().unwrap();

    // Create multiple cursors by selecting "hello" occurrences
    // First, search for a word that appears multiple times
    harness
        .send_key(KeyCode::Char('w'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Add next occurrence (Ctrl+D)
    harness
        .send_key(KeyCode::Char('d'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness
        .send_key(KeyCode::Char('d'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Capture the comprehensive state
    harness
        .capture_visual_step(
            &mut flow,
            "state_a",
            "File explorer open + syntax highlighting + diagnostics + multicursors + scrolled",
        )
        .unwrap();
}

/// Comprehensive visual test B:
/// - File explorer: CLOSED
/// - Command palette: OPEN (with filter text)
/// - Line wrapping: OFF
/// - Horizontal scroll: YES (long line scrolled right)
/// - Split view: YES (horizontal split with two files)
/// - Vertical scroll: YES
/// - Multiple cursors: NO (single cursor)
/// - LSP diagnostics: NO
#[test]
fn visual_comprehensive_b() {
    // Configure with line wrapping disabled
    let mut config = Config::default();
    config.editor.line_wrap = false;
    // Fixed visual witnesses must not capture a phase-dependent cursor cell.
    config.editor.animations = false;

    let mut harness = EditorTestHarness::with_temp_project_and_config(120, 30, config).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // Create test files
    fs::write(
        project_dir.join("file1.rs"),
        r#"// File 1 - Contains a very long line that will require horizontal scrolling to see the end of it completely when line wrapping is disabled
fn main() {
    let very_long_variable_name_that_extends_beyond_normal_view = "This is a string with a lot of content that goes way past the edge";
    println!("{}", very_long_variable_name_that_extends_beyond_normal_view);
}
"#,
    )
    .unwrap();
    fs::write(
        project_dir.join("file2.rs"),
        r#"// File 2 - Secondary file shown in split view
fn helper() {
    let x = 42;
    let y = x * 2;
    println!("Result: {}", y);
}
"#,
    )
    .unwrap();

    let mut flow = VisualFlow::new(
        "Comprehensive UI B",
        "Visual Regression",
        "Command palette open, split view, line wrap off, horizontal scroll",
    );

    // Open first file
    harness.open_file(&project_dir.join("file1.rs")).unwrap();
    harness.render().unwrap();

    // Create horizontal split via command palette
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.type_text("split horiz").unwrap();
    harness
        .send_key(KeyCode::Enter, KeyModifiers::NONE)
        .unwrap();
    harness.render().unwrap();

    // Open second file in the new split
    harness.open_file(&project_dir.join("file2.rs")).unwrap();
    harness.render().unwrap();

    // Go back to first pane and scroll right to show horizontal scroll
    harness
        .send_key(KeyCode::Char('k'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Move to the long line (line 3)
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness.send_key(KeyCode::Down, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();

    // Scroll right on the long line
    harness.send_key(KeyCode::End, KeyModifiers::NONE).unwrap();
    harness.render().unwrap();

    // Now open command palette with some filter text showing
    harness
        .send_key(KeyCode::Char('p'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();
    harness.type_text("help").unwrap();
    harness.render().unwrap();

    // Wait for the command palette to fully render with the "help" filter text
    harness
        .wait_until(|h| {
            let screen = h.screen_to_string();
            screen.contains("help")
        })
        .unwrap();

    // Capture the comprehensive state
    harness
        .capture_visual_step(
            &mut flow,
            "state_b",
            "Split view + command palette open + line wrap off + horizontal scroll",
        )
        .unwrap();
}

/// Temporary legacy-shell visual witness: one editor pane beside a live,
/// deterministic integrated terminal. Remove at daily-driver cutover with the
/// old shell and its migration gate.
#[test]
#[cfg_attr(windows, ignore)] // The deterministic /bin/cat fixture is Unix-only.
fn legacy_migration_terminal_split_visual() {
    require_legacy_migration_terminal_support();

    let mut config = Config::default();
    config.editor.animations = false;
    config.editor.legacy_shell = true;
    config.terminal.shell = Some(TerminalShellConfig {
        // Cat keeps the PTY live while avoiding a host shell prompt in the
        // snapshot; the test writes its stable marker directly below.
        command: "/bin/cat".to_string(),
        args: Vec::new(),
    });

    let mut harness = EditorTestHarness::with_temp_project_and_config(120, 35, config).unwrap();
    let project_dir = harness.project_dir().unwrap();
    fs::write(
        project_dir.join("legacy_editor_pane.rs"),
        "fn legacy_editor_pane() {\n    let shell = \"temporary witness\";\n}\n",
    )
    .unwrap();
    harness
        .open_file(&project_dir.join("legacy_editor_pane.rs"))
        .unwrap();
    harness.editor_mut().split_pane_vertical();
    harness.render().unwrap();

    // The active split is an implementation detail; move once like the
    // existing terminal/split E2Es, then open the terminal through production
    // editor behavior so the capture preserves the real shell composition.
    harness.editor_mut().next_split();
    harness.editor_mut().open_terminal();
    let terminal_buffer = harness.editor().active_buffer_id();
    let terminal_id = harness
        .editor()
        .active_window()
        .get_terminal_id(terminal_buffer)
        .expect("open terminal should attach a terminal buffer");
    harness
        .editor()
        .terminal_manager()
        .get(terminal_id)
        .expect("terminal handle should exist")
        .write(b"LEGACY_MIGRATION_TERMINAL_READY\n");

    // In canonical TTY mode, the kernel echoes this input once and cat emits
    // it once more. The first visible marker is therefore an intermediate
    // frame; freeze only the final two-marker state represented by the
    // deterministic snapshot below.
    harness
        .wait_until(|h| {
            h.screen_to_string()
                .matches(LEGACY_MIGRATION_TERMINAL_READY)
                .count()
                == 2
        })
        .unwrap();
    harness.render().unwrap();

    let mut flow = VisualFlow::new(
        "Legacy Migration Terminal Split",
        "Desktop Shell Migration (temporary)",
        "Temporary old-shell rollback witness; delete with the old shell and migration gate at daily-driver cutover.",
    );
    harness
        .capture_visual_step(
            &mut flow,
            "terminal_split",
            "Editor split beside deterministic live integrated terminal",
        )
        .unwrap();
    flow.finalize();
}

/// Temporary migration interaction witness. It finds both controls in the
/// rendered buffer rather than preserving the old shell's row/column model.
/// Remove at daily-driver cutover with the old shell and its migration gate.
#[test]
fn legacy_migration_chrome_click_uses_rendered_coordinates() {
    let mut config = Config::default();
    config.editor.legacy_shell = true;
    let mut harness = EditorTestHarness::with_config(80, 24, config).unwrap();
    harness.render().unwrap();

    let (plus_col, plus_row) = harness.find_text_on_screen("+").unwrap_or_else(|| {
        panic!(
            "expected drawn new-tab control\n{}",
            harness.screen_to_string()
        )
    });
    harness.mouse_click(plus_col, plus_row).unwrap();
    harness.assert_screen_contains("New Terminal");
    harness.assert_screen_contains("New File");

    let mut flow = VisualFlow::new(
        "Legacy Migration Chrome Click",
        "Desktop Shell Migration (temporary)",
        "Temporary old-shell rollback witness; delete with the old shell and migration gate at daily-driver cutover.",
    );
    harness
        .capture_visual_step(
            &mut flow,
            "new_tab_menu",
            "New-tab menu opened by clicking the control where it was rendered",
        )
        .unwrap();
    flow.finalize();

    let (new_file_col, new_file_row) =
        harness.find_text_on_screen("New File").unwrap_or_else(|| {
            panic!(
                "expected drawn New File menu item after opening the menu\n{}",
                harness.screen_to_string()
            )
        });
    harness.mouse_click(new_file_col, new_file_row).unwrap();
    harness.assert_screen_not_contains("New Terminal");
    harness.assert_screen_contains("[No Name] 2");
}

// ============================================================================
// Functional tests (no visual captures, but preserve important assertions)
// ============================================================================

/// Test that undo after successful rename restores all occurrences in one step
#[test]
fn test_lsp_rename_undo_restores_all() {
    use lsp_types::{Position, Range, TextEdit, WorkspaceEdit};
    use std::collections::HashMap;
    use std::io::Write;

    // Create a temporary file for this test
    let temp_dir = tempfile::tempdir().unwrap();
    let test_file = temp_dir.path().join("test.rs");
    let mut file = std::fs::File::create(&test_file).unwrap();
    writeln!(file, "fn calculate(value: i32) -> i32 {{").unwrap();
    writeln!(file, "    let result = value * 2;").unwrap();
    writeln!(file, "    println!(\"Value: {{}}\", value);").unwrap();
    writeln!(file, "    result").unwrap();
    writeln!(file, "}}").unwrap();
    drop(file);

    let mut harness = EditorTestHarness::new(100, 30).unwrap();

    // Open the temporary file
    harness.open_file(&test_file).unwrap();
    harness.render().unwrap();

    // Save the original buffer content
    let original_content = harness.get_buffer_content().unwrap();
    assert!(original_content.contains("fn calculate(value: i32)"));
    assert_eq!(original_content.matches("value").count(), 3);

    // Create file URI from the temp file path
    let file_uri = fresh_core::file_uri::path_to_lsp_uri(&test_file).unwrap();

    // Simulate LSP WorkspaceEdit response with multiple edits
    #[allow(clippy::mutable_key_type)]
    let mut changes = HashMap::new();
    changes.insert(
        file_uri.clone(),
        vec![
            TextEdit {
                range: Range {
                    start: Position {
                        line: 0,
                        character: 13,
                    },
                    end: Position {
                        line: 0,
                        character: 18,
                    },
                },
                new_text: "amount".to_string(),
            },
            TextEdit {
                range: Range {
                    start: Position {
                        line: 1,
                        character: 17,
                    },
                    end: Position {
                        line: 1,
                        character: 22,
                    },
                },
                new_text: "amount".to_string(),
            },
            TextEdit {
                range: Range {
                    start: Position {
                        line: 2,
                        character: 28,
                    },
                    end: Position {
                        line: 2,
                        character: 33,
                    },
                },
                new_text: "amount".to_string(),
            },
        ],
    );

    let workspace_edit = WorkspaceEdit {
        changes: Some(changes),
        document_changes: None,
        change_annotations: None,
    };

    // Call handle_rename_response directly to simulate LSP rename response
    harness
        .editor_mut()
        .handle_rename_response(1, Ok(workspace_edit))
        .unwrap();
    harness.render().unwrap();

    // Verify all occurrences were renamed
    let renamed_content = harness.get_buffer_content().unwrap();
    assert!(
        renamed_content.contains("fn calculate(amount: i32)"),
        "Parameter should be renamed to 'amount'"
    );
    assert_eq!(
        renamed_content.matches("amount").count(),
        3,
        "Should have 3 occurrences of 'amount'"
    );
    assert_eq!(
        renamed_content.matches("value").count(),
        0,
        "Should have no occurrences of 'value' as identifier"
    );

    // Perform undo (Ctrl+Z)
    harness
        .send_key(KeyCode::Char('z'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    // Verify ALL occurrences are restored to original in ONE undo step
    let after_undo_content = harness.get_buffer_content().unwrap();
    assert_eq!(
        after_undo_content, original_content,
        "Single undo should restore all occurrences to 'value'"
    );
    assert!(
        after_undo_content.contains("fn calculate(value: i32)"),
        "Parameter should be restored to 'value'"
    );
    assert_eq!(
        after_undo_content.matches("value").count(),
        3,
        "Should have 3 occurrences of 'value' after undo"
    );

    // Verify we can redo (Ctrl+Y)
    harness
        .send_key(KeyCode::Char('y'), KeyModifiers::CONTROL)
        .unwrap();
    harness.render().unwrap();

    let after_redo_content = harness.get_buffer_content().unwrap();
    assert_eq!(
        after_redo_content, renamed_content,
        "Redo should restore the renamed content"
    );
}

/// Test syntax highlighting for multiple languages (functional assertions only)
#[test]
fn test_multi_language_highlighting() {
    let mut harness = EditorTestHarness::with_temp_project(80, 30).unwrap();
    let project_dir = harness.project_dir().unwrap();

    // All supported languages with their test files
    let test_files = [
        (
            "Rust",
            "hello.rs",
            include_str!("../fixtures/syntax_highlighting/hello.rs"),
        ),
        (
            "Python",
            "hello.py",
            include_str!("../fixtures/syntax_highlighting/hello.py"),
        ),
        (
            "JavaScript",
            "hello.js",
            include_str!("../fixtures/syntax_highlighting/hello.js"),
        ),
        (
            "TypeScript",
            "hello.ts",
            include_str!("../fixtures/syntax_highlighting/hello.ts"),
        ),
        (
            "HTML",
            "hello.html",
            include_str!("../fixtures/syntax_highlighting/hello.html"),
        ),
        (
            "CSS",
            "hello.css",
            include_str!("../fixtures/syntax_highlighting/hello.css"),
        ),
        (
            "C",
            "hello.c",
            include_str!("../fixtures/syntax_highlighting/hello.c"),
        ),
        (
            "C++",
            "hello.cpp",
            include_str!("../fixtures/syntax_highlighting/hello.cpp"),
        ),
        (
            "Go",
            "hello.go",
            include_str!("../fixtures/syntax_highlighting/hello.go"),
        ),
        (
            "JSON",
            "hello.json",
            include_str!("../fixtures/syntax_highlighting/hello.json"),
        ),
        (
            "Java",
            "hello.java",
            include_str!("../fixtures/syntax_highlighting/hello.java"),
        ),
        (
            "C#",
            "hello.cs",
            include_str!("../fixtures/syntax_highlighting/hello.cs"),
        ),
        (
            "PHP",
            "hello.php",
            include_str!("../fixtures/syntax_highlighting/hello.php"),
        ),
        (
            "Ruby",
            "hello.rb",
            include_str!("../fixtures/syntax_highlighting/hello.rb"),
        ),
        (
            "Bash",
            "hello.sh",
            include_str!("../fixtures/syntax_highlighting/hello.sh"),
        ),
        (
            "Lua",
            "hello.lua",
            include_str!("../fixtures/syntax_highlighting/hello.lua"),
        ),
    ];

    // Create all test files
    for (_, filename, content) in &test_files {
        fs::write(project_dir.join(filename), content).unwrap();
    }

    // Test each language
    for (lang_name, filename, _) in &test_files {
        harness.open_file(&project_dir.join(filename)).unwrap();
        harness.render().unwrap();

        // Verify multiple colors are present (indicating highlighting is working)
        let buffer = harness.buffer();
        let unique_colors = count_unique_colors(buffer);

        // Note: C# may have fewer colors due to missing HIGHLIGHTS_QUERY in crate 0.23.1
        let min_colors = if *lang_name == "C#" { 1 } else { 3 };

        assert!(
            unique_colors >= min_colors,
            "{} highlighting should use at least {} different colors, found {}",
            lang_name,
            min_colors,
            unique_colors
        );
    }
}

/// Helper to count unique foreground colors in a buffer (for verifying syntax highlighting)
fn count_unique_colors(buffer: &ratatui::buffer::Buffer) -> usize {
    use std::collections::HashSet;
    let mut colors = HashSet::new();

    for cell in buffer.content() {
        colors.insert(cell.fg);
    }

    colors.len()
}
