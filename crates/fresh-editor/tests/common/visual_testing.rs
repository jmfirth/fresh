// Visual regression testing utilities

use ratatui::buffer::Buffer;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const VISUAL_REGRESSION_SCREENSHOTS_DIR: &str = "docs/visual-regression/screenshots";
const VISUAL_REGRESSION_TESTS_DIR: &str = "docs/visual-regression/tests";

/// Metadata for a single step in a visual test flow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepMetadata {
    pub step_num: usize,
    pub name: String,
    pub description: String,
    pub image_filename: String,
}

/// Metadata for an entire test flow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowMetadata {
    pub flow_name: String,
    pub category: String,
    pub description: String,
    pub steps: Vec<StepMetadata>,
}

/// Required provenance for an auditable visual review pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewContext {
    pub before_commit: String,
    pub after_commit: String,
    pub cell_grid: String,
    pub scene: String,
    pub focus_owner: String,
    pub references: Vec<String>,
    pub constitution_clauses: Vec<String>,
}

impl ReviewContext {
    /// Validate that the review pack has enough provenance to be reproduced.
    pub fn validate(&self) -> Result<(), ReviewContextError> {
        validate_nonempty("before_commit", &self.before_commit)?;
        validate_nonempty("after_commit", &self.after_commit)?;
        validate_nonempty("cell_grid", &self.cell_grid)?;
        validate_nonempty("scene", &self.scene)?;
        validate_nonempty("focus_owner", &self.focus_owner)?;
        validate_nonempty_list("references", &self.references)?;
        validate_nonempty_list("constitution_clauses", &self.constitution_clauses)?;
        Ok(())
    }
}

/// A required review-context value was empty or contained only whitespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewContextError {
    EmptyField(&'static str),
    EmptyList(&'static str),
    EmptyListEntry { field: &'static str, index: usize },
}

impl std::fmt::Display for ReviewContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "review context field `{field}` is empty"),
            Self::EmptyList(field) => write!(f, "review context list `{field}` is empty"),
            Self::EmptyListEntry { field, index } => {
                write!(f, "review context list `{field}` entry {index} is empty")
            }
        }
    }
}

impl std::error::Error for ReviewContextError {}

fn validate_nonempty(field: &'static str, value: &str) -> Result<(), ReviewContextError> {
    if value.trim().is_empty() {
        Err(ReviewContextError::EmptyField(field))
    } else {
        Ok(())
    }
}

fn validate_nonempty_list(
    field: &'static str,
    values: &[String],
) -> Result<(), ReviewContextError> {
    if values.is_empty() {
        return Err(ReviewContextError::EmptyList(field));
    }

    values.iter().enumerate().try_for_each(|(index, value)| {
        if value.trim().is_empty() {
            Err(ReviewContextError::EmptyListEntry { field, index })
        } else {
            Ok(())
        }
    })
}

/// Artifact identifiers emitted for each captured step in a review manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewStepArtifacts {
    pub step_num: usize,
    pub name: String,
    pub svg: String,
    pub snapshot: String,
}

/// The deterministic artifact locations for one review flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewArtifacts {
    pub markdown: String,
    pub steps: Vec<ReviewStepArtifacts>,
}

/// Machine-readable provenance and artifact manifest for a captured flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewManifest {
    pub flow_name: String,
    pub category: String,
    pub description: String,
    pub review_context: ReviewContext,
    pub artifacts: ReviewArtifacts,
}

