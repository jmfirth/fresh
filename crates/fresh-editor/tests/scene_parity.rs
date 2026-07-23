//! Web/TUI scene parity: one `Editor`, two renderers must agree.
//!
//! The whole non-terminal-UI design rests on a single source of truth — the
//! editor's semantic model — that the web renders as HTML and the terminal
//! renders as cells. This test drives scenarios on the *same* editor the web
//! bridge uses (`webui::build_editor` + `apply_step`) and asserts that the
//! chrome the web scene reports (`scene_value`) also appears in the TUI's cell
//! rendering (`render_tui_cells`). If the two renderers ever diverged on what
//! the chrome *is*, this fails.

use fresh::config::{ExplorerWidth, FileExplorerSide};
use fresh::webui::{apply_step, build_editor, render_tui_cells, scene_value};
use fresh_core::api::{PluginCommand, WidgetSpec};
use ratatui::layout::Rect;
use serde_json::{json, Value};
use std::path::PathBuf;

const COLS: u16 = 140;
const ROWS: u16 = 44;

fn manifest_file(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// Drain async work (plugin load, menu build, dir scans) by ticking.
fn settle(ed: &mut fresh::app::Editor) {
    for _ in 0..12 {
        apply_step(ed, &json!({}));
    }
}

fn first_item_label(menu: &Value) -> Option<String> {
    menu["items"].as_array()?.iter().find_map(|it| {
        if it.get("kind").and_then(|k| k.as_str()) == Some("action") {
            it.get("label").and_then(|l| l.as_str()).map(str::to_string)
        } else {
            None
        }
    })
}

fn configure_shell(
    ed: &mut fresh::app::Editor,
    side: FileExplorerSide,
    menu_bar_visible: bool,
    status_bar_visible: bool,
) {
    let window = ed.active_window_mut();
    window.menu_bar_visible = menu_bar_visible;
    window.status_bar_visible = status_bar_visible;
    window.file_explorer_side = side;
    // Fixed columns make the geometry proof independent of a workspace's
    // persisted percentage preference.
    window.file_explorer_width = ExplorerWidth::Columns(24);
}

fn open_explorer(ed: &mut fresh::app::Editor) {
    if !ed.active_window().file_explorer_visible {
        ed.toggle_file_explorer();
    }
    // Directory materialization is asynchronous. Wait on the semantic state
    // the renderer needs instead of guessing a delay; nextest owns the outer
    // timeout if that state can never arrive.
    while ed.file_explorer().is_none() {
        apply_step(ed, &json!({}));
        std::thread::yield_now();
    }
}

fn assert_rect(value: &Value, x: u16, y: u16, w: u16, h: u16) {
    assert_eq!(value, &json!({ "x": x, "y": y, "w": w, "h": h }));
}

fn mount_left_dock(ed: &mut fresh::app::Editor) {
    ed.handle_plugin_command(PluginCommand::MountFloatingWidget {
        plugin: "scene-parity".to_string(),
        panel_id: 70,
        spec: WidgetSpec::Spacer {
            cols: 1,
            flex: false,
            key: None,
        },
        width_pct: 25,
        height_pct: 100,
        as_dock: true,
        focus_marker: false,
        title: None,
        closable: false,
    })
    .expect("mount left dock");
}

#[test]
fn web_scene_and_tui_cells_agree() {
    let mut ed =
        build_editor(COLS, ROWS, &[manifest_file("src/view/scene.rs")]).expect("build editor");
    settle(&mut ed);

    // ── tab parity: the opened file's tab label is in the scene AND the cells ──
    {
        let scene = scene_value(&mut ed, COLS, ROWS);
        let cells = render_tui_cells(&mut ed, COLS, ROWS);
        // Tabs live per-pane (`regions.panes[].tabs`), not at `regions.tabBar`.
        let label = scene["regions"]["panes"]
            .as_array()
            .and_then(|panes| {
                panes
                    .iter()
                    .flat_map(|p| p["tabs"].as_array().into_iter().flatten())
                    .find_map(|x| x["label"].as_str())
            })
            .map(str::to_string)
            .expect("the opened file's tab must appear in the web scene");
        // The tab label is the filename the TUI draws, not the workspace-relative
        // path (regression for the web tab showing e.g. `src/view/scene.rs`).
        assert_eq!(
            label, "scene.rs",
            "web tab label must be the bare filename, matching the TUI"
        );
        assert!(
            cells.contains(&label),
            "tab '{label}' in the web scene must also appear in the TUI cells\n{cells}"
        );
    }

    // ── status-bar parity: a stable segment (language for a .rs file) agrees ──
    {
        let scene = scene_value(&mut ed, COLS, ROWS);
        let cells = render_tui_cells(&mut ed, COLS, ROWS);
        let segs = scene["regions"]["statusbar"]["segments"]
            .as_array()
            .expect("status segments in scene");
        // The language segment ("Rust") is deterministic for scene.rs and shows
        // in both renderers.
        let has_rust_seg = segs.iter().any(|s| s["text"].as_str() == Some("Rust"));
        assert!(
            has_rust_seg,
            "scene status bar should report the Rust language segment"
        );
        assert!(
            cells.contains("Rust"),
            "the status language the scene reports must also be in the TUI cells\n{cells}"
        );
    }

    // ── menu parity: open the File menu; bar label + a dropdown item agree ──
    {
        apply_step(&mut ed, &json!({"key": "f", "alt": true}));
        let scene = scene_value(&mut ed, COLS, ROWS);
        let cells = render_tui_cells(&mut ed, COLS, ROWS);

        let menus = scene["regions"]["menus"]
            .as_array()
            .expect("menus in scene");
        let file = menus
            .iter()
            .find(|m| m["label"].as_str() == Some("File"))
            .expect("File menu in the scene");
        assert!(
            cells.contains("File"),
            "menu bar 'File' must be in the TUI cells"
        );

        assert!(
            !scene["regions"]["menuOpen"].is_null(),
            "the scene must report a menu open after Alt+F"
        );
        let item = first_item_label(file).expect("File menu has an action item");
        assert!(
            cells.contains(&item),
            "open-dropdown item '{item}' from the scene must appear in the TUI cells\n{cells}"
        );

        apply_step(&mut ed, &json!({"key": "Escape"}));
    }

    // ── file-explorer parity: the sidebar tree's rows agree ──
    {
        apply_step(&mut ed, &json!({"action": "toggle_file_explorer"}));
        settle(&mut ed); // async directory scan
        let scene = scene_value(&mut ed, COLS, ROWS);
        let cells = render_tui_cells(&mut ed, COLS, ROWS);
        if let Some(rows) = scene["regions"]["fileExplorer"]["rows"].as_array() {
            let names: Vec<String> = rows
                .iter()
                .filter_map(|r| r["name"].as_str())
                .map(str::to_string)
                .collect();
            if !names.is_empty() {
                // The scene reports untruncated names; the TUI truncates each to
                // the sidebar width and which row sorts first is filesystem-
                // dependent across platforms. So assert agreement on *some* row
                // (case-insensitively) rather than the first row verbatim — the
                // strict-first-row form was flaky on macOS, where the root folder
                // ("fresh-editor") led and didn't appear literally in the cells.
                let cells_lc = cells.to_lowercase();
                assert!(
                    names.iter().any(|n| cells_lc.contains(&n.to_lowercase())),
                    "at least one file-explorer row from the scene must appear in \
                     the TUI cells; rows={names:?}\n{cells}"
                );
            }
        }
        apply_step(&mut ed, &json!({"action": "toggle_file_explorer"}));
    }

    // ── settings parity: the category tree agrees ──
    {
        apply_step(&mut ed, &json!({"action": "open_settings"}));
        let scene = scene_value(&mut ed, COLS, ROWS);
        let cells = render_tui_cells(&mut ed, COLS, ROWS);
        let cats = scene["regions"]["settings"]["categories"]
            .as_array()
            .expect("settings categories in scene");
        assert!(!cats.is_empty(), "settings should report categories");
        let cat = cats[0]["name"].as_str().expect("category name");
        assert!(
            cells.contains(cat),
            "settings category '{cat}' from the scene must appear in the TUI cells\n{cells}"
        );
        apply_step(&mut ed, &json!({"key": "Escape"}));
    }
}

#[test]
fn web_scene_uses_the_last_rendered_shell_geometry() {
    let file = manifest_file("src/view/scene.rs");
    let mut ed = build_editor(120, 35, &[file.clone()]).expect("build editor");
    configure_shell(&mut ed, FileExplorerSide::Left, true, true);
    open_explorer(&mut ed);

    // 120x35: exact menu, sidebar, workbench, and status rectangles agree
    // between the semantic browser scene and the cached frame the Ratatui
    // renderer just painted.
    let scene = scene_value(&mut ed, 120, 35);
    let shell = ed.shell_layout_for_tests().expect("rendered shell layout");
    assert_eq!(shell.frame, Rect::new(0, 0, 120, 35));
    assert_eq!(shell.menu_bar, Some(Rect::new(0, 0, 120, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(0, 1, 24, 33)));
    assert_eq!(shell.workbench, Rect::new(24, 1, 96, 33));
    assert_eq!(shell.status_bar, Some(Rect::new(0, 34, 120, 1)));
    assert_rect(&scene["regions"]["menubar"], 0, 0, 120, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 0, 1, 24, 33);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 0, 34, 120, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 24, 1, 96, 1);

    // 80x24 with a right explorer: scene rectangles must reflect the new
    // rendered frame, not a prior 120x35 cache or a content-area heuristic.
    configure_shell(&mut ed, FileExplorerSide::Right, true, true);
    let scene = scene_value(&mut ed, 80, 24);
    let shell = ed.shell_layout_for_tests().expect("resized shell layout");
    assert_eq!(shell.menu_bar, Some(Rect::new(0, 0, 80, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(56, 1, 24, 22)));
    assert_eq!(shell.workbench, Rect::new(0, 1, 56, 22));
    assert_eq!(shell.status_bar, Some(Rect::new(0, 23, 80, 1)));
    assert_rect(&scene["regions"]["menubar"], 0, 0, 80, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 56, 1, 24, 22);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 0, 23, 80, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 0, 1, 56, 1);

    // Hidden chrome must remove its semantic rects, rather than exporting the
    // previous rendered status/menu rows. The sidebar remains authoritative.
    configure_shell(&mut ed, FileExplorerSide::Right, false, false);
    let scene = scene_value(&mut ed, 80, 24);
    let shell = ed
        .shell_layout_for_tests()
        .expect("hidden-chrome shell layout");
    assert_eq!(shell.menu_bar, None);
    assert_eq!(shell.status_bar, None);
    assert_eq!(shell.file_explorer, Some(Rect::new(56, 0, 24, 24)));
    assert_eq!(shell.workbench, Rect::new(0, 0, 56, 24));
    assert!(scene["regions"]["menubar"].is_null());
    assert!(scene["regions"]["statusbar"].is_null());
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 56, 0, 24, 24);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 0, 0, 56, 1);

    // A 3x2 frame has no paintable main area. The shell still computes safely,
    // but the semantic scene must not export zero-area sidebar targets.
    configure_shell(&mut ed, FileExplorerSide::Left, true, true);
    let scene = scene_value(&mut ed, 3, 2);
    let shell = ed
        .shell_layout_for_tests()
        .expect("constrained shell layout");
    assert_eq!(shell.menu_bar, Some(Rect::new(0, 0, 3, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(0, 1, 3, 0)));
    assert_eq!(shell.workbench, Rect::new(3, 1, 0, 0));
    assert_eq!(shell.status_bar, Some(Rect::new(0, 1, 3, 1)));
    assert_rect(&scene["regions"]["menubar"], 0, 0, 3, 1);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 0, 1, 3, 1);
    assert!(scene["regions"]["fileExplorer"].is_null());

    // Zero-sized frames are valid Ratatui inputs. They publish no semantic
    // chrome, never stale geometry from the preceding constrained frame.
    let scene = scene_value(&mut ed, 0, 0);
    let shell = ed
        .shell_layout_for_tests()
        .expect("zero-sized shell layout");
    assert_eq!(shell.frame, Rect::new(0, 0, 0, 0));
    assert_eq!(shell.workbench, Rect::new(0, 0, 0, 0));
    assert!(scene["regions"]["menubar"].is_null());
    assert!(scene["regions"]["statusbar"].is_null());
    assert!(scene["regions"]["fileExplorer"].is_null());
}

