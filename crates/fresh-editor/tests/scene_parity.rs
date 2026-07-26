//! Web/TUI scene parity: one `Editor`, two renderers must agree.
//!
//! The whole non-terminal-UI design rests on a single source of truth — the
//! editor's semantic model — that the web renders as HTML and the terminal
//! renders as cells. This test drives scenarios on the *same* editor the web
//! bridge uses (`webui::build_editor` + `apply_step`) and asserts that the
//! chrome the web scene reports (`scene_value`) also appears in the TUI's cell
//! rendering (`render_tui_cells`). If the two renderers ever diverged on what
//! the chrome *is*, this fails.

use fresh::config::{ExplorerWidth, FileExplorerSide, StatusBarElement};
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
fn transient_surface_scene_uses_the_painted_native_geometry() {
    let cols = 120;
    let rows = 35;
    let mut ed =
        build_editor(cols, rows, &[manifest_file("src/view/scene.rs")]).expect("build editor");
    settle(&mut ed);

    // Open File is a centered desktop picker. The bridge ships the same outer
    // cells and input/list rects that native paint and hit testing cached.
    apply_step(&mut ed, &json!({"action": "open"}));
    settle(&mut ed);
    let scene = scene_value(&mut ed, cols, rows);
    let palette = &scene["regions"]["palette"];
    assert_eq!(palette["overlay"], true);
    assert_eq!(palette["outerRect"], palette["browserRect"]);
    let outer = &palette["outerRect"];
    let input = &palette["inputRect"];
    let list = &palette["listRect"];
    let inside = |child: &Value| {
        child["x"].as_u64().unwrap() >= outer["x"].as_u64().unwrap()
            && child["y"].as_u64().unwrap() >= outer["y"].as_u64().unwrap()
            && child["x"].as_u64().unwrap() + child["w"].as_u64().unwrap()
                <= outer["x"].as_u64().unwrap() + outer["w"].as_u64().unwrap()
            && child["y"].as_u64().unwrap() + child["h"].as_u64().unwrap()
                <= outer["y"].as_u64().unwrap() + outer["h"].as_u64().unwrap()
    };
    assert!(inside(input));
    assert!(inside(list));
    assert!(render_tui_cells(&mut ed, cols, rows).contains("Open file:"));
    apply_step(&mut ed, &json!({"key": "Escape"}));

    // Explorer context menus export the clamped painted box and one exact
    // action rect per row; the browser does not reconstruct width or offsets.
    open_explorer(&mut ed);
    let scene = scene_value(&mut ed, cols, rows);
    let explorer = &scene["regions"]["fileExplorer"]["rect"];
    let explorer_x = explorer["x"].as_u64().unwrap();
    let explorer_y = explorer["y"].as_u64().unwrap();
    let chrome_height = u64::from(
        ed.shell_layout_for_tests()
            .expect("painted shell layout")
            .desktop_chrome_height,
    );
    apply_step(
        &mut ed,
        &json!({
            "kind": "down",
            "button": "right",
            "col": explorer_x + 1,
            "row": explorer_y + chrome_height
        }),
    );
    let scene = scene_value(&mut ed, cols, rows);
    let menu = &scene["regions"]["contextMenu"];
    let menu_rect = &menu["rect"];
    let items = menu["items"].as_array().expect("context menu items");
    assert!(!items.is_empty());
    for (index, item) in items.iter().enumerate() {
        assert_eq!(item["selected"], index == 0);
        assert_eq!(
            item["rect"]["x"].as_u64().unwrap(),
            menu_rect["x"].as_u64().unwrap() + 1
        );
        assert_eq!(
            item["rect"]["y"].as_u64().unwrap(),
            menu_rect["y"].as_u64().unwrap() + 1 + index as u64
        );
        assert_eq!(
            item["rect"]["w"].as_u64().unwrap(),
            menu_rect["w"].as_u64().unwrap() - 2
        );
        assert_eq!(item["rect"]["h"].as_u64().unwrap(), 1);
    }
}

