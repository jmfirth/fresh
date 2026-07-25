// Visual regression testing utilities

use ratatui::buffer::Buffer;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const VISUAL_REGRESSION_SCREENSHOTS_DIR: &str = "docs/visual-regression/screenshots";
const VISUAL_REGRESSION_TESTS_DIR: &str = "docs/visual-regression/tests";
const REVIEW_MANIFEST_SCHEMA_VERSION: u32 = 1;
static MANIFEST_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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

/// The declared terminal cell geometry for an auditable visual review pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellGrid {
    pub width: u16,
    pub height: u16,
}

impl CellGrid {
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    fn from_buffer(buffer: &Buffer) -> Self {
        Self::new(buffer.area.width, buffer.area.height)
    }

    fn validate(self, field: &'static str) -> Result<(), ReviewContextError> {
        if self.width == 0 || self.height == 0 {
            Err(ReviewContextError::InvalidGrid { field, grid: self })
        } else {
            Ok(())
        }
    }
}

/// A machine-facing commit reference without forcing a particular Git ref shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommitRef(String);

impl CommitRef {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for CommitRef {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// A typed review reference, retaining whether a value is an identifier or URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum ReviewReference {
    Identifier(String),
    Url(String),
}

impl ReviewReference {
    pub fn identifier(value: impl Into<String>) -> Self {
        Self::Identifier(value.into())
    }

    pub fn url(value: impl Into<String>) -> Self {
        Self::Url(value.into())
    }

    fn validate(&self, index: usize) -> Result<(), ReviewContextError> {
        let value = match self {
            Self::Identifier(value) | Self::Url(value) => value,
        };

        if value.trim().is_empty() {
            Err(ReviewContextError::EmptyListEntry {
                field: "references",
                index,
            })
        } else {
            Ok(())
        }
    }
}

/// Required provenance for an auditable visual review pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewContext {
    pub before_commit: CommitRef,
    pub after_commit: CommitRef,
    pub cell_grid: CellGrid,
    pub scene: String,
    pub focus_owner: String,
    pub references: Vec<ReviewReference>,
    pub constitution_clauses: Vec<String>,
}

impl ReviewContext {
    /// Validate that the review pack has enough provenance to be reproduced.
    pub fn validate(&self) -> Result<(), ReviewContextError> {
        validate_nonempty("before_commit", self.before_commit.as_str())?;
        validate_nonempty("after_commit", self.after_commit.as_str())?;
        self.cell_grid.validate("cell_grid")?;
        validate_nonempty("scene", &self.scene)?;
        validate_nonempty("focus_owner", &self.focus_owner)?;
        if self.references.is_empty() {
            return Err(ReviewContextError::EmptyList("references"));
        }
        for (index, reference) in self.references.iter().enumerate() {
            reference.validate(index)?;
        }
        validate_nonempty_list("constitution_clauses", &self.constitution_clauses)?;
        Ok(())
    }
}

/// Stable project name used by every canonical desktop-shell review scene.
pub const CANONICAL_DESKTOP_PROJECT: &str = "fresh-desktop-review";
/// Fixed sidebar preference shared by the canonical scenes.
pub const CANONICAL_DESKTOP_SIDEBAR_WIDTH: u16 = 24;
/// Fixed preferred panel height shared by the canonical scenes.
pub const CANONICAL_DESKTOP_PANEL_HEIGHT: u16 = 10;
/// Editor-content minimum ratified by the desktop-shell visual constitution.
pub const CANONICAL_DESKTOP_EDITOR_MINIMUM: CellGrid = CellGrid::new(40, 8);
/// File that is selected in the explorer once the fixture is populated.
pub const CANONICAL_DESKTOP_SELECTED_ROW: &str = "workbench.rs";

/// One deterministic file in the canonical desktop-shell project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopFixtureDocument {
    pub relative_path: &'static str,
    pub contents: &'static str,
    pub dirty: bool,
}

const CORE_DESKTOP_DOCUMENTS: [DesktopFixtureDocument; 3] = [
    DesktopFixtureDocument {
        relative_path: "README.md",
        contents:
            "# Fresh desktop review\n\nA deterministic project for shell composition review.\n",
        dirty: false,
    },
    DesktopFixtureDocument {
        relative_path: "src/commands.rs",
        contents: "pub fn command_palette() -> &'static str {\n    \"desktop review\"\n}\n",
        dirty: true,
    },
    DesktopFixtureDocument {
        relative_path: "src/workbench.rs",
        contents: "pub fn workbench_axes() -> (u16, u16) {\n    (40, 8)\n}\n",
        dirty: false,
    },
];

const OVERFLOW_DESKTOP_DOCUMENTS: [DesktopFixtureDocument; 7] = [
    CORE_DESKTOP_DOCUMENTS[0],
    CORE_DESKTOP_DOCUMENTS[1],
    CORE_DESKTOP_DOCUMENTS[2],
    DesktopFixtureDocument {
        relative_path: "notes/architecture-decisions-for-desktop-shell.md",
        contents: "# Desktop shell decisions\n\nAxes before ornament.\n",
        dirty: false,
    },
    DesktopFixtureDocument {
        relative_path: "src/desktop_shell_long_tab_fixture.rs",
        contents: "pub const LONG_TAB_INPUT: &str = \"desktop shell overflow review\";\n",
        dirty: false,
    },
    DesktopFixtureDocument {
        relative_path: "src/utility_panel_interaction_contract.rs",
        contents: "pub const PANEL_ROLE: &str = \"utility-dock\";\n",
        dirty: false,
    },
    DesktopFixtureDocument {
        relative_path: "docs/terminal-native-constraints.md",
        contents: "# Terminal-native constraints\n\nCell geometry is authoritative.\n",
        dirty: false,
    },
];

/// Document population used by a canonical scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopDocumentSet {
    ThreeDocuments,
    OverflowDocuments,
}

impl DesktopDocumentSet {
    pub fn documents(self) -> &'static [DesktopFixtureDocument] {
        match self {
            Self::ThreeDocuments => &CORE_DESKTOP_DOCUMENTS,
            Self::OverflowDocuments => &OVERFLOW_DESKTOP_DOCUMENTS,
        }
    }
}

/// Write the deterministic canonical project without coupling the scenario
/// contract to `EditorTestHarness` or any editor-private cache.
pub fn write_canonical_desktop_project(root: &Path) -> io::Result<()> {
    for document in &OVERFLOW_DESKTOP_DOCUMENTS {
        let path = root.join(document.relative_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, document.contents)?;
    }
    Ok(())
}

/// Palette variant used for a canonical proof scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopReviewTheme {
    Terminal,
    Dark,
    Light,
    HighContrast,
}

impl DesktopReviewTheme {
    pub const fn as_config_name(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Dark => "dark",
            Self::Light => "light",
            Self::HighContrast => "high-contrast",
        }
    }

    const fn as_slug(self) -> &'static str {
        self.as_config_name()
    }
}

/// Region that owns input in a canonical proof scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopFocusOwner {
    Editor,
    Sidebar,
    Panel,
    Palette,
}

impl DesktopFocusOwner {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Editor => "editor",
            Self::Sidebar => "sidebar",
            Self::Panel => "bottom-panel",
            Self::Palette => "command-palette",
        }
    }
}

/// Semantic scene named by the visual constitution. Variants describe inputs,
/// not legacy-shell pixels or the still-unlanded desktop composition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopProofScene {
    IntendedComposition,
    UtilityHierarchy,
    Modality,
    ConstrainedDailyUse,
    FocusTransfer,
    Survival,
}

