---
id: NKV6
title: Map shell composition and define the migration seam
status: complete
priority: P0
complexity: hard
touches:
- plans/tasks/NKV6-map-shell-composition-and-define-the-migration-seam/README.md
opened: 2026-07-23
started: 2026-07-23T01:11:58.628547-04:00
closed: 2026-07-23
active_form: Mapping the shell migration seam
---
Read-only architecture investigation for #CE7T. Trace the live top-level render/composition path, layout geometry ownership, split rendering, config flow, hit-test coupling, recompute/offscreen layout paths, and any web/scene-parity consumers. Identify the smallest durable shell boundary for a hard product fork: one desktop destination, old shell only temporary migration scaffolding, editor behavior reused. Return an evidence-backed map with file/line pointers, risks, rejected seam locations, and a recommended first keystone. Do not edit source. Record the full report in this task README and complete the task. Bail if the investigation requires running destructive or deployment workflows.

## Conclusion

The smallest durable migration seam is a **pure top-level shell geometry model** placed between the terminal frame and the existing split renderer. Fresh already has the right reusable editor-workbench boundary: `SplitRenderer::render_content` accepts one outer rectangle and owns the split tree, per-leaf tab bars, content rectangles, scrollbars, split controls, separators, and the geometry returned for input handling. What Fresh lacks is one authoritative computation of the rectangles around that workbench: dock, menu, explorer, workbench, future bottom panel, status, search options, and prompt.

That computation currently exists as several overlapping approximations. Live rendering is the most complete version, macro replay independently reconstructs it, terminal PTY sizing uses an older fixed-row approximation, and the web scene derives some chrome geometry heuristically from cached results. This is already a correctness problem before the desktop shell changes the composition. The new shell should therefore begin by making outer geometry a named value, not by introducing a renderer trait, a permanent layout-preset hierarchy, or a second top-level render branch.

Recommended boundary:

```text
terminal frame + per-window shell state
                 |
                 v
        compute_shell_layout(...)
                 |
     +-----------+-------------------+
     |           |                   |
 shell chrome  workbench rect    hit/scene cache
                 |
                 v
      existing SplitRenderer
                 |
                 v
       existing editor behavior
```

The model should describe the destination shell. A temporary classic/desktop gate may select old versus new inputs or composition during migration, with an explicit deletion condition, but it should not force a permanent `LayoutPreset` abstraction into every renderer.

## Live composition map

### Top-level frame and layer order

`Editor::render` in `crates/fresh-editor/src/app/render.rs:59` is the actual shell compositor.

- It drains pre-layout plugin commands before calculating geometry (`render.rs:59-68`).
- It removes a global plugin dock from the left side of the full frame using `compute_dock_split` (`render.rs:70-76`, implementation at `render.rs:4314-4358`). The dock is a plugin `PanelSlot::Dock`; it is not the split tree's `UtilityDock` and is not an IDE-style bottom panel.
- It stores the frame dimensions in per-window chrome state (`render.rs:84-89`) and derives prompt/search/suggestion state (`render.rs:115-148`).
- It performs the main vertical partition inline (`render.rs:150-195`): optional menu, main content, optional status, search options, and prompt. Prompt/suggestion/overlay state affects which rows exist.
- It then carves the explorer out of the main-content rectangle and paints it (`render.rs:197-204`, helper at `render.rs:1458-1511`). The remainder becomes `editor_content_area`, the outer rectangle passed to the split renderer.
- Plugin command processing can change prompt state after this first calculation. The renderer therefore duplicates and recomputes the vertical constraints mid-frame (`render.rs:394-472`). It intentionally does not recompute every dependent rectangle in that pass, accepting a one-frame self-correction (`render.rs:413-420`). This is direct evidence that an inexpensive, re-entrant geometry computation is needed.
- `SplitRenderer::render_content` paints the editor workbench and returns split content, tab, scrollbar, control, separator, and view-mapping geometry (`render.rs:534-638`). Those results are copied to the active `WindowLayoutCache` (`render.rs:774-800`).
- Status, search options, and prompt are painted after the split workbench (`render.rs:829-852`). Buffer/global popups follow (`render.rs:870-912`), then modal overlays (`render.rs:918-921`), menus (`render.rs:930-934`), drag/cursor effects, and finally dock/floating/trust surfaces through `render_panels_and_modals` (`render.rs:978-987`, helper at `render.rs:1320-1456`). Trust is deliberately the last full-frame modal.

This ordering includes policy as well as painting. A desktop shell extraction must preserve overlay and modality order; the proposed seam owns rectangles, not the entire render lifecycle.