#[test]
fn web_status_semantics_and_clicks_stay_inside_bar_with_oversized_right_survivor() {
    let cols = 30;
    let rows = 8;
    let mut ed =
        build_editor(cols, rows, &[manifest_file("src/view/scene.rs")]).expect("build editor");
    let mut config = ed.config().clone();
    config.editor.status_bar.left = vec![StatusBarElement::RemoteIndicator];
    config.editor.status_bar.right = vec![StatusBarElement::Messages];
    config.editor.status_bar.separator = " | ".to_string();
    ed.set_config(config);
    ed.set_status_message("oversized-right-status-message".repeat(8));

    let scene = scene_value(&mut ed, cols, rows);
    let bar = &scene["regions"]["statusbar"];
    let bar_x = bar["rect"]["x"].as_u64().unwrap() as u16;
    let bar_w = bar["rect"]["w"].as_u64().unwrap() as u16;
    let bar_right = bar_x + bar_w;
    let (area, clickables, segments) = ed.status_bar_geometry_for_tests();
    assert_eq!(area, Some((rows - 1, bar_x, bar_w)));
    assert!(segments.iter().any(|segment| segment.side == "left"));
    assert!(segments.iter().any(|segment| segment.side == "right"));
    assert!(
        segments
            .iter()
            .all(|segment| segment.x.saturating_add(segment.w) <= bar_right),
        "web status segments must stay within the rendered bar: {segments:?}"
    );
    assert!(
        clickables
            .iter()
            .all(|(_, row, start, end)| *row == rows - 1 && *start >= bar_x && *end <= bar_right),
        "status click targets must stay within the rendered bar: {clickables:?}"
    );
}