impl ReviewManifest {
    /// Build a manifest after capture, deriving identifiers in capture order.
    pub fn from_flow(
        flow_name: &str,
        flow_name_sanitized: &str,
        category: &str,
        description: &str,
        review_context: ReviewContext,
        steps: &[StepMetadata],
    ) -> Result<Self, ReviewContextError> {
        review_context.validate()?;

        let markdown = format!("{VISUAL_REGRESSION_TESTS_DIR}/{flow_name_sanitized}.md");
        let steps = steps
            .iter()
            .map(|step| ReviewStepArtifacts {
                step_num: step.step_num,
                name: step.name.clone(),
                svg: format!(
                    "{VISUAL_REGRESSION_SCREENSHOTS_DIR}/{}",
                    step.image_filename
                ),
                snapshot: format!("{flow_name}__{}", step.name),
            })
            .collect();

        Ok(Self {
            flow_name: flow_name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            review_context,
            artifacts: ReviewArtifacts { markdown, steps },
        })
    }

    /// Serialize the manifest with stable field and step ordering.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Helper for capturing visual test flows
/// Each flow writes its own markdown file to avoid race conditions in parallel test execution
pub struct VisualFlow {
    flow_name: String,
    flow_name_sanitized: String, // For filenames (no spaces)
    category: String,
    description: String,
    steps: Vec<StepMetadata>,
    step_num: usize,
    auto_write: bool, // Whether to auto-write on drop
    review_context: Option<ReviewContext>,
}

impl VisualFlow {
    /// Create a new visual flow
    pub fn new(flow_name: &str, category: &str, description: &str) -> Self {
        // Sanitize flow name for use in filenames (replace spaces with underscores)
        let flow_name_sanitized = flow_name.replace(' ', "_");

        Self {
            flow_name: flow_name.to_string(),
            flow_name_sanitized,
            category: category.to_string(),
            description: description.to_string(),
            steps: Vec::new(),
            step_num: 1,
            auto_write: true,
            review_context: None,
        }
    }

    /// Attach validated provenance and enable review-manifest emission.
    pub fn with_review_context(
        mut self,
        review_context: ReviewContext,
    ) -> Result<Self, ReviewContextError> {
        review_context.validate()?;
        self.review_context = Some(review_context);
        Ok(self)
    }

    /// Attach validated provenance to an existing flow.
    pub fn set_review_context(
        &mut self,
        review_context: ReviewContext,
    ) -> Result<(), ReviewContextError> {
        review_context.validate()?;
        self.review_context = Some(review_context);
        Ok(())
    }

    /// Capture a step in the flow
    pub fn step(
        &mut self,
        buffer: &Buffer,
        cursor_pos: (u16, u16),
        step_name: &str,
        description: &str,
    ) -> io::Result<()> {
        let screen_text = buffer_to_string(buffer);
        let snapshot_name = format!("{}__{}", self.flow_name, step_name);

        // Take text snapshot with insta
        insta::assert_snapshot!(snapshot_name, &screen_text);

        // Generate SVG image with sanitized filename (no spaces)
        let image_filename = format!(
            "{}_{:02}_{}.svg",
            self.flow_name_sanitized, self.step_num, step_name
        );
        let image_path = PathBuf::from(VISUAL_REGRESSION_SCREENSHOTS_DIR).join(&image_filename);

        // Only update image if needed
        if should_update_image(&image_path)? {
            render_buffer_to_svg(buffer, cursor_pos, &image_path)?;
        }

        // Track metadata
        self.steps.push(StepMetadata {
            step_num: self.step_num,
            name: step_name.to_string(),
            description: description.to_string(),
            image_filename,
        });

        self.step_num += 1;
        Ok(())
    }

    /// Finalize the flow and write its documentation file
    pub fn finalize(mut self) {
        self.write_artifacts().ok();
        // Disable auto-write on drop since we've already written
        self.auto_write = false;
    }

    fn write_artifacts(&self) -> io::Result<()> {
        self.write_documentation_file()?;
        if let Some(review_context) = &self.review_context {
            self.write_review_manifest(review_context)?;
        }
        Ok(())
    }