impl DesktopProofScene {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IntendedComposition => "intended-composition",
            Self::UtilityHierarchy => "utility-hierarchy",
            Self::Modality => "modality",
            Self::ConstrainedDailyUse => "constrained-daily-use",
            Self::FocusTransfer => "focus-transfer",
            Self::Survival => "survival",
        }
    }
}

/// Desired shell inputs that the future desktop composition must consume.
/// Keeping them separate from current effective geometry avoids blessing the
/// legacy frame while #732W and #ETV8 are still in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopSurfaceIntent {
    pub sidebar_desired_open: bool,
    pub sidebar_width: u16,
    pub panel_desired_open: bool,
    pub panel_preferred_height: u16,
    pub side_by_side_split: bool,
    pub palette_open: bool,
    pub force_tab_overflow: bool,
}

/// Ratified constrained-survival expectation. This is an input/behavior
/// contract only; the fixture intentionally does not fabricate presentation
/// state or freeze the legacy shell's effective rectangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopSurvivalIntent {
    pub protected_editor_content: CellGrid,
    pub sidebar_effectively_open: bool,
    pub panel_effectively_open: bool,
    pub restore_desired_regions_when_space_returns: bool,
    pub restore_without_stealing_focus: bool,
}

/// Fully named, deterministic input for one canonical desktop review scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalDesktopScenario {
    pub id: String,
    pub project_name: &'static str,
    pub grid: CellGrid,
    pub theme: DesktopReviewTheme,
    pub scene: DesktopProofScene,
    pub focus_owner: DesktopFocusOwner,
    pub documents: DesktopDocumentSet,
    pub selected_explorer_row: &'static str,
    pub surfaces: DesktopSurfaceIntent,
    pub survival: Option<DesktopSurvivalIntent>,
}

impl CanonicalDesktopScenario {
    fn new(
        grid: CellGrid,
        theme: DesktopReviewTheme,
        scene: DesktopProofScene,
        focus_owner: DesktopFocusOwner,
    ) -> Self {
        let force_pressure = matches!(scene, DesktopProofScene::ConstrainedDailyUse);
        let survival =
            matches!(scene, DesktopProofScene::Survival).then_some(DesktopSurvivalIntent {
                protected_editor_content: CANONICAL_DESKTOP_EDITOR_MINIMUM,
                sidebar_effectively_open: false,
                panel_effectively_open: false,
                restore_desired_regions_when_space_returns: true,
                restore_without_stealing_focus: true,
            });
        let side_by_side_split = matches!(
            scene,
            DesktopProofScene::UtilityHierarchy | DesktopProofScene::FocusTransfer
        );
        let panel_desired_open = side_by_side_split || survival.is_some();
        let palette_open = matches!(scene, DesktopProofScene::Modality);
        let documents = if force_pressure {
            DesktopDocumentSet::OverflowDocuments
        } else {
            DesktopDocumentSet::ThreeDocuments
        };

        Self {
            id: format!(
                "{}-{}-{}x{}-{}",
                theme.as_slug(),
                scene.as_str(),
                grid.width,
                grid.height,
                focus_owner.as_str()
            ),
            project_name: CANONICAL_DESKTOP_PROJECT,
            grid,
            theme,
            scene,
            focus_owner,
            documents,
            selected_explorer_row: CANONICAL_DESKTOP_SELECTED_ROW,
            surfaces: DesktopSurfaceIntent {
                sidebar_desired_open: true,
                sidebar_width: CANONICAL_DESKTOP_SIDEBAR_WIDTH,
                panel_desired_open,
                panel_preferred_height: CANONICAL_DESKTOP_PANEL_HEIGHT,
                side_by_side_split,
                palette_open,
                force_tab_overflow: force_pressure,
            },
            survival,
        }
    }

    /// Build the hardened manifest context for this exact semantic scene.
    pub fn review_context(
        &self,
        before_commit: impl Into<CommitRef>,
        after_commit: impl Into<CommitRef>,
    ) -> ReviewContext {
        ReviewContext {
            before_commit: before_commit.into(),
            after_commit: after_commit.into(),
            cell_grid: self.grid,
            scene: self.id.clone(),
            focus_owner: self.focus_owner.as_str().to_string(),
            references: vec![
                ReviewReference::identifier("#24YA:R1-current-fresh-baseline"),
                ReviewReference::identifier("#24YA:R2-scripted-state-sequence"),
                ReviewReference::url(
                    "https://github.com/eugenioenko/ttt/blob/afe561de0ceb6160ee49958b2b4e527155f2ca4b/docs-web/public/demo/demo.tape",
                ),
                ReviewReference::identifier(
                    "docs/desktop-shell/visual-language.md#canonical-proof-scenes",
                ),
            ],
            constitution_clauses: self.constitution_clauses(),
        }
    }

    fn constitution_clauses(&self) -> Vec<String> {
        let mut clauses = vec![
            "Product silhouette".to_string(),
            "Canonical proof scenes".to_string(),
            "Hierarchy before decoration".to_string(),
        ];
        match self.scene {
            DesktopProofScene::IntendedComposition => {
                clauses.push("Document tabs and splits".to_string());
                clauses.push("Sidebar".to_string());
            }
            DesktopProofScene::UtilityHierarchy => {
                clauses.push("Bottom panel".to_string());
                clauses.push("Focus grammar".to_string());
                clauses.push("Border budget".to_string());
            }
            DesktopProofScene::Modality => {
                clauses.push("Overlays".to_string());
                clauses.push("Status and command surfaces".to_string());
            }
            DesktopProofScene::ConstrainedDailyUse => {
                clauses.push("Compact desktop tabs".to_string());
                clauses.push("Status and command surfaces".to_string());
            }
            DesktopProofScene::FocusTransfer => {
                clauses.push("Focus grammar".to_string());
                clauses.push("Border budget".to_string());
            }
            DesktopProofScene::Survival => {
                clauses.push("Editor-first survival policy".to_string());
            }
        }
        clauses
    }

    /// Create a review flow through the validated, fallible manifest API.
    pub fn review_flow(
        &self,
        before_commit: impl Into<CommitRef>,
        after_commit: impl Into<CommitRef>,
    ) -> Result<VisualFlow, ReviewContextError> {
        VisualFlow::new(
            &format!("Desktop Shell {}", self.id),
            "Desktop Shell Canonical Review",
            "Canonical semantic fixture; Ratatui text is authoritative and SVG is review-only.",
        )
        .with_review_context(self.review_context(before_commit, after_commit))
    }
}

/// Complete dark-theme matrix required by the visual constitution, in stable
/// review order. Permanent captures are deliberately deferred to #ETV8.
pub fn canonical_dark_desktop_scenarios() -> Vec<CanonicalDesktopScenario> {
    scenarios_from_cases(DesktopReviewTheme::Dark, &DARK_DESKTOP_CASES)
}

/// Representative light-theme focus and boundary scenes. These prove the
/// same structural contract without multiplying the permanent snapshot matrix.
pub fn representative_light_desktop_scenarios() -> Vec<CanonicalDesktopScenario> {
    scenarios_from_cases(DesktopReviewTheme::Light, &LIGHT_DESKTOP_CASES)
}

type DesktopScenarioCase = (CellGrid, DesktopProofScene, DesktopFocusOwner);