#[test]
fn docked_web_scene_offsets_each_shell_region_once() {
    let file = manifest_file("src/view/scene.rs");
    let mut ed = build_editor(120, 35, &[file]).expect("build editor");
    configure_shell(&mut ed, FileExplorerSide::Left, true, true);
    open_explorer(&mut ed);
    mount_left_dock(&mut ed);

    let scene = scene_value(&mut ed, 120, 35);
    let shell = ed.shell_layout_for_tests().expect("docked shell layout");

    // The plugin dock claims the first 32 columns. Every browser-native
    // shell region begins in the remaining shell, while the workbench begins
    // after the explorer. Before #70YY this would have emitted a full-width
    // menu at x=0 reconstructed from editor_content_area.
    assert_eq!(shell.dock, Some(Rect::new(0, 0, 32, 35)));
    assert_eq!(shell.menu_bar, Some(Rect::new(32, 0, 88, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(32, 1, 24, 33)));
    assert_eq!(shell.workbench, Rect::new(56, 1, 64, 33));
    assert_eq!(shell.status_bar, Some(Rect::new(32, 34, 88, 1)));

    assert_rect(&scene["regions"]["menubar"], 32, 0, 88, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 32, 1, 24, 33);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 32, 34, 88, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 56, 1, 64, 1);
    let widgets = scene["regions"]["widgets"]
        .as_array()
        .expect("widget surface array");
    assert!(
        widgets.iter().any(|w| {
            // The native widget occupies the 31-cell content region. Its
            // right-hand divider is the final cell in the 32-cell shell dock.
            w["kind"] == "dock" && w["rect"] == json!({ "x": 0, "y": 0, "w": 31, "h": 35 })
        }),
        "dock widget was not projected: {widgets:#?}"
    );
}