    /// Write this flow's documentation to its own markdown file
    fn write_documentation_file(&self) -> io::Result<()> {
        if self.steps.is_empty() {
            return Ok(());
        }

        // Create docs/visual-regression/tests/ directory
        let docs_dir = PathBuf::from(VISUAL_REGRESSION_TESTS_DIR);
        fs::create_dir_all(&docs_dir)?;

        // Write individual test markdown file
        let test_file = docs_dir.join(format!("{}.md", self.flow_name_sanitized));
        let mut md = String::new();

        md.push_str(&format!("# {}\n\n", self.flow_name));
        md.push_str(&format!("**Category**: {}\n\n", self.category));
        if !self.description.is_empty() {
            md.push_str(&format!("*{}*\n\n", self.description));
        }
        md.push_str("---\n\n");

        for step in &self.steps {
            md.push_str(&format!("## Step {}: {}\n\n", step.step_num, step.name));
            md.push_str(&format!(
                "![{}](../screenshots/{})\n\n",
                step.name, step.image_filename
            ));
            md.push_str(&format!("*{}*\n\n", step.description));
        }

        fs::write(&test_file, md)?;

        Ok(())
    }

    fn write_review_manifest(&self, review_context: &ReviewContext) -> io::Result<()> {
        if self.steps.is_empty() {
            return Ok(());
        }

        let manifest = ReviewManifest::from_flow(
            &self.flow_name,
            &self.flow_name_sanitized,
            &self.category,
            &self.description,
            review_context.clone(),
            &self.steps,
        )
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let manifest_path = PathBuf::from(VISUAL_REGRESSION_TESTS_DIR)
            .join(format!("{}.manifest.json", self.flow_name_sanitized));
        let mut json = manifest
            .to_json()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        json.push('\n');
        fs::write(manifest_path, json)
    }
}

impl Drop for VisualFlow {
    fn drop(&mut self) {
        // Auto-write documentation when flow is dropped (unless explicitly finalized)
        if self.auto_write && !self.steps.is_empty() {
            self.write_artifacts().ok();
        }
    }
}

/// Convert ratatui Buffer to string (same as EditorTestHarness::screen_to_string)
fn buffer_to_string(buffer: &Buffer) -> String {
    let (width, height) = (buffer.area.width, buffer.area.height);
    let mut result = String::new();

    for y in 0..height {
        for x in 0..width {
            let cell = &buffer[(x, y)];
            result.push_str(cell.symbol());
        }
        if y < height - 1 {
            result.push('\n');
        }
    }

    result
}

/// Check if image needs to be updated
fn should_update_image(image_path: &Path) -> io::Result<bool> {
    // Always update if image doesn't exist
    if !image_path.exists() {
        return Ok(true);
    }

    // Check if we're in update mode via environment variable
    if std::env::var("UPDATE_VISUAL_BASELINES").unwrap_or_default() == "always" {
        return Ok(true);
    }

    // Update if snapshot file is newer than image
    // Note: This is a simple heuristic. In practice, insta manages snapshots
    // so we'll update images whenever tests run to keep them in sync
    Ok(true)
}

/// Render a ratatui Buffer to SVG format
pub fn render_buffer_to_svg(
    buffer: &Buffer,
    cursor_pos: (u16, u16),
    path: &Path,
) -> io::Result<()> {
    const CHAR_WIDTH: u16 = 9;
    const CHAR_HEIGHT: u16 = 18;
    const FONT_SIZE: u16 = 14;

    let width = buffer.area.width;
    let height = buffer.area.height;
    let svg_width = width * CHAR_WIDTH;
    let svg_height = height * CHAR_HEIGHT;

    let mut svg = format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{svg_width}" height="{svg_height}" viewBox="0 0 {svg_width} {svg_height}">
<style>
    .terminal {{ font-family: 'Courier New', 'Consolas', monospace; font-size: {FONT_SIZE}px; white-space: pre; }}
</style>
<rect width="100%" height="100%" fill="#000000"/>
"##
    );