#[test]
fn web_scene_keeps_explorer_loading_and_error_sidebar() {
    let mut ed = build_editor(80, 24, &[manifest_file("src/view/scene.rs")]).expect("build editor");
    configure_shell(&mut ed, FileExplorerSide::Left, true, true);
    {
        let window = ed.active_window_mut();
        window.file_explorer_visible = true;
        window.file_explorer = None;
        window.file_explorer_sync_in_progress = true;
        window.file_explorer_init_error = None;
    }
    let loading = scene_value(&mut ed, 80, 24);
    assert_eq!(loading["regions"]["fileExplorer"]["state"], "loading");
    assert_rect(&loading["regions"]["fileExplorer"]["rect"], 1, 1, 24, 21);

    {
        let window = ed.active_window_mut();
        window.file_explorer_sync_in_progress = false;
        window.file_explorer_init_error = Some("remote directory unavailable".to_string());
    }
    let failed = scene_value(&mut ed, 80, 24);
    assert_eq!(failed["regions"]["fileExplorer"]["state"], "error");
    assert!(failed["regions"]["fileExplorer"]["message"]
        .as_str()
        .unwrap()
        .contains("remote directory unavailable"));
    assert_rect(&failed["regions"]["fileExplorer"]["rect"], 1, 1, 24, 21);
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
    assert_eq!(shell.menu_bar, Some(Rect::new(1, 0, 118, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(1, 1, 24, 32)));
    assert_eq!(shell.workbench, Rect::new(25, 1, 94, 32));
    assert_eq!(shell.status_bar, Some(Rect::new(1, 34, 118, 1)));
    assert_rect(&scene["regions"]["menubar"], 1, 0, 118, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 1, 1, 24, 32);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 1, 34, 118, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 25, 1, 94, 3);

    // 80x24 with a right explorer: scene rectangles must reflect the new
    // rendered frame, not a prior 120x35 cache or a content-area heuristic.
    configure_shell(&mut ed, FileExplorerSide::Right, true, true);
    let scene = scene_value(&mut ed, 80, 24);
    let shell = ed.shell_layout_for_tests().expect("resized shell layout");
    assert_eq!(shell.menu_bar, Some(Rect::new(1, 0, 78, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(55, 1, 24, 21)));
    assert_eq!(shell.workbench, Rect::new(1, 1, 54, 21));
    assert_eq!(shell.status_bar, Some(Rect::new(1, 23, 78, 1)));
    assert_rect(&scene["regions"]["menubar"], 1, 0, 78, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 55, 1, 24, 21);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 1, 23, 78, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 1, 1, 54, 1);

    // Hiding optional menu chrome must not remove the desktop's persistent
    // status anchor. The sidebar remains authoritative.
    configure_shell(&mut ed, FileExplorerSide::Right, false, false);
    let scene = scene_value(&mut ed, 80, 24);
    let shell = ed
        .shell_layout_for_tests()
        .expect("hidden-chrome shell layout");
    assert_eq!(shell.menu_bar, None);
    assert_eq!(shell.status_bar, Some(Rect::new(1, 23, 78, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(55, 0, 24, 22)));
    assert_eq!(shell.workbench, Rect::new(1, 0, 54, 22));
    assert!(scene["regions"]["menubar"].is_null());
    assert_rect(&scene["regions"]["statusbar"]["rect"], 1, 23, 78, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 55, 0, 24, 22);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 1, 0, 54, 1);

    // A 3x2 frame has no paintable main area. The shell still computes safely,
    // but the semantic scene must not export zero-area sidebar targets.
    configure_shell(&mut ed, FileExplorerSide::Left, true, true);
    let scene = scene_value(&mut ed, 3, 2);
    let shell = ed
        .shell_layout_for_tests()
        .expect("constrained shell layout");
    assert_eq!(shell.menu_bar, Some(Rect::new(1, 0, 1, 1)));
    assert_eq!(shell.file_explorer, None);
    assert_eq!(shell.workbench, Rect::new(1, 1, 1, 0));
    assert_eq!(shell.status_bar, Some(Rect::new(1, 1, 1, 1)));
    assert_rect(&scene["regions"]["menubar"], 1, 0, 1, 1);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 1, 1, 1, 1);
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
fn web_scene_exports_bottom_panel_presentation_and_cached_action_cells() {
    let cols = 120;
    let rows = 35;
    let mut ed =
        build_editor(cols, rows, &[manifest_file("src/view/scene.rs")]).expect("build editor");
    apply_step(&mut ed, &json!({ "action": "open_terminal_in_dock" }));
    let scene = scene_value(&mut ed, cols, rows);
    let Some(panel) = scene["regions"]["panes"].as_array().and_then(|panes| {
        panes
            .iter()
            .find(|pane| pane["tabPresentation"] == "bottomPanel")
    }) else {
        eprintln!("Skipping web bottom-panel action parity: terminal unavailable");
        return;
    };

    assert_eq!(panel["tabFocused"], true);
    assert_eq!(panel["bottomPanelBoundaryFocused"], true);
    let tab_bar = &panel["tabBar"];
    let new_terminal = &panel["bottomPanelActions"]["newTerminal"];
    let collapse = &panel["bottomPanelActions"]["collapse"];
    assert_eq!(new_terminal["w"], 1);
    assert_eq!(collapse["w"], 1);
    assert_eq!(
        new_terminal["x"],
        tab_bar["x"].as_u64().unwrap() + tab_bar["w"].as_u64().unwrap() - 4
    );
    assert_eq!(
        collapse["x"],
        tab_bar["x"].as_u64().unwrap() + tab_bar["w"].as_u64().unwrap() - 2
    );

    // Drive the browser's exact new-terminal cell before collapse. The scene
    // must remain panel-shaped and gain a tab in the existing utility leaf;
    // web must not synthesize a different split or a document-bar new-tab
    // action from pixel position.
    let terminal_id_before_new_terminal = ed.terminal_manager().next_terminal_id().0;
    apply_step(
        &mut ed,
        &json!({
            "kind": "down", "button": "left",
            "col": new_terminal["x"], "row": new_terminal["y"],
        }),
    );
    let after_new_terminal = scene_value(&mut ed, cols, rows);
    let panel_after_new_terminal = after_new_terminal["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .expect("the cached web new-terminal cell keeps the panel rendered");
    assert!(
        ed.terminal_manager().next_terminal_id().0 > terminal_id_before_new_terminal,
        "the cached web new-terminal cell must add one live PTY beneath Terminal mode"
    );
    let session_rail = &panel_after_new_terminal["terminalSessionRail"];
    assert_eq!(session_rail["sessions"].as_array().map(Vec::len), Some(2));
    let active = session_rail["sessions"]
        .as_array()
        .and_then(|sessions| sessions.iter().find(|session| session["active"] == true))
        .expect("scene exports the active nested PTY identity");
    assert_eq!(active["ordinal"], 2);
    let first = &session_rail["sessions"][0];
    apply_step(
        &mut ed,
        &json!({
            "kind": "moved",
            "col": first["rect"]["x"],
            "row": first["rect"]["y"],
        }),
    );
    let hovered_scene = scene_value(&mut ed, cols, rows);
    let hovered_sessions = hovered_scene["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .and_then(|pane| pane["terminalSessionRail"]["sessions"].as_array())
        .expect("scene retains session semantics after native hover routing");
    assert_eq!(hovered_sessions[0]["hovered"], true);
    assert_eq!(
        panel_after_new_terminal["content"]["x"],
        session_rail["rect"]["x"].as_u64().unwrap() + session_rail["rect"]["w"].as_u64().unwrap(),
        "scene content starts after the same inset rail the TUI painted"
    );

    // Exit the selected second PTY. Process-backed terminal identity—not
    // retained metadata/scrollback—must rederive every scene and hit cell.
    let exited_buffer = ed.active_buffer_id();
    let exited_terminal = ed
        .active_window()
        .get_terminal_id(exited_buffer)
        .expect("active second PTY has a process identity");
    ed.active_window_mut().send_terminal_input(b"exit\n");
    for _ in 0..10_000 {
        ed.process_async_messages();
        if ed.active_window().get_terminal_id(exited_buffer).is_none() {
            break;
        }
        std::thread::yield_now();
    }
    assert!(
        ed.active_window().get_terminal_id(exited_buffer).is_none(),
        "semantic terminal-exit wait must observe teardown"
    );
    assert!(ed.terminal_manager().get(exited_terminal).is_none());
    let after_exit = scene_value(&mut ed, cols, rows);
    let panel_after_exit = after_exit["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .expect("surviving PTY keeps the panel rendered");
    assert!(panel_after_exit["terminalSessionRail"].is_null());
    assert_eq!(
        panel_after_exit["content"]["x"], session_rail["rect"]["x"],
        "one survivor reclaims the exact rail inset in the exported scene"
    );
    assert_ne!(ed.active_buffer_id(), exited_buffer);
    let collapse_after_new_terminal = &panel_after_exit["bottomPanelActions"]["collapse"];

    // Drive the browser's exact collapse cell through the shared web mouse
    // bridge. The retained leaf no longer has a painted pane, proving the
    // frontend did not infer a separate web-only collapse policy.
    apply_step(
        &mut ed,
        &json!({
            "kind": "down", "button": "left",
            "col": collapse_after_new_terminal["x"], "row": collapse_after_new_terminal["y"],
        }),
    );
    let collapsed = scene_value(&mut ed, cols, rows);
    assert!(
        collapsed["regions"]["panes"]
            .as_array()
            .is_some_and(|panes| panes
                .iter()
                .all(|pane| pane["tabPresentation"] != "bottomPanel")),
        "the cached web collapse action must remove only rendered panel geometry"
    );
}

#[test]
fn web_scene_utility_target_selection_and_close_use_exported_tab_geometry() {
    let cols = 120;
    let rows = 35;
    let mut ed =
        build_editor(cols, rows, &[manifest_file("src/view/scene.rs")]).expect("build editor");

    for (name, mode, panel_id) in [
        ("*Issues*", "diagnostics-list", "scene-parity-problems"),
        ("*References*", "references-list", "scene-parity-references"),
    ] {
        ed.handle_plugin_command(PluginCommand::CreateVirtualBufferInSplit {
            name: name.into(),
            mode: mode.into(),
            read_only: true,
            entries: Vec::new(),
            ratio: 0.3,
            direction: Some("horizontal".into()),
            panel_id: Some(panel_id.into()),
            show_line_numbers: false,
            show_cursors: false,
            editing_disabled: true,
            line_wrap: Some(false),
            before: false,
            role: Some("utility_dock".into()),
            scrollable: Some(true),
            request_id: None,
        })
        .expect("create utility target");
    }

    let panel = scene_value(&mut ed, cols, rows)["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .cloned()
        .expect("web scene exports the UtilityDock tab geometry");
    let modes = panel["utilityModes"]
        .as_array()
        .expect("panel exposes stable utility modes");
    assert_eq!(modes.len(), 3);
    assert_eq!(modes[0]["label"], "Output");
    assert_eq!(modes[1]["label"], "Issues");
    assert_eq!(modes[2]["label"], "Terminal");

    apply_step(
        &mut ed,
        &json!({
            "kind": "moved",
            "col": modes[1]["rect"]["x"], "row": modes[1]["rect"]["y"],
        }),
    );
    let hovered = scene_value(&mut ed, cols, rows);
    let hovered_modes = hovered["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .and_then(|pane| pane["utilityModes"].as_array())
        .expect("utility-mode hover remains semantic scene state");
    assert_eq!(hovered_modes[0]["hovered"], false);
    assert_eq!(hovered_modes[1]["hovered"], true);
    assert_eq!(hovered_modes[2]["hovered"], false);

    // The browser selects Problems by using the exact semantic rectangle the
    // TUI laid out. No web-only tab model is allowed to change the target.
    apply_step(
        &mut ed,
        &json!({
            "kind": "down", "button": "left",
            "col": modes[1]["rect"]["x"], "row": modes[1]["rect"]["y"],
        }),
    );
    let selected = scene_value(&mut ed, cols, rows);
    let selected_panel = selected["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .expect("utility dock remains rendered after web tab selection");
    let selected_modes = selected_panel["utilityModes"]
        .as_array()
        .expect("utility modes after select");
    assert_eq!(selected_modes[0]["active"], false);
    assert_eq!(selected_modes[1]["active"], true);
    assert!(
        render_tui_cells(&mut ed, cols, rows).contains("Issues"),
        "the TUI must reflect the utility mode selected through shared geometry"
    );

    // Close inactive References through its exported × rectangle. The active
    // Problems target must survive, exercising the shared mouse close route.
    apply_step(
        &mut ed,
        &json!({
            "kind": "down", "button": "left",
            "col": selected_panel["closeUtilityRect"]["x"], "row": selected_panel["closeUtilityRect"]["y"],
        }),
    );
    let closed = scene_value(&mut ed, cols, rows);
    let closed_panel = closed["regions"]["panes"]
        .as_array()
        .and_then(|panes| {
            panes
                .iter()
                .find(|pane| pane["tabPresentation"] == "bottomPanel")
        })
        .expect("closing one utility leaves the dock rendered");
    let closed_modes = closed_panel["utilityModes"]
        .as_array()
        .expect("utility modes after close");
    assert_eq!(closed_modes.len(), 3);
    assert_eq!(closed_modes[0]["active"], true);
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
    assert_eq!(shell.menu_bar, Some(Rect::new(33, 0, 86, 1)));
    assert_eq!(shell.file_explorer, Some(Rect::new(33, 1, 24, 32)));
    assert_eq!(shell.workbench, Rect::new(57, 1, 62, 32));
    assert_eq!(shell.status_bar, Some(Rect::new(33, 34, 86, 1)));

    assert_rect(&scene["regions"]["menubar"], 33, 0, 86, 1);
    assert_rect(&scene["regions"]["fileExplorer"]["rect"], 33, 1, 24, 32);
    assert_rect(&scene["regions"]["statusbar"]["rect"], 33, 34, 86, 1);
    assert_rect(&scene["regions"]["panes"][0]["tabBar"], 57, 1, 62, 3);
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