### Existing geometry state

The current types in `crates/fresh-editor/src/app/types/layout.rs` are useful outputs but are not the missing composition model:

- `ChromeLayout` (`layout.rs:81-139`) holds last-rendered frame/chrome interaction data: popups, suggestions, settings/trust surfaces, status segments, menu layout, dimensions, and theme provenance.
- `StatusBarChrome` (`layout.rs:151-196`) holds status rectangles and semantic/click segments.
- `WindowLayoutCache` (`layout.rs:221-253`) holds the explorer and editor-content rectangles plus split content, scrollbars, separators, tabs, controls, and view-line mappings.

Both caches live per `Window` (`crates/fresh-editor/src/app/window/mod.rs:472-487`, initialized at `window/mod.rs:2036-2037`) and are exposed through active-window accessors (`crates/fresh-editor/src/app/editor_accessors.rs:996-1022`). They mix last-frame output, semantic data, and hit-test caches. They should consume or retain a `ShellLayout`, but should not become the policy API themselves.

`crates/fresh-editor/src/view/ui/layout.rs:1-14` only provides `point_in_rect`; despite its name it is not a layout engine.

## The workbench seam that already exists

`crates/fresh-editor/src/view/ui/split_rendering/mod.rs` is already a good facade around the editor surface:

- `EditorRenderConfig` contains rendering dependencies (`split_rendering/mod.rs:46-104`).
- `SplitRenderer::render_content` accepts an outer `Rect` and returns all rendered/hit-test geometry (`split_rendering/mod.rs:122-205`).
- `SplitRenderer::compute_content_layout` supplies geometry-only view mappings for macro replay (`split_rendering/mod.rs:207-246`).

Within that facade, `split_layout` is a pure per-leaf partition of tabs, content, and scrollbars (`split_rendering/layout.rs:35-105`). The orchestrator gets visible leaves from `SplitManager::get_visible_buffers(area)`, computes and renders each leaf, records content/scrollbar rectangles, and paints separators from the same outer area (`split_rendering/orchestration/mod.rs:152-174`, `:239-310`, `:478-635`). Tab hit geometry comes from `TabsRenderer`; close/maximize controls are then derived from the tab-bar rectangle (`split_rendering/orchestration/mod.rs:720-825`).

The split tree itself computes leaf rectangles and one-cell separators in `crates/fresh-editor/src/view/split.rs` (`SplitNode::get_leaves_with_rects` at `:795-825`, `get_separators_with_ids` at `:876-939`, and `split_rect_ext` at `:1017-1080`). `SplitManager::get_visible_buffers` is the public traversal at `view/split.rs:1487-1502`.

Consequently, the desktop shell does not need a second split implementation. It should compute a workbench rectangle and continue passing it into this facade. The offscreen session preview proves this boundary is independently useful: `render_session_preview_into_rect` renders a split tree into an arbitrary preview rectangle (`app/render.rs:2557-2750`) and resizes preview terminals from the returned content rectangles (`render.rs:2685-2749`). It must remain a direct split-renderer consumer, not be wrapped in full application chrome.

`SplitRole::UtilityDock` (`view/split.rs:66-129`) is a special leaf inside the split tree. It should not be silently equated with the proposed IDE-style bottom panel. The roadmap must first decide whether that panel is persistent shell space, a revealable workbench region, or only a presentation policy for utility splits. Existing buffer and terminal behavior can be reused whichever composition wins.

## Input geometry coupling

Mouse handling consumes the cached geometry from the rendered frame, which is the correct general direction, but some component internals still duplicate painting assumptions.

`compute_hover_target` checks overlays first and permanent chrome second (`crates/fresh-editor/src/app/mouse_input.rs:1005-1009`). Permanent chrome hit testing then reads `ChromeLayout` and `WindowLayoutCache` (`mouse_input.rs:1071-1279`): cached separator rectangles, `TabLayout::hit_test`, split controls, scrollbars, status segments, and search options. Main click dispatch follows the same priority ordering before falling through to cached split-content rectangles (`mouse_input.rs:1654-1834`). Buffer-position conversion in `crates/fresh-editor/src/app/click_geometry.rs:1-226` correctly consumes a content rectangle and cached view-line mappings; it can remain downstream of shell and split geometry.

The explorer is the notable weak point. `mouse_input.rs:1092-1107` and `:1181-1189` re-derive its close button, content offset, and border from the outer rectangle. `FileExplorerRenderer` independently derives the same close button and content dimensions while painting (`crates/fresh-editor/src/view/ui/file_explorer.rs:106-124`, `:187-218`, `:257-258`, `:313-365`). Once explorer chrome changes, a follow-up should introduce a semantic `FileExplorerLayout` returned by the renderer or computed from the shell/component geometry. The first keystone need not refactor every component, but it must not add another duplicate.