    // Render cells
    for y in 0..height {
        for x in 0..width {
            let cell = &buffer[(x, y)];
            let style = cell.style();
            let symbol = cell.symbol();

            // Draw background if not default/black (skip black since SVG base is black)
            if let Some(bg) = style.bg {
                // Skip black backgrounds - let the SVG base black show through
                if !matches!(bg, Color::Black | Color::Reset) {
                    let bg_hex = color_to_hex(bg);
                    svg.push_str(&format!(
                        r#"  <rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                        x * CHAR_WIDTH,
                        y * CHAR_HEIGHT,
                        CHAR_WIDTH,
                        CHAR_HEIGHT,
                        bg_hex
                    ));
                    svg.push('\n');
                }
            }

            // Draw text
            if !symbol.trim().is_empty() {
                let fg = style.fg.unwrap_or(Color::White);
                let fg_hex = color_to_hex(fg);
                let escaped = xml_escape(symbol);

                // Add bold/italic/underline classes
                let classes = String::from("terminal");
                let mut style_str = String::new();

                if style.add_modifier.contains(ratatui::style::Modifier::BOLD) {
                    style_str.push_str("font-weight:bold;");
                }
                if style
                    .add_modifier
                    .contains(ratatui::style::Modifier::ITALIC)
                {
                    style_str.push_str("font-style:italic;");
                }
                if style
                    .add_modifier
                    .contains(ratatui::style::Modifier::UNDERLINED)
                {
                    style_str.push_str("text-decoration:underline;");
                }

                svg.push_str(&format!(
                    r#"  <text x="{}" y="{}" fill="{}" class="{}" style="{}">{}</text>"#,
                    x * CHAR_WIDTH + 1,
                    y * CHAR_HEIGHT + FONT_SIZE,
                    fg_hex,
                    classes,
                    style_str,
                    escaped
                ));
                svg.push('\n');
            }
        }
    }

    // Draw cursor
    let (cursor_x, cursor_y) = cursor_pos;
    svg.push_str(&format!(
        "  <!-- Cursor indicator -->\n  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"2\" opacity=\"0.8\"/>\n",
        cursor_x * CHAR_WIDTH,
        cursor_y * CHAR_HEIGHT,
        CHAR_WIDTH,
        CHAR_HEIGHT
    ));

    svg.push_str("</svg>");

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, svg)?;
    Ok(())
}

/// Convert ratatui Color to hex string
fn color_to_hex(color: Color) -> String {
    match color {
        Color::Reset => "#cccccc".to_string(),
        Color::Black => "#000000".to_string(),
        Color::Red => "#ff5555".to_string(),
        Color::Green => "#50fa7b".to_string(),
        Color::Yellow => "#f1fa8c".to_string(),
        Color::Blue => "#bd93f9".to_string(),
        Color::Magenta => "#ff79c6".to_string(),
        Color::Cyan => "#8be9fd".to_string(),
        Color::Gray => "#6272a4".to_string(),
        Color::DarkGray => "#44475a".to_string(),
        Color::LightRed => "#ff6e6e".to_string(),
        Color::LightGreen => "#69ff94".to_string(),
        Color::LightYellow => "#ffffa5".to_string(),
        Color::LightBlue => "#d6acff".to_string(),
        Color::LightMagenta => "#ff92df".to_string(),
        Color::LightCyan => "#a4ffff".to_string(),
        Color::White => "#ffffff".to_string(),
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Indexed(i) => {
            // Basic 16 colors approximation
            match i {
                0 => "#000000".to_string(),
                1 => "#ff5555".to_string(),
                2 => "#50fa7b".to_string(),
                3 => "#f1fa8c".to_string(),
                4 => "#bd93f9".to_string(),
                5 => "#ff79c6".to_string(),
                6 => "#8be9fd".to_string(),
                7 => "#cccccc".to_string(),
                8 => "#44475a".to_string(),
                9 => "#ff6e6e".to_string(),
                10 => "#69ff94".to_string(),
                11 => "#ffffa5".to_string(),
                12 => "#d6acff".to_string(),
                13 => "#ff92df".to_string(),
                14 => "#a4ffff".to_string(),
                15 => "#ffffff".to_string(),
                _ => "#cccccc".to_string(), // Fallback for 256 color mode
            }
        }
    }
}

