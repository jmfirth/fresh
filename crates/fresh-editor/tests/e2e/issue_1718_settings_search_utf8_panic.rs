//! Reproduction for issue #1718: Panic when searching "hidden" in Settings —
//! byte-based slicing splits a multi-byte UTF-8 character (`→`).
//!
//! ## Panic site
//!
//! `crates/fresh-editor/src/view/settings/render.rs:2689`:
//!
//! ```ignore
//! let truncated_desc = if desc.len() > area.width as usize - 2 {
//!     format!("  {}...", &desc[..area.width as usize - 5])  // <-- byte slice
//! ```
//!
//! ## Why this panics
//!
//! The `whitespace_show` setting has description:
//!   "Master toggle for whitespace indicator visibility.\n\
//!    When disabled, no whitespace indicators (·, →) are shown regardless\n\
//!    of the per-position settings below.\nDefault: true"
//!
//! `·` (U+00B7) is 2 bytes at offsets 92–93, and `→` (U+2192) is 3 bytes at
//! offsets 96–98.  Any terminal width that maps the item-area width to a value
//! where `area.width - 5` falls inside one of those multi-byte sequences panics.

use crate::common::harness::EditorTestHarness;
use crossterm::event::{KeyCode, KeyModifiers};

/// Searching "hidden" in the Settings dialog must not panic at the UTF-8
/// truncation boundary widths from the original reproducer.
///
/// Before the fix this panics (example) with:
///   byte index 97 is not a char boundary; it is inside '→' (bytes 96..99) …
///
/// Width 146 was the original proven reproducer. Its immediate neighborhood
/// covers the small content-width shift introduced by the desktop frame and
/// both possible scrollbar states.
#[test]
fn settings_search_hidden_does_not_panic_across_widths() {
    // Open one harness into Settings search, then resize through the boundary
    // neighborhood. Re-rendering is the panic site, so a full editor rebuild
    // per width would add no coverage.
    let mut harness = EditorTestHarness::new(143, 40).unwrap();
    harness.open_settings().unwrap();

    // Enter search mode and type the query from the issue report. The
    // `whitespace_show` setting description fuzzy-matches "hidden" and is
    // rendered in the results; the render code then byte-slices the description.
    harness
        .send_key(KeyCode::Char('/'), KeyModifiers::NONE)
        .unwrap();
    for ch in "hidden".chars() {
        harness
            .send_key(KeyCode::Char(ch), KeyModifiers::NONE)
            .unwrap();
    }
    harness.render().unwrap();

    // The original 146-column witness placed the unsafe byte slice inside `→`.
    // Exercise adjacent terminal widths because shell chrome can move the
    // settings item area by a small number of cells.
    for width in 143u16..=150 {
        harness
            .resize(width, 40)
            .unwrap_or_else(|e| panic!("width={width}: resize/render failed: {e}"));
    }
}