## Other layout computations that have drifted

### Relayout and integrated terminals

`Editor::resize` funnels through `relayout` (`crates/fresh-editor/src/app/lifecycle.rs:330-368`), but that path only determines dock columns and calls `Window::apply_layout`. `Window::apply_layout` resizes viewports and visible terminal PTYs (`lifecycle.rs:457-501`). The PTY size is derived by `Window::editor_content_area` in `crates/fresh-editor/src/app/terminal.rs:1668-1696`, whose comment says it mirrors rendering but currently assumes a fixed menu row and status row (`y = 1`, height minus two). It does not model hidden bars, prompt/search/suggestion rows, or future panel space.

`resize_visible_terminals` then uses additional hard-coded deductions for tab/chrome space (`terminal.rs:1698-1727`). Thus the actual terminal grid can diverge from the rendered split content. Sharing shell geometry will fix the outer rectangle; terminal resizing should ultimately consume the actual split content rectangles as well, including optional tabs and scrollbars.

`Window::effective_tabs_width` duplicates dock/explorer width arithmetic for another caller (`window/mod.rs:2278-2293`). It should also derive from the computed workbench geometry.

### Macro replay

`Editor::recompute_layout` exists so macro actions can refresh mappings between actions (`app/render.rs:4122-4223`, caller in `crates/fresh-editor/src/app/macro_actions.rs:103-141`). It reconstructs shell constraints independently, omits the plugin dock, differs in prompt/search behavior, and assumes a left explorer. It then asks `SplitRenderer::compute_content_layout` for view mappings. This path should use the same `ShellLayout` computation as live rendering and continue using the split renderer only for internal workbench geometry.

### Web scene and GUI consumers

The semantic scene is intentionally built from rendered caches. `crates/fresh-editor/src/view/scene.rs` reads cached menu, tab, status, and explorer geometry (`scene.rs:185-261`, `:386-456`, `:725-759`). The web backend runs the real `Editor::render` with `suppress_chrome_cells = true`, so layout and semantic state are still produced while web-native chrome replaces terminal cells (`crates/fresh-editor/src/webui/mod.rs:160-200`, `:1380-1393`).

`scene_json` then reads `active_layout.editor_content_area`, split areas, tabs, scrollbars, separators, explorer, and status (`webui/mod.rs:1492-1679`). However, it heuristically reconstructs a menubar rectangle from `content.y` and full width (`webui/mod.rs:1512-1520`) rather than consuming the render's menu rectangle. That will fail as soon as the desktop shell changes top-level composition and may already disagree with the full-height left plugin dock. The web scene should consume the same named shell rectangles directly.

Browser renderers and mouse forwarding rely on those rectangles (`web-ui/js/30-render.js`, `web-ui/js/45-tabs.js`, `web-ui/js/55-status.js`, and `web-ui/js/70-panels.js`). The existing parity test is `crates/fresh-editor/tests/scene_parity.rs`; it validates semantic content more strongly than exact outer geometry, so the shell work should add rectangle/parity assertions. Native GUI code directly calls `Editor::render` (`crates/fresh-editor/src/gui/mod.rs:178-223`) and therefore shares the terminal-cell path.

## Configuration flow

Presentation toggles live in `EditorConfig` (`crates/fresh-editor/src/config.rs:1041` onward): menu at `:1125-1131`, tabs at `:1157-1163`, status at `:1165-1177`, prompt at `:1179-1187`, and explorer side/width at `:1909-1957`. `PartialConfig` mirrors and resolves them (`crates/fresh-editor/src/partial_config.rs`, including the bar fields near `:207-214` and explorer fields near `:379`). Per-window runtime state shadows these values in `app/window/mod.rs` (explorer fields near `:566-569`; bar visibility near `:864-868`) and is initialized from config (`:2050-2051`, `:2117-2121`).

Settings actions update active-window presentation fields after replacing the config (`crates/fresh-editor/src/app/settings_actions.rs:186-195`); plugin settings have a similar partial synchronization path (`crates/fresh-editor/src/app/editor_init.rs:1763-1795`). The shell input should therefore be derived from effective per-window/runtime state, not read directly from static config.

For this hard product fork, do not create a permanent public `layout = "classic" | "desktop"` taxonomy as the architecture's root. If a temporary migration gate is useful, make its sunset explicit and keep it at composition selection. The durable API is the shell's named geometry and state, not polymorphism whose only purpose is preserving the old product indefinitely.