const DARK_DESKTOP_CASES: [DesktopScenarioCase; 9] = [
    (
        CellGrid::new(120, 35),
        DesktopProofScene::IntendedComposition,
        DesktopFocusOwner::Editor,
    ),
    (
        CellGrid::new(120, 35),
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Editor,
    ),
    (
        CellGrid::new(120, 35),
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Panel,
    ),
    (
        CellGrid::new(120, 35),
        DesktopProofScene::Modality,
        DesktopFocusOwner::Palette,
    ),
    (
        CellGrid::new(80, 24),
        DesktopProofScene::ConstrainedDailyUse,
        DesktopFocusOwner::Editor,
    ),
    (
        CellGrid::new(80, 24),
        DesktopProofScene::FocusTransfer,
        DesktopFocusOwner::Editor,
    ),
    (
        CellGrid::new(80, 24),
        DesktopProofScene::FocusTransfer,
        DesktopFocusOwner::Sidebar,
    ),
    (
        CellGrid::new(80, 24),
        DesktopProofScene::FocusTransfer,
        DesktopFocusOwner::Panel,
    ),
    (
        CellGrid::new(60, 16),
        DesktopProofScene::Survival,
        DesktopFocusOwner::Editor,
    ),
];

const LIGHT_DESKTOP_CASES: [DesktopScenarioCase; 3] = [
    (
        CellGrid::new(120, 35),
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Editor,
    ),
    (
        CellGrid::new(120, 35),
        DesktopProofScene::UtilityHierarchy,
        DesktopFocusOwner::Panel,
    ),
    (
        CellGrid::new(80, 24),
        DesktopProofScene::FocusTransfer,
        DesktopFocusOwner::Sidebar,
    ),
];

fn scenarios_from_cases(
    theme: DesktopReviewTheme,
    cases: &[DesktopScenarioCase],
) -> Vec<CanonicalDesktopScenario> {
    cases
        .iter()
        .map(|&(grid, scene, focus)| CanonicalDesktopScenario::new(grid, theme, scene, focus))
        .collect()
}

/// A required review-context value was empty or otherwise invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewContextError {
    EmptyField(&'static str),
    EmptyList(&'static str),
    EmptyListEntry {
        field: &'static str,
        index: usize,
    },
    InvalidGrid {
        field: &'static str,
        grid: CellGrid,
    },
    GridMismatch {
        step_num: usize,
        expected: CellGrid,
        actual: CellGrid,
    },
    StepGridCount {
        steps: usize,
        grids: usize,
    },
}

impl std::fmt::Display for ReviewContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "review context field `{field}` is empty"),
            Self::EmptyList(field) => write!(f, "review context list `{field}` is empty"),
            Self::EmptyListEntry { field, index } => {
                write!(f, "review context list `{field}` entry {index} is empty")
            }
            Self::InvalidGrid { field, grid } => write!(
                f,
                "review context field `{field}` has invalid cell grid {}x{}",
                grid.width, grid.height
            ),
            Self::GridMismatch {
                step_num,
                expected,
                actual,
            } => write!(
                f,
                "visual step {step_num} captured {}x{} cells, expected {}x{}",
                actual.width, actual.height, expected.width, expected.height
            ),
            Self::StepGridCount { steps, grids } => write!(
                f,
                "visual step metadata contains {steps} steps but {grids} captured grids"
            ),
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
    pub cell_grid: CellGrid,
    pub svg: String,
    pub snapshot: String,
    pub snapshot_path: String,
    pub snapshot_settings: SnapshotSettings,
}

/// The active Insta settings that selected a snapshot's name and location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotSettings {
    pub snapshot_path: String,
    pub prepend_module_to_snapshot: bool,
    pub snapshot_suffix: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SnapshotProvenance {
    identifier: String,
    path: String,
    settings: SnapshotSettings,
}

/// The deterministic artifact locations for one review flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewArtifacts {
    /// The filesystem root configured for the Markdown and SVG artifacts.
    /// Relative artifact paths in this manifest resolve beneath this root.
    pub output_root: String,
    pub markdown: String,
    pub steps: Vec<ReviewStepArtifacts>,
}