/// Escape XML special characters
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

// Note: Each test writes its own documentation file independently.
// No index generation or global aggregation needed - tests are fully parallel-safe.

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn review_context() -> ReviewContext {
        ReviewContext {
            before_commit: "before123".to_string(),
            after_commit: "after456".to_string(),
            cell_grid: "120x35".to_string(),
            scene: "desktop-frame".to_string(),
            focus_owner: "editor".to_string(),
            references: vec![
                "#24YA".to_string(),
                "https://example.test/ttt-reference".to_string(),
            ],
            constitution_clauses: vec!["focus-grammar".to_string(), "border-budget".to_string()],
        }
    }

    fn step_metadata() -> Vec<StepMetadata> {
        vec![
            StepMetadata {
                step_num: 1,
                name: "editor_focused".to_string(),
                description: "Editor owns input".to_string(),
                image_filename: "Desktop_Shell_01_editor_focused.svg".to_string(),
            },
            StepMetadata {
                step_num: 2,
                name: "panel_focused".to_string(),
                description: "Panel owns input".to_string(),
                image_filename: "Desktop_Shell_02_panel_focused.svg".to_string(),
            },
        ]
    }

    #[test]
    fn review_manifest_serialization_is_exact_and_ordered() {
        let manifest = ReviewManifest::from_flow(
            "Desktop Shell",
            "Desktop_Shell",
            "Shell",
            "Canonical workbench frame",
            review_context(),
            &step_metadata(),
        )
        .unwrap();

        assert_eq!(
            manifest.to_json().unwrap(),
            r##"{
  "flow_name": "Desktop Shell",
  "category": "Shell",
  "description": "Canonical workbench frame",
  "review_context": {
    "before_commit": "before123",
    "after_commit": "after456",
    "cell_grid": "120x35",
    "scene": "desktop-frame",
    "focus_owner": "editor",
    "references": [
      "#24YA",
      "https://example.test/ttt-reference"
    ],
    "constitution_clauses": [
      "focus-grammar",
      "border-budget"
    ]
  },
  "artifacts": {
    "markdown": "docs/visual-regression/tests/Desktop_Shell.md",
    "steps": [
      {
        "step_num": 1,
        "name": "editor_focused",
        "svg": "docs/visual-regression/screenshots/Desktop_Shell_01_editor_focused.svg",
        "snapshot": "Desktop Shell__editor_focused"
      },
      {
        "step_num": 2,
        "name": "panel_focused",
        "svg": "docs/visual-regression/screenshots/Desktop_Shell_02_panel_focused.svg",
        "snapshot": "Desktop Shell__panel_focused"
      }
    ]
  }
}"##
        );
    }

    #[test]
    fn review_manifest_derives_artifacts_in_capture_order() {
        let steps = step_metadata();
        let manifest = ReviewManifest::from_flow(
            "Desktop Shell",
            "Desktop_Shell",
            "Shell",
            "",
            review_context(),
            &steps,
        )
        .unwrap();

        assert_eq!(
            manifest.artifacts.markdown,
            "docs/visual-regression/tests/Desktop_Shell.md"
        );
        assert_eq!(
            manifest
                .artifacts
                .steps
                .iter()
                .map(|step| step.step_num)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(
            manifest.artifacts.steps[0].svg,
            "docs/visual-regression/screenshots/Desktop_Shell_01_editor_focused.svg"
        );
        assert_eq!(
            manifest.artifacts.steps[0].snapshot,
            "Desktop Shell__editor_focused"
        );
        assert_eq!(
            manifest.artifacts.steps[1].snapshot,
            "Desktop Shell__panel_focused"
        );
    }

    #[test]
    fn review_context_rejects_empty_required_values() {
        for field in [
            "before_commit",
            "after_commit",
            "cell_grid",
            "scene",
            "focus_owner",
        ] {
            let mut context = review_context();
            match field {
                "before_commit" => context.before_commit = "  ".to_string(),
                "after_commit" => context.after_commit = String::new(),
                "cell_grid" => context.cell_grid = String::new(),
                "scene" => context.scene = String::new(),
                "focus_owner" => context.focus_owner = String::new(),
                _ => unreachable!(),
            }
            assert_eq!(
                context.validate(),
                Err(ReviewContextError::EmptyField(field))
            );
        }

        let mut no_references = review_context();
        no_references.references.clear();
        assert_eq!(
            no_references.validate(),
            Err(ReviewContextError::EmptyList("references"))
        );

        let mut no_clauses = review_context();
        no_clauses.constitution_clauses.clear();
        assert_eq!(
            no_clauses.validate(),
            Err(ReviewContextError::EmptyList("constitution_clauses"))
        );

        let mut empty_reference = review_context();
        empty_reference.references[1] = "\t".to_string();
        assert_eq!(
            empty_reference.validate(),
            Err(ReviewContextError::EmptyListEntry {
                field: "references",
                index: 1,
            })
        );
    }

    #[test]
    fn legacy_visual_flow_has_no_review_context_or_manifest() {
        let flow = VisualFlow::new("Legacy Flow", "Legacy", "Existing flow");

        assert!(flow.review_context.is_none());
    }

    #[test]
    fn attaching_invalid_review_context_is_rejected() {
        let mut context = review_context();
        context.constitution_clauses.clear();

        assert!(VisualFlow::new("Flow", "Category", "Description")
            .with_review_context(context.clone())
            .is_err());

        let mut flow = VisualFlow::new("Flow", "Category", "Description");
        assert!(flow.set_review_context(context).is_err());
        assert!(flow.review_context.is_none());
    }

    #[test]
    fn test_buffer_to_svg() {
        let backend = TestBackend::new(20, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| {
                use ratatui::text::Text;
                use ratatui::widgets::Paragraph;

                let text = Text::raw("Hello, World!");
                let paragraph = Paragraph::new(text);
                frame.render_widget(paragraph, frame.area());
            })
            .unwrap();

        let buffer = terminal.backend().buffer();
        let temp_dir = tempfile::tempdir().unwrap();
        let svg_path = temp_dir.path().join("test.svg");

        render_buffer_to_svg(buffer, (0, 0), &svg_path).unwrap();
        assert!(svg_path.exists());

        let svg_content = fs::read_to_string(&svg_path).unwrap();
        // Each character is rendered in a separate <text> element, so check for individual chars
        assert!(svg_content.contains(">H<"));
        assert!(svg_content.contains(">e<"));
        assert!(svg_content.contains(">l<"));
        assert!(svg_content.contains(">o<"));
        assert!(svg_content.contains(">,<"));
        assert!(svg_content.contains(">W<"));
        assert!(svg_content.contains(">r<"));
        assert!(svg_content.contains(">d<"));
        assert!(svg_content.contains(">!</"));
        assert!(svg_content.contains("<svg"));
    }

    #[test]
    fn test_color_to_hex() {
        assert_eq!(color_to_hex(Color::Black), "#000000");
        assert_eq!(color_to_hex(Color::White), "#ffffff");
        assert_eq!(color_to_hex(Color::Rgb(255, 128, 64)), "#ff8040");
    }

    #[test]
    fn test_xml_escape() {
        assert_eq!(xml_escape("hello"), "hello");
        assert_eq!(xml_escape("<>&"), "&lt;&gt;&amp;");
        assert_eq!(xml_escape("\"test\""), "&quot;test&quot;");
    }
}