## Recommended first keystone

Before visible desktop-shell work, extract the current outer-frame behavior into a pure and cheap computation, for example in `crates/fresh-editor/src/view/ui/shell_layout.rs`:

```rust
struct ShellLayoutInputs {
    frame: Rect,
    dock: EffectiveDock,
    explorer: EffectiveExplorer,
    menu_visible: bool,
    status_visible: bool,
    search_options_visible: bool,
    prompt: PromptPresentation,
    // bottom_panel is added when its product behavior is specified.
}

struct ShellLayout {
    frame: Rect,
    dock: Option<Rect>,
    shell: Rect,
    menu_bar: Option<Rect>,
    main: Rect,
    file_explorer: Option<Rect>,
    workbench: Rect,
    bottom_panel: Option<Rect>,
    status_bar: Option<Rect>,
    search_options: Option<Rect>,
    prompt: Option<Rect>,
}
```

Names are illustrative; the important property is a pure `compute_shell_layout(inputs) -> ShellLayout` with saturating behavior for constrained terminals. The implementation should initially preserve current visuals. Then:

1. Make live `Editor::render` and its mid-frame recomputation consume it.
2. Retain the complete value per window or copy its named rectangles into the caches atomically after the frame is laid out.
3. Make `recompute_layout`, relayout/PTY sizing, and width calculations consume the same geometry rather than reconstructing it.
4. Export its named chrome rectangles to the semantic web scene instead of deriving them heuristically.
5. Add pure fixed-size geometry tests, including narrow terminals and left/right explorer cases, plus scene-parity assertions.

If this is too large for one reviewable change, split it into two adjacent tasks: first introduce the pure model and route live render plus macro recomputation; immediately follow with relayout/terminal/web consumers. Do not begin panel rearrangement until all outer-geometry consumers have one source of truth, or the desktop shell will institutionalize the drift it is meant to remove.

The first visible vertical slice can then add the desktop top/sidebar/status composition around the unchanged workbench. Bottom-panel behavior should be specified before adding its rectangle to production state, because shell-owned panel space and an ordinary utility split have different focus, resize, persistence, and terminal-sizing semantics.

## Rejected seam locations

- **Inside `SplitRenderer`:** too deep. It already has a clean arbitrary-rectangle contract and is reused by session preview. Putting global chrome there would couple editor content to one shell.
- **A second `Editor::render` branch or `ShellRenderer` trait:** too broad. It would duplicate command draining, overlays, modal ordering, terminal overlays, and semantic export, while encoding permanent coexistence for a temporary migration.
- **`ChromeLayout` or `WindowLayoutCache` as the policy object:** these are mutable last-frame output caches mixing hit testing and semantics. They should store results, not decide composition.
- **Config as the seam:** config selects state but cannot keep render, macro, PTY, hit-test, and web geometry consistent. A preset enum would name the problem without solving it.
- **Theme/style abstractions:** the change is structural composition and interaction geometry, not primarily colors and glyphs.
- **Individual menu/tab/explorer/status renderers:** they should continue painting rectangles supplied by composition. Component-local layout values may be added for their own hit targets, but none owns the application frame.
- **`SplitRole::UtilityDock` as the bottom panel by default:** it is an editor-tree leaf today. Treating it as shell chrome before deciding panel behavior would blur ownership and make persistence/focus/resize policy accidental.

## Risks and roadmap implications

- Prompt/plugin state can change during a frame. The computation must be re-entrant and cheap, and the cache should be published as one coherent result rather than partially mutated.
- Dock state is editor/plugin-owned while most shell state is per-window. Inputs must make that distinction explicit without globalizing window geometry.
- Mouse input intentionally targets the last rendered frame. Do not recompute a newer layout during input dispatch; cache the rendered result atomically.
- Narrow terminals, Unicode-width behavior, and zero-sized rectangles need explicit pure-geometry tests. Use saturating arithmetic and avoid assuming every chrome row can exist.
- Sharing the outer workbench rectangle is necessary but not sufficient for PTY correctness; terminal resizing should later use actual split content rectangles rather than hard-coded tab/scrollbar deductions.
- Explorer paint and hit testing duplicate inner geometry and should be unified before major explorer chrome changes.
- Web-native chrome is a first-class consumer of shell geometry. Any shell task that only validates Ratatui cells is incomplete.
- Old visibility toggles and their tests are useful migration scaffolding, but the roadmap should name their retirement or reinterpretation so the new shell does not inherit an accidental permanent matrix.

No source files were changed and no builds or deployment workflows were run for this investigation.