/// Machine-readable provenance and artifact manifest for a captured flow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewManifest {
    pub schema_version: u32,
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
        let settings = insta::Settings::clone_current();
        let captured_steps = steps
            .iter()
            .map(|step| CapturedStep {
                grid: review_context.cell_grid,
                snapshot: snapshot_provenance(&format!("{flow_name}__{}", step.name), &settings),
            })
            .collect::<Vec<_>>();
        Self::from_flow_with_captures(
            flow_name,
            flow_name_sanitized,
            category,
            description,
            review_context,
            steps,
            &captured_steps,
            Path::new("."),
        )
    }

    fn from_flow_with_captures(
        flow_name: &str,
        flow_name_sanitized: &str,
        category: &str,
        description: &str,
        review_context: ReviewContext,
        steps: &[StepMetadata],
        captured_steps: &[CapturedStep],
        output_root: &Path,
    ) -> Result<Self, ReviewContextError> {
        review_context.validate()?;
        if steps.len() != captured_steps.len() {
            return Err(ReviewContextError::StepGridCount {
                steps: steps.len(),
                grids: captured_steps.len(),
            });
        }

        let markdown = format!("{VISUAL_REGRESSION_TESTS_DIR}/{flow_name_sanitized}.md");
        let steps = steps
            .iter()
            .zip(captured_steps)
            .map(|(step, captured_step)| {
                if captured_step.grid != review_context.cell_grid {
                    return Err(ReviewContextError::GridMismatch {
                        step_num: step.step_num,
                        expected: review_context.cell_grid,
                        actual: captured_step.grid,
                    });
                }

                Ok(ReviewStepArtifacts {
                    step_num: step.step_num,
                    name: step.name.clone(),
                    cell_grid: captured_step.grid,
                    svg: format!(
                        "{VISUAL_REGRESSION_SCREENSHOTS_DIR}/{}",
                        step.image_filename
                    ),
                    snapshot: captured_step.snapshot.identifier.clone(),
                    snapshot_path: captured_step.snapshot.path.clone(),
                    snapshot_settings: captured_step.snapshot.settings.clone(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            schema_version: REVIEW_MANIFEST_SCHEMA_VERSION,
            flow_name: flow_name.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            review_context,
            artifacts: ReviewArtifacts {
                output_root: path_for_manifest(output_root),
                markdown,
                steps,
            },
        })
    }

    /// Serialize the manifest with stable field and step ordering.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

fn snapshot_provenance(snapshot_name: &str, settings: &insta::Settings) -> SnapshotProvenance {
    let suffix = settings.snapshot_suffix().map(ToOwned::to_owned);
    let identifier = suffix
        .as_deref()
        .map(|suffix| format!("{snapshot_name}@{suffix}"))
        .unwrap_or_else(|| snapshot_name.to_string());
    let snapshot_dir = insta_workspace_root()
        .join(
            Path::new(file!())
                .parent()
                .expect("visual testing source file must have a parent"),
        )
        .join(settings.snapshot_path());
    let snapshot_filename = format!(
        "{}{}.snap",
        if settings.prepend_module_to_snapshot() {
            format!("{}__", module_path!().replace("::", "__"))
        } else {
            String::new()
        },
        identifier.replace(&['/', '\\'][..], "__")
    );

    SnapshotProvenance {
        identifier,
        path: snapshot_path_for_manifest(&snapshot_dir.join(snapshot_filename)),
        settings: SnapshotSettings {
            snapshot_path: path_for_manifest(settings.snapshot_path()),
            prepend_module_to_snapshot: settings.prepend_module_to_snapshot(),
            snapshot_suffix: suffix,
        },
    }
}

fn insta_workspace_root() -> PathBuf {
    let workspace = if let Some(root) = option_env!("INSTA_WORKSPACE_ROOT") {
        insta::_macro_support::Workspace::UseAsIs(root)
    } else {
        insta::_macro_support::Workspace::DetectWithCargo(env!("CARGO_MANIFEST_DIR"))
    };
    (*insta::_macro_support::get_cargo_workspace(workspace)).clone()
}

fn path_for_manifest(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn snapshot_path_for_manifest(path: &Path) -> String {
    let workspace_root = insta_workspace_root();
    path.strip_prefix(workspace_root)
        .map(path_for_manifest)
        .unwrap_or_else(|_| path_for_manifest(path))
}

/// Helper for capturing visual test flows
/// Each flow writes its own markdown file to avoid race conditions in parallel test execution
pub struct VisualFlow {
    flow_name: String,
    flow_name_sanitized: String, // For filenames (no spaces)
    category: String,
    description: String,
    steps: Vec<StepMetadata>,
    captured_steps: Vec<CapturedStep>,
    step_num: usize,
    auto_write: bool, // Whether to auto-write on drop
    review_context: Option<ReviewContext>,
    output_root: PathBuf,
    host_background: Color,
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
            captured_steps: Vec::new(),
            step_num: 1,
            auto_write: true,
            review_context: None,
            output_root: PathBuf::from("."),
            host_background: Color::Black,
        }
    }

    /// Attach a filesystem root for Markdown, SVG, and manifest output.
    pub fn with_output_root(mut self, output_root: impl AsRef<Path>) -> Self {
        self.output_root = output_root.as_ref().to_path_buf();
        self
    }

    /// Change the filesystem root for Markdown, SVG, and manifest output.
    pub fn set_output_root(&mut self, output_root: impl AsRef<Path>) {
        self.output_root = output_root.as_ref().to_path_buf();
    }

    /// Set the terminal emulator background used only by SVG review output.
    /// Ratatui snapshots retain `Color::Reset` as the authoritative semantic
    /// witness; this projection makes inheritance visible to a human reviewer.
    pub fn with_host_background(mut self, host_background: Color) -> Self {
        self.host_background = host_background;
        self
    }

    /// Attach validated provenance and enable review-manifest emission.
    pub fn with_review_context(
        mut self,
        review_context: ReviewContext,
    ) -> Result<Self, ReviewContextError> {
        self.set_review_context(review_context)?;
        Ok(self)
    }

    /// Attach validated provenance to an existing flow.
    pub fn set_review_context(
        &mut self,
        review_context: ReviewContext,
    ) -> Result<(), ReviewContextError> {
        review_context.validate()?;
        for (index, captured_step) in self.captured_steps.iter().enumerate() {
            if captured_step.grid != review_context.cell_grid {
                return Err(ReviewContextError::GridMismatch {
                    step_num: index + 1,
                    expected: review_context.cell_grid,
                    actual: captured_step.grid,
                });
            }
        }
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
        self.step_with_optional_cursor(buffer, Some(cursor_pos), step_name, description)
    }

    /// Capture a step while preserving whether the rendered frame actually
    /// exposed a hardware cursor. Terminal panes paint their PTY cursor into
    /// the cell buffer, so supplying `None` prevents a stale backend cursor
    /// from becoming a misleading SVG witness.
    pub fn step_with_optional_cursor(
        &mut self,
        buffer: &Buffer,
        cursor_pos: Option<(u16, u16)>,
        step_name: &str,
        description: &str,
    ) -> io::Result<()> {
        let captured_grid = CellGrid::from_buffer(buffer);
        self.validate_captured_grid(captured_grid)
            .map_err(review_context_error_to_io)?;

        let screen_text = buffer_to_string(buffer);
        let snapshot_name = format!("{}__{}", self.flow_name, step_name);
        // Insta settings are thread-local. Capture the exact path and identifier
        // while those settings are active, before the assertion writes its file.
        let snapshot = snapshot_provenance(&snapshot_name, &insta::Settings::clone_current());

        // Take text snapshot with insta; this remains the snapshot authority.
        insta::assert_snapshot!(snapshot_name, &screen_text);

        // Generate SVG image with sanitized filename (no spaces)
        let image_filename = format!(
            "{}_{:02}_{}.svg",
            self.flow_name_sanitized, self.step_num, step_name
        );
        let image_path = self
            .output_root
            .join(VISUAL_REGRESSION_SCREENSHOTS_DIR)
            .join(&image_filename);

        // Only update image if needed
        if should_update_image(&image_path)? {
            render_buffer_to_svg_with_optional_cursor(
                buffer,
                cursor_pos,
                &image_path,
                self.host_background,
            )?;
        }

        // Track metadata only after all capture output succeeds.
        self.steps.push(StepMetadata {
            step_num: self.step_num,
            name: step_name.to_string(),
            description: description.to_string(),
            image_filename,
        });
        self.captured_steps.push(CapturedStep {
            grid: captured_grid,
            snapshot,
        });

        self.step_num += 1;
        Ok(())
    }

    fn validate_captured_grid(&self, captured_grid: CellGrid) -> Result<(), ReviewContextError> {
        if let Some(review_context) = &self.review_context {
            review_context.validate()?;
            if captured_grid != review_context.cell_grid {
                return Err(ReviewContextError::GridMismatch {
                    step_num: self.step_num,
                    expected: review_context.cell_grid,
                    actual: captured_grid,
                });
            }
        }
        Ok(())
    }

    /// Finalize the flow and write its legacy documentation file.
    ///
    /// Existing no-context callers retain the historical infallible behavior.
    /// Context-bearing flows must use [`Self::try_finalize`] so publication errors
    /// are observable; using this legacy method for one panics before it can
    /// leave a partial review pack behind.
    pub fn finalize(mut self) {
        if self.review_context.is_some() {
            // `Drop` runs while this panic unwinds. Mark this flow finalized
            // first so it cannot turn the misuse into a double panic.
            self.auto_write = false;
            panic!(
                "VisualFlow with review context must call try_finalize() to publish its Markdown and manifest"
            );
        }
        self.write_documentation_file().ok();
        // Disable auto-write on drop since we've already handled finalization.
        self.auto_write = false;
    }

    /// Fallibly finalize a context-bearing review pack.
    ///
    /// The Markdown report is written first and the manifest is published last via
    /// a same-directory temporary file and rename. Dropping a captured
    /// context-bearing flow panics rather than hiding a partial review pack.
    pub fn try_finalize(mut self) -> io::Result<()> {
        self.auto_write = false;

        let manifest_json = self
            .review_context
            .as_ref()
            .map(|review_context| self.review_manifest_json(review_context))
            .transpose()?;

        self.write_documentation_file()?;
        if let Some(json) = manifest_json {
            self.publish_review_manifest(json.as_bytes())?;
        }
        Ok(())
    }

    fn review_manifest_json(&self, review_context: &ReviewContext) -> io::Result<String> {
        if self.steps.is_empty() {
            return Ok(String::new());
        }

        let manifest = ReviewManifest::from_flow_with_captures(
            &self.flow_name,
            &self.flow_name_sanitized,
            &self.category,
            &self.description,
            review_context.clone(),
            &self.steps,
            &self.captured_steps,
            &self.output_root,
        )
        .map_err(review_context_error_to_io)?;
        let mut json = manifest
            .to_json()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        json.push('\n');
        Ok(json)
    }

    /// Publish through a same-directory temporary file and rename.
    ///
    /// On platforms where rename replaces a destination file, readers see either
    /// the old complete manifest or the new complete manifest. The temporary file
    /// is synced before rename, but we do not sync the parent directory, so this
    /// does not claim crash durability or cross-artifact atomicity.
    fn publish_review_manifest(&self, json: &[u8]) -> io::Result<()> {
        self.publish_review_manifest_with(json, |temp_path, manifest_path| {
            fs::rename(temp_path, manifest_path)
        })
    }

    fn publish_review_manifest_with<F>(&self, json: &[u8], rename: F) -> io::Result<()>
    where
        F: FnOnce(&Path, &Path) -> io::Result<()>,
    {
        if json.is_empty() {
            return Ok(());
        }

        let docs_dir = self.output_root.join(VISUAL_REGRESSION_TESTS_DIR);
        fs::create_dir_all(&docs_dir)?;
        let manifest_path = docs_dir.join(format!("{}.manifest.json", self.flow_name_sanitized));
        let manifest_filename = manifest_path
            .file_name()
            .expect("manifest path must have a filename")
            .to_string_lossy();
        let temp_id = MANIFEST_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = docs_dir.join(format!(
            ".{manifest_filename}.tmp-{}-{temp_id}",
            std::process::id()
        ));

        let result = (|| {
            let mut temp_file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&temp_path)?;
            temp_file.write_all(json)?;
            temp_file.sync_all()?;
            drop(temp_file);
            rename(&temp_path, &manifest_path)
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        result
    }

    /// Write this flow's documentation to its own markdown file
    fn write_documentation_file(&self) -> io::Result<()> {
        if self.steps.is_empty() {
            return Ok(());
        }

        // Create docs/visual-regression/tests/ directory
        let docs_dir = self.output_root.join(VISUAL_REGRESSION_TESTS_DIR);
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
}

impl Drop for VisualFlow {
    fn drop(&mut self) {
        if self.auto_write && self.review_context.is_none() && !self.steps.is_empty() {
            self.write_documentation_file().ok();
        } else if self.auto_write
            && self.review_context.is_some()
            && !self.steps.is_empty()
            // A destructor panic during another panic aborts the process. The
            // original panic is already loud, so preserve it instead.
            && !std::thread::panicking()
        {
            panic!(
                "VisualFlow with review context was dropped without try_finalize(); review packs must publish or fail explicitly"
            );
        }
    }
}

#[derive(Debug, Clone)]
struct CapturedStep {
    grid: CellGrid,
    snapshot: SnapshotProvenance,
}

fn review_context_error_to_io(error: ReviewContextError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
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
    render_buffer_to_svg_with_optional_cursor(buffer, Some(cursor_pos), path, Color::Black)
}

fn render_buffer_to_svg_with_optional_cursor(
    buffer: &Buffer,
    cursor_pos: Option<(u16, u16)>,
    path: &Path,
    host_background: Color,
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
<rect width="100%" height="100%" fill="{}"/>
"##,
        color_to_hex(host_background)
    );

    // Render cells
    for y in 0..height {
        for x in 0..width {
            let cell = &buffer[(x, y)];
            let style = cell.style();
            let symbol = cell.symbol();

            // Ratatui represents the live terminal cursor by reversing its
            // cell. Resolve that modifier into concrete SVG colors so a PTY
            // cursor remains visible even when no hardware cursor is exposed.
            let mut foreground = match style.fg.unwrap_or(Color::Reset) {
                Color::Reset => Color::Rgb(216, 222, 233),
                color => color,
            };
            let mut background = match style.bg.unwrap_or(Color::Reset) {
                Color::Reset => host_background,
                color => color,
            };
            if style
                .add_modifier
                .contains(ratatui::style::Modifier::REVERSED)
            {
                std::mem::swap(&mut foreground, &mut background);
            }

            // Skip only the simulated host background; every intentional tint
            // remains visible even when the host default is non-black.
            if background != host_background {
                let bg_hex = color_to_hex(background);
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

            // Draw text
            if !symbol.trim().is_empty() {
                let fg_hex = color_to_hex(foreground);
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

    if let Some((cursor_x, cursor_y)) = cursor_pos.filter(|(x, y)| *x < width && *y < height) {
        svg.push_str(&format!(
            "  <!-- Cursor indicator -->\n  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"2\" opacity=\"0.8\"/>\n",
            cursor_x * CHAR_WIDTH,
            cursor_y * CHAR_HEIGHT,
            CHAR_WIDTH,
            CHAR_HEIGHT
        ));
    }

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
    use ratatui::layout::Rect;
    use ratatui::Terminal;

    fn review_context() -> ReviewContext {
        review_context_with_grid(CellGrid::new(120, 35))
    }

    fn review_context_with_grid(cell_grid: CellGrid) -> ReviewContext {
        ReviewContext {
            before_commit: CommitRef::new("before123"),
            after_commit: CommitRef::new("after456"),
            cell_grid,
            scene: "desktop-frame".to_string(),
            focus_owner: "editor".to_string(),
            references: vec![
                ReviewReference::identifier("#24YA"),
                ReviewReference::url("https://example.test/ttt-reference"),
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

    fn test_buffer() -> Buffer {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 2));
        buffer.set_string(0, 0, "ABCD", ratatui::style::Style::default());
        buffer.set_string(0, 1, "EFGH", ratatui::style::Style::default());
        buffer
    }

    #[test]
    fn svg_uses_reversed_cell_cursor_without_inventing_hardware_cursor() {
        let output = tempfile::tempdir().unwrap();
        let svg_path = output.path().join("terminal-cursor.svg");
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 1));
        buffer.set_string(
            1,
            0,
            " ",
            ratatui::style::Style::default()
                .fg(ratatui::style::Color::White)
                .bg(ratatui::style::Color::Black)
                .add_modifier(ratatui::style::Modifier::REVERSED),
        );

        render_buffer_to_svg_with_optional_cursor(&buffer, None, &svg_path, Color::Black).unwrap();
        let svg = fs::read_to_string(svg_path).unwrap();
        assert!(
            svg.contains(r##"<rect x="9" y="0" width="9" height="18" fill="#ffffff"/>"##),
            "the reversed PTY cursor cell must be materialized in the SVG: {svg}"
        );
        assert!(
            !svg.contains("Cursor indicator"),
            "hidden hardware cursor must not leave a stale SVG outline"
        );
    }

    fn install_approved_snapshot(settings: &insta::Settings, snapshot_name: &str, value: &str) {
        let snapshot_path = PathBuf::from(snapshot_provenance(snapshot_name, settings).path);
        fs::create_dir_all(snapshot_path.parent().unwrap()).unwrap();
        let snapshot = format!(
            "---\nsource: crates/fresh-editor/tests/common/visual_testing.rs\nexpression: \"&screen_text\"\n---\n{value}\n"
        );
        fs::write(snapshot_path, snapshot).unwrap();
    }

    fn isolated_snapshot_settings(snapshot_root: &Path) -> insta::Settings {
        let mut settings = insta::Settings::clone_current();
        settings.set_snapshot_path(snapshot_root);
        settings
    }

    fn expected_default_snapshot_path(snapshot_name: &str) -> String {
        let test_module = module_path!();
        let producer_module = test_module
            .strip_suffix("::tests")
            .expect("unit tests must be nested directly beneath visual_testing");
        let integration_crate = producer_module
            .strip_suffix("::common::visual_testing")
            .expect("visual_testing must retain its shared integration-test module path");
        assert!(
            !integration_crate.is_empty() && !integration_crate.contains("::"),
            "expected one integration-test crate before common::visual_testing"
        );

        let source_dir = Path::new(file!())
            .parent()
            .expect("visual testing source file must have a parent");
        let workspace_root = insta_workspace_root();
        let relative_source_dir = source_dir
            .strip_prefix(workspace_root)
            .unwrap_or(source_dir);
        let filename = format!(
            "{}__{}.snap",
            producer_module.replace("::", "__"),
            snapshot_name.replace(&['/', '\\'][..], "__")
        );
        path_for_manifest(&relative_source_dir.join("snapshots").join(filename))
    }

    #[test]
    fn canonical_desktop_contract_covers_the_ratified_matrix() {
        let dark = canonical_dark_desktop_scenarios();
        assert_eq!(dark.len(), 9);
        assert_eq!(
            dark.iter()
                .map(|scene| scene.id.as_str())
                .collect::<Vec<_>>(),
            vec![
                "dark-intended-composition-120x35-editor",
                "dark-utility-hierarchy-120x35-editor",
                "dark-utility-hierarchy-120x35-bottom-panel",
                "dark-modality-120x35-command-palette",
                "dark-constrained-daily-use-80x24-editor",
                "dark-focus-transfer-80x24-editor",
                "dark-focus-transfer-80x24-sidebar",
                "dark-focus-transfer-80x24-bottom-panel",
                "dark-survival-60x16-editor",
            ]
        );

        for scene in &dark {
            assert_eq!(scene.project_name, "fresh-desktop-review");
            let documents = scene.documents.documents();
            assert!(documents.len() >= 3);
            assert_eq!(
                documents.iter().filter(|document| document.dirty).count(),
                1
            );
            assert!(scene.surfaces.sidebar_desired_open);
            assert_eq!(
                scene.surfaces.sidebar_width,
                CANONICAL_DESKTOP_SIDEBAR_WIDTH
            );
            assert_eq!(
                scene.surfaces.panel_preferred_height,
                CANONICAL_DESKTOP_PANEL_HEIGHT
            );
            assert_eq!(scene.selected_explorer_row, "workbench.rs");
        }

        let constrained = dark
            .iter()
            .find(|scene| scene.scene == DesktopProofScene::ConstrainedDailyUse)
            .unwrap();
        assert_eq!(constrained.documents, DesktopDocumentSet::OverflowDocuments);
        assert!(constrained.surfaces.force_tab_overflow);

        let modality = dark
            .iter()
            .find(|scene| scene.scene == DesktopProofScene::Modality)
            .unwrap();
        assert!(modality.surfaces.palette_open);

        let utility_scenes = dark
            .iter()
            .filter(|scene| scene.scene == DesktopProofScene::UtilityHierarchy)
            .collect::<Vec<_>>();
        assert_eq!(utility_scenes.len(), 2);
        assert!(utility_scenes.iter().all(|scene| {
            scene.surfaces.side_by_side_split && scene.surfaces.panel_desired_open
        }));

        let survival = dark
            .iter()
            .find(|scene| scene.scene == DesktopProofScene::Survival)
            .unwrap();
        assert!(survival.surfaces.sidebar_desired_open);
        assert!(survival.surfaces.panel_desired_open);
        assert_eq!(
            survival.survival,
            Some(DesktopSurvivalIntent {
                protected_editor_content: CellGrid::new(40, 8),
                sidebar_effectively_open: false,
                panel_effectively_open: false,
                restore_desired_regions_when_space_returns: true,
                restore_without_stealing_focus: true,
            })
        );

        let light = representative_light_desktop_scenarios();
        assert_eq!(light.len(), 3);
        assert_eq!(
            light
                .iter()
                .map(|scene| scene.focus_owner)
                .collect::<Vec<_>>(),
            vec![
                DesktopFocusOwner::Editor,
                DesktopFocusOwner::Panel,
                DesktopFocusOwner::Sidebar,
            ]
        );
        assert!(light.iter().all(|scene| {
            let clauses = scene.constitution_clauses();
            clauses.iter().any(|clause| clause == "Focus grammar")
                && clauses.iter().any(|clause| clause == "Border budget")
        }));
    }

    #[test]
    fn canonical_desktop_project_writer_is_stable_and_complete() {
        let root = tempfile::tempdir().unwrap();
        write_canonical_desktop_project(root.path()).unwrap();
        write_canonical_desktop_project(root.path()).unwrap();

        for document in DesktopDocumentSet::OverflowDocuments.documents() {
            assert_eq!(
                fs::read_to_string(root.path().join(document.relative_path)).unwrap(),
                document.contents
            );
        }
    }

    #[test]
    fn canonical_scene_builds_honest_manifest_context_and_artifact_paths() {
        let scenario = canonical_dark_desktop_scenarios()
            .into_iter()
            .find(|scene| {
                scene.scene == DesktopProofScene::UtilityHierarchy
                    && scene.focus_owner == DesktopFocusOwner::Panel
            })
            .unwrap();
        let context = scenario.review_context("6c0877a9a", "after-r3yq");
        context.validate().unwrap();
        assert_eq!(context.before_commit.as_str(), "6c0877a9a");
        assert_eq!(context.after_commit.as_str(), "after-r3yq");
        assert_eq!(context.cell_grid, CellGrid::new(120, 35));
        assert_eq!(context.scene, "dark-utility-hierarchy-120x35-bottom-panel");
        assert_eq!(context.focus_owner, "bottom-panel");
        assert!(context.references.iter().any(|reference| {
            matches!(reference, ReviewReference::Identifier(value) if value == "#24YA:R2-scripted-state-sequence")
        }));
        assert!(context
            .constitution_clauses
            .iter()
            .any(|clause| clause == "Bottom panel"));

        let step = StepMetadata {
            step_num: 1,
            name: "panel_focused".to_string(),
            description: "Existing UtilityDock terminal owns input".to_string(),
            image_filename:
                "Desktop_Shell_dark-utility-hierarchy-120x35-bottom-panel_01_panel_focused.svg"
                    .to_string(),
        };
        let manifest = ReviewManifest::from_flow(
            "Desktop Shell dark-utility-hierarchy-120x35-bottom-panel",
            "Desktop_Shell_dark-utility-hierarchy-120x35-bottom-panel",
            "Desktop Shell Canonical Review",
            "Semantic fixture",
            context,
            &[step],
        )
        .unwrap();
        assert_eq!(
            manifest.artifacts.markdown,
            "docs/visual-regression/tests/Desktop_Shell_dark-utility-hierarchy-120x35-bottom-panel.md"
        );
        assert_eq!(
            manifest.artifacts.steps[0].svg,
            "docs/visual-regression/screenshots/Desktop_Shell_dark-utility-hierarchy-120x35-bottom-panel_01_panel_focused.svg"
        );
        assert!(manifest.artifacts.steps[0].snapshot_path.ends_with(
            "Desktop Shell dark-utility-hierarchy-120x35-bottom-panel__panel_focused.snap"
        ));

        let flow = scenario.review_flow("6c0877a9a", "after-r3yq").unwrap();
        assert!(flow.review_context.is_some());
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

        let expected = r##"{
  "schema_version": 1,
  "flow_name": "Desktop Shell",
  "category": "Shell",
  "description": "Canonical workbench frame",
  "review_context": {
    "before_commit": "before123",
    "after_commit": "after456",
    "cell_grid": {
      "width": 120,
      "height": 35
    },
    "scene": "desktop-frame",
    "focus_owner": "editor",
    "references": [
      {
        "kind": "identifier",
        "value": "#24YA"
      },
      {
        "kind": "url",
        "value": "https://example.test/ttt-reference"
      }
    ],
    "constitution_clauses": [
      "focus-grammar",
      "border-budget"
    ]
  },
  "artifacts": {
    "output_root": ".",
    "markdown": "docs/visual-regression/tests/Desktop_Shell.md",
    "steps": [
      {
        "step_num": 1,
        "name": "editor_focused",
        "cell_grid": {
          "width": 120,
          "height": 35
        },
        "svg": "docs/visual-regression/screenshots/Desktop_Shell_01_editor_focused.svg",
        "snapshot": "Desktop Shell__editor_focused",
        "snapshot_path": "__EDITOR_SNAPSHOT_PATH__",
        "snapshot_settings": {
          "snapshot_path": "snapshots",
          "prepend_module_to_snapshot": true,
          "snapshot_suffix": null
        }
      },
      {
        "step_num": 2,
        "name": "panel_focused",
        "cell_grid": {
          "width": 120,
          "height": 35
        },
        "svg": "docs/visual-regression/screenshots/Desktop_Shell_02_panel_focused.svg",
        "snapshot": "Desktop Shell__panel_focused",
        "snapshot_path": "__PANEL_SNAPSHOT_PATH__",
        "snapshot_settings": {
          "snapshot_path": "snapshots",
          "prepend_module_to_snapshot": true,
          "snapshot_suffix": null
        }
      }
    ]
  }
}"##
        .replace(
            "__EDITOR_SNAPSHOT_PATH__",
            &expected_default_snapshot_path("Desktop Shell__editor_focused"),
        )
        .replace(
            "__PANEL_SNAPSHOT_PATH__",
            &expected_default_snapshot_path("Desktop Shell__panel_focused"),
        );
        assert_eq!(manifest.to_json().unwrap(), expected);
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
        assert_eq!(manifest.artifacts.output_root, ".");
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
        assert_eq!(
            manifest.artifacts.steps[1].snapshot_path,
            expected_default_snapshot_path("Desktop Shell__panel_focused")
        );
        assert_eq!(
            manifest.artifacts.steps[1].snapshot_settings,
            SnapshotSettings {
                snapshot_path: "snapshots".to_string(),
                prepend_module_to_snapshot: true,
                snapshot_suffix: None,
            }
        );
    }

    #[test]
    fn context_flow_publishes_exact_filesystem_artifacts() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_name = "Integration Flow__first";
        let snapshot_root = output_root.path().join("snapshots");
        let mut settings = isolated_snapshot_settings(&snapshot_root);
        settings.set_prepend_module_to_snapshot(false);
        settings.set_snapshot_suffix("isolated");
        install_approved_snapshot(&settings, snapshot_name, &screen_text);
        let mut flow = VisualFlow::new("Integration Flow", "Review", "Filesystem proof")
            .with_output_root(output_root.path())
            .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
            .unwrap();
        settings.bind(|| {
            flow.step(&buffer, (0, 0), "first", "First captured step")
                .unwrap();
        });
        flow.try_finalize().unwrap();

        let markdown_path = output_root
            .path()
            .join(VISUAL_REGRESSION_TESTS_DIR)
            .join("Integration_Flow.md");
        assert_eq!(
            fs::read_to_string(markdown_path).unwrap(),
            "# Integration Flow\n\n**Category**: Review\n\n*Filesystem proof*\n\n---\n\n## Step 1: first\n\n![first](../screenshots/Integration_Flow_01_first.svg)\n\n*First captured step*\n\n"
        );

        let manifest_path = output_root
            .path()
            .join(VISUAL_REGRESSION_TESTS_DIR)
            .join("Integration_Flow.manifest.json");
        let manifest: ReviewManifest =
            serde_json::from_str(&fs::read_to_string(manifest_path).unwrap()).unwrap();
        assert_eq!(
            manifest.artifacts.output_root,
            path_for_manifest(output_root.path())
        );
        assert_eq!(
            manifest.artifacts.markdown,
            "docs/visual-regression/tests/Integration_Flow.md"
        );
        let snapshot = &manifest.artifacts.steps[0];
        assert_eq!(snapshot.snapshot, "Integration Flow__first@isolated");
        assert_eq!(
            snapshot.snapshot_path,
            path_for_manifest(&snapshot_root.join("Integration Flow__first@isolated.snap"))
        );
        assert_eq!(
            snapshot.snapshot_settings,
            SnapshotSettings {
                snapshot_path: path_for_manifest(&snapshot_root),
                prepend_module_to_snapshot: false,
                snapshot_suffix: Some("isolated".to_string()),
            }
        );
        assert!(Path::new(&snapshot.snapshot_path).exists());

        let svg_path = output_root
            .path()
            .join(VISUAL_REGRESSION_SCREENSHOTS_DIR)
            .join("Integration_Flow_01_first.svg");
        assert_eq!(
            fs::read_to_string(svg_path).unwrap(),
            r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="36" height="36" viewBox="0 0 36 36">
<style>
    .terminal { font-family: 'Courier New', 'Consolas', monospace; font-size: 14px; white-space: pre; }
</style>
<rect width="100%" height="100%" fill="#000000"/>
  <text x="1" y="14" fill="#d8dee9" class="terminal" style="">A</text>
  <text x="10" y="14" fill="#d8dee9" class="terminal" style="">B</text>
  <text x="19" y="14" fill="#d8dee9" class="terminal" style="">C</text>
  <text x="28" y="14" fill="#d8dee9" class="terminal" style="">D</text>
  <text x="1" y="32" fill="#d8dee9" class="terminal" style="">E</text>
  <text x="10" y="32" fill="#d8dee9" class="terminal" style="">F</text>
  <text x="19" y="32" fill="#d8dee9" class="terminal" style="">G</text>
  <text x="28" y="32" fill="#d8dee9" class="terminal" style="">H</text>
  <!-- Cursor indicator -->
  <rect x="0" y="0" width="9" height="18" fill="none" stroke="#ffffff" stroke-width="2" opacity="0.8"/>
</svg>"##
        );
        let docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        assert!(!fs::read_dir(docs_dir)
            .unwrap()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".tmp-")));
    }

    #[test]
    fn context_finalize_surfaces_filesystem_errors_without_manifest() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_root = output_root.path().join("snapshots");
        let settings = isolated_snapshot_settings(&snapshot_root);
        install_approved_snapshot(&settings, "Finalize Error__first", &screen_text);
        let mut flow = VisualFlow::new("Finalize Error", "Review", "Error proof")
            .with_output_root(output_root.path())
            .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
            .unwrap();
        settings.bind(|| {
            flow.step(&buffer, (0, 0), "first", "Captured").unwrap();
        });

        let blocked_docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        fs::create_dir_all(blocked_docs_dir.parent().unwrap()).unwrap();
        fs::write(&blocked_docs_dir, "not a directory").unwrap();

        let error = flow.try_finalize().unwrap_err();
        assert!(matches!(
            error.kind(),
            io::ErrorKind::AlreadyExists | io::ErrorKind::NotADirectory
        ));
        assert!(!output_root
            .path()
            .join(VISUAL_REGRESSION_TESTS_DIR)
            .join("Finalize_Error.manifest.json")
            .exists());
    }

    #[test]
    fn manifest_rename_failure_preserves_existing_bytes_and_cleans_temp_file() {
        let output_root = tempfile::tempdir().unwrap();
        let flow = VisualFlow::new("Atomic Manifest", "Review", "Rename failure witness")
            .with_output_root(output_root.path());
        let docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        fs::create_dir_all(&docs_dir).unwrap();
        let manifest_path = docs_dir.join("Atomic_Manifest.manifest.json");
        let previous_manifest = b"{\"complete\":\"previous\"}\n";
        let replacement_manifest = b"{\"complete\":\"replacement\"}\n";
        fs::write(&manifest_path, previous_manifest).unwrap();

        let error = flow
            .publish_review_manifest_with(replacement_manifest, |temp_path, target_path| {
                // This closure is invoked only after the temporary file has been
                // fully written and synced, immediately before the rename.
                assert_eq!(fs::read(temp_path).unwrap(), replacement_manifest);
                assert_eq!(fs::read(target_path).unwrap(), previous_manifest);
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected rename failure",
                ))
            })
            .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&manifest_path).unwrap(), previous_manifest);
        assert!(!fs::read_dir(docs_dir)
            .unwrap()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".tmp-")));
    }

    #[test]
    fn context_finalize_panics_instead_of_silently_skipping_publication() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_root = output_root.path().join("snapshots");
        let settings = isolated_snapshot_settings(&snapshot_root);
        install_approved_snapshot(&settings, "Context Finalize__first", &screen_text);
        let mut flow = VisualFlow::new("Context Finalize", "Review", "Legacy API misuse")
            .with_output_root(output_root.path())
            .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
            .unwrap();
        settings.bind(|| {
            flow.step(&buffer, (0, 0), "first", "Captured").unwrap();
        });

        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flow.finalize()));
        assert!(panic.is_err());
        let docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        assert!(!docs_dir.join("Context_Finalize.md").exists());
        assert!(!docs_dir.join("Context_Finalize.manifest.json").exists());
    }

    #[test]
    fn context_drop_panics_instead_of_silently_skipping_publication() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_root = output_root.path().join("snapshots");
        let settings = isolated_snapshot_settings(&snapshot_root);
        install_approved_snapshot(&settings, "Context Drop__first", &screen_text);

        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut flow = VisualFlow::new("Context Drop", "Review", "Drop API misuse")
                .with_output_root(output_root.path())
                .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
                .unwrap();
            settings.bind(|| {
                flow.step(&buffer, (0, 0), "first", "Captured").unwrap();
            });
        }));

        assert!(panic.is_err());
        let docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        assert!(!docs_dir.join("Context_Drop.md").exists());
        assert!(!docs_dir.join("Context_Drop.manifest.json").exists());
    }

    #[test]
    fn context_capture_rejects_mismatched_grid_before_snapshot_or_publication() {
        let output_root = tempfile::tempdir().unwrap();
        let mut flow = VisualFlow::new("Mismatched Grid", "Review", "Invalid capture")
            .with_output_root(output_root.path())
            .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
            .unwrap();
        let buffer = Buffer::empty(Rect::new(0, 0, 5, 2));

        let error = flow
            .step(&buffer, (0, 0), "wrong", "Must reject")
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("visual step 1"));
        assert!(error.to_string().contains("5x2"));
        drop(flow);

        assert!(!output_root
            .path()
            .join(VISUAL_REGRESSION_TESTS_DIR)
            .exists());
    }

    #[test]
    fn context_grid_is_checked_for_each_step() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_root = output_root.path().join("snapshots");
        let settings = isolated_snapshot_settings(&snapshot_root);
        install_approved_snapshot(&settings, "Grid Consistency__first", &screen_text);
        let mut flow = VisualFlow::new("Grid Consistency", "Review", "Consistency proof")
            .with_output_root(output_root.path())
            .with_review_context(review_context_with_grid(CellGrid::new(4, 2)))
            .unwrap();
        settings.bind(|| {
            flow.step(&buffer, (0, 0), "first", "Accepted").unwrap();
        });

        let second_buffer = Buffer::empty(Rect::new(0, 0, 4, 3));
        let error = flow
            .step(&second_buffer, (0, 0), "second", "Rejected")
            .unwrap_err();
        assert!(error.to_string().contains("visual step 2"));
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(flow)));
        assert!(panic.is_err());
        assert!(!output_root
            .path()
            .join(VISUAL_REGRESSION_TESTS_DIR)
            .join("Grid_Consistency.manifest.json")
            .exists());
    }

    #[test]
    fn legacy_finalize_and_drop_write_documentation_without_manifest() {
        let output_root = tempfile::tempdir().unwrap();
        let buffer = test_buffer();
        let screen_text = buffer_to_string(&buffer);
        let snapshot_root = output_root.path().join("snapshots");
        let settings = isolated_snapshot_settings(&snapshot_root);
        install_approved_snapshot(&settings, "Legacy Finalize__first", &screen_text);
        install_approved_snapshot(&settings, "Legacy Drop__first", &screen_text);

        let mut finalized =
            VisualFlow::new("Legacy Finalize", "Legacy", "Byte-compatible finalize")
                .with_output_root(output_root.path());
        settings.bind(|| {
            finalized
                .step(&buffer, (0, 0), "first", "Finalized")
                .unwrap();
        });
        finalized.finalize();

        let mut dropped = VisualFlow::new("Legacy Drop", "Legacy", "Byte-compatible drop")
            .with_output_root(output_root.path());
        settings.bind(|| {
            dropped.step(&buffer, (0, 0), "first", "Dropped").unwrap();
        });
        drop(dropped);

        let docs_dir = output_root.path().join(VISUAL_REGRESSION_TESTS_DIR);
        assert_eq!(
            fs::read_to_string(docs_dir.join("Legacy_Finalize.md")).unwrap(),
            "# Legacy Finalize\n\n**Category**: Legacy\n\n*Byte-compatible finalize*\n\n---\n\n## Step 1: first\n\n![first](../screenshots/Legacy_Finalize_01_first.svg)\n\n*Finalized*\n\n"
        );
        assert_eq!(
            fs::read_to_string(docs_dir.join("Legacy_Drop.md")).unwrap(),
            "# Legacy Drop\n\n**Category**: Legacy\n\n*Byte-compatible drop*\n\n---\n\n## Step 1: first\n\n![first](../screenshots/Legacy_Drop_01_first.svg)\n\n*Dropped*\n\n"
        );
        assert!(!docs_dir.join("Legacy_Finalize.manifest.json").exists());
        assert!(!docs_dir.join("Legacy_Drop.manifest.json").exists());
    }

    #[test]
    fn review_context_rejects_empty_required_values() {
        for field in ["before_commit", "after_commit", "scene", "focus_owner"] {
            let mut context = review_context();
            match field {
                "before_commit" => context.before_commit = CommitRef::new("  "),
                "after_commit" => context.after_commit = CommitRef::new(String::new()),
                "scene" => context.scene = String::new(),
                "focus_owner" => context.focus_owner = String::new(),
                _ => unreachable!(),
            }
            assert_eq!(
                context.validate(),
                Err(ReviewContextError::EmptyField(field))
            );
        }

        let mut invalid_grid = review_context();
        invalid_grid.cell_grid = CellGrid::new(0, 35);
        assert_eq!(
            invalid_grid.validate(),
            Err(ReviewContextError::InvalidGrid {
                field: "cell_grid",
                grid: CellGrid::new(0, 35),
            })
        );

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
        empty_reference.references[1] = ReviewReference::url("\t");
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
