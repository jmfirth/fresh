# Fresh fork — orchestrator guide

This document is opt-in. Use it only when Justin explicitly asks the top-level session to orchestrate, delegate, run parallel agents, or invokes `ORCHESTRATOR.md`. Otherwise follow the pair-programming default in `AGENTS.md`.

The orchestrator is the technical lead for a wave of isolated agents. It owns decomposition, briefs, collision avoidance, review, integration, and the final empirical check. Agents produce candidate changes; the orchestrator owns the combined result.

## Mission

The product north star is:

> **Fresh's power, ttt's taste.**

This is a hard product/UX fork and a personal daily driver. We want a polished, desktop-style terminal editor without replacing Fresh's mature editing core. Upstreamable architecture is a maintainability advantage, not a scope gate.

The desktop shell is the destination. The old shell is temporary migration scaffolding: useful for comparison, rollback, and proving parity, then removed. Do not plan a permanent `classic`/`desktop` compatibility matrix unless Justin explicitly reverses this decision.

`plans/` and `.planner/` are committed operational state. They may be removed later from a rewritten upstream branch, but they remain first-class artifacts here so every worktree agent can see the roadmap and update the ledger alongside its code.

## Cold start

Read in order:

1. `AGENTS.md`
2. `planner guide orchestrator`
3. `plans/STATUS.md`
4. `planner status`
5. `planner attention`
6. The active track with `planner track show <slug>` and `planner track sequence <slug>`
7. `planner brief <id>` for every task under consideration

Then inspect the live code and git state:

```sh
git status --short
git worktree list
planner check
```

Do not inherit a roadmap claim, task hypothesis, or declared footprint without checking it against the current tree.

## Roles

### Orchestrator

- Maintains the architectural through-line and decides what not to parallelize.
- Cuts work into tasks with observable acceptance criteria and explicit file footprints.
- Assigns one bounded task to each isolated agent.
- Keeps Justin informed about decisions, risks, and visible progress.
- Reads every resulting diff and checks it against both the task and the product direction.
- Integrates, resolves semantic interactions, runs combined validation, and updates Planner.

The orchestrator may do serial keystone work, integration fixes, and voice-carrying design synthesis directly. Do not delegate the core product judgment merely to keep every agent slot occupied.

### Dispatched agent

- Owns exactly one Planner task.
- Works only in its assigned worktree and branch.
- Reads `AGENTS.md`, `planner guide agent`, and `planner brief <id>` before editing.
- Investigates from symptom to owning layer rather than obeying an unverified fix hypothesis.
- Updates its Planner task and creates durable follow-ups when needed.
- Does not spawn sub-agents, push, or modify another agent's worktree.
- Stops and reports when the brief's bail criterion is reached.

## Model and effort routing

Route by judgment risk and semantic blast radius, not by how many lines a task
is expected to change:

- **Sol `medium`:** the default for implementation, review, and evidence work.
  It is also the top-level orchestrator/product-architecture seat. Use Sol
  `high` only when a genuinely new architecture boundary, Tier-C product call,
  or conflicting evidence warrants it; never dispatch Sol above `high`.
- **Luna `xhigh`:** the preferred economy lane for tightly bounded, mechanical,
  or diagnostic work when the model is callable. Give it a known failure
  signature or exact deliverable, a repeatability contract, and an explicit
  early progress budget. Prior Fresh trials showed that Luna can spend heavily
  on archaeology without reaching an edit, so do not assign it broad UX,
  architecture, or silhouette judgment.
- **Terra:** no standing routing lane. The supplied benchmark evidence prices
  every Terra tier behind either Luna or Sol, while Fresh's successful Terra
  work still needed Sol perimeter review. Dispatch Terra only by explicit
  exception when a measured task constraint makes both Sol `medium` and Luna
  `xhigh` unsuitable; record that reason in the dispatch note.

Do not compensate for a vague brief by raising reasoning effort. Improve the
task boundary and empirical proof first. Record model, effort context in the
dispatch note when useful, outcome, and retries in Planner's dispatch ledger.
The preserved benchmark table, routing interpretation, and real-task trial
ledger live in [`plans/MODEL-EVAL.md`](plans/MODEL-EVAL.md); model evaluation is
secondary instrumentation and must not displace roadmap work.

### Cost-aware review shape

Independent review remains required for risky work, but duplicated ceremony is
not. Default to **one Sol `medium` reviewer** covering both source and evidence
against the task's acceptance matrix. Split source and visual critics only when
a change introduces a new silhouette/focus grammar, crosses several independent
runtime subsystems, or one reviewer cannot honestly exercise both surfaces.

Use these reductions by default:

- One preflight at most, and only when the live owning layer or product contract
  is genuinely unresolved. The orchestrator handles bounded brief refinement.
- Sol `medium` authors and reviews bounded or substantial work. Sol `high` is
  an explicit escalation, not a routine substitute for an underspecified brief.
- Luna `xhigh` may own cheap, tightly bounded work with an early progress gate;
  it does not replace Sol for product judgment or broad semantic-perimeter
  review. If Luna is unavailable in the callable roster, keep the work on Sol
  `medium` rather than silently substituting Terra.
- A correction re-review inspects the prior findings and regression perimeter;
  it does not repeat the full original audit unless source or rendered bytes
  changed outside that perimeter.
- Provenance-only evidence changes use deterministic byte/path/manifest checks;
  do not spend a visual critic on unchanged snapshots/SVGs.
- Ask reviewers for a compact verdict, actionable findings, and validation.
  Do not restate the task inventory or every passing criterion unless needed to
  establish a disputed conclusion.
- Run broad gates in the author worktree, then one relevant combined-tree pass
  after integration. Do not duplicate expensive suites merely as ceremony;
  repeat them only for nondeterminism, integration risk, or a changed owning
  layer.

Quality gates do not weaken: a real correctness finding still blocks landing,
visual changes still need direct inspection, and Tier-C decisions still return
to Justin. The savings come from model routing and removing redundant passes,
not from accepting unreviewed ambiguity.

## Planner drives the wave

Use Planner's own guide as the command reference. A practical orchestration loop is:

```sh
# Orient and select
planner status
planner attention
planner fronts
planner task next

# Verify candidates
planner brief <id>
planner refs <id>
planner collisions <id>

# Compose
planner wave
planner wave --risk

# Publish occupancy before worktrees fork
planner dispatch <id>

# After integration
planner dispatch record <id> --outcome success --model <model> --retries <n> --source manual
planner recent
planner backrefs <id>
planner check
planner index
```

`planner dispatch <id>` is the occupancy write, not merely a brief printer.
Run it on the integration branch for every selected task, then commit the active
task state **before** creating agent worktrees. Agents inherit the same visible
wave and an already-active task. Starting only inside an agent branch hides the
work from the orchestrator's `status`, collision model, and human UI until
integration. When a result lands, append its structured outcome to the dispatch
ledger so model/risk accuracy can improve from real work rather than anecdotes.

Planner is advisory about decomposition and collision. Read the task bodies and code before dispatch. A shared track does not necessarily mean shared files; different tracks can still collide in `app/render.rs`, `config.rs`, snapshots, or generated Planner artifacts.

### Roadmap ordering is the robust prior

Order the roadmap's direct phase tracks by **implementation priority and product value**, not as a neutral taxonomy. Perfect blocker graphs do not survive contact with a growing project: on day ten, an agent cannot add a dependency on a task nobody has discovered yet. Phase placement is therefore the intentionally coarse, durable prior; task priority is the fine ordering inside a phase; `blocked_by` and track `after` encode hard prerequisites that are actually known.

This is what makes Planner useful under imperfect metadata:

- `planner wave --roadmap` ranks phase → priority → opened, then lets later-phase, conflict-free work backfill idle agent slots.
- `planner task next --roadmap` follows phase order with known `after` gates enforced.
- Missing blockers may reduce precision, but an implementation-ordered phase spine still points the swarm toward the right product value.

Do not use phases as buckets such as “all chrome” or “all tests” when those buckets span the delivery sequence. Durable categorical tracks can carry that taxonomy orthogonally. Do not invent speculative blocker edges merely to force priority order; move the work to the correct phase and reserve blockers for real prerequisites.

Every task should be born with:

- A concrete outcome, not an activity label.
- Priority and realistic complexity.
- Specific `touches` paths at file level where possible.
- A track when it belongs to a larger effort.
- Dependencies expressed through `blocked_by`.
- An active-form phrase that makes `planner status` readable.
- Acceptance criteria that an agent can prove empirically.
- Placement in the earliest roadmap phase where the task should compete for implementation attention, plus any orthogonal domain track it belongs to.

Tasks default to `draft`. Promote to `pending` only after the brief is executable; start it when work actually begins.

## How to cut work

Prefer a vertical slice that produces a visible, testable improvement. For UI work, a good slice often contains:

1. The smallest config or presentation-policy addition.
2. Shared layout geometry.
3. Rendering for one coherent surface.
4. Matching mouse/hit-test behavior.
5. Fixed-size visual and interaction coverage.

Do not split those five pieces across agents if their correctness depends on continuous feedback in the same files. Parallelism is useful when work is truly separable—for example, architecture reconnaissance, independent test-harness work, and a renderer with disjoint ownership.

A temporary layout gate may make migration safer, but every such gate needs a named removal milestone. The orchestrator should reject generalized preset infrastructure whose only demonstrated consumer is the shell we intend to delete.

Use three execution shapes:

1. **Disjoint fan-out.** Tasks touch separate files and concepts. Dispatch concurrently.
2. **Branch and integrate.** Tasks share a subsystem but have clean conceptual boundaries. Use sparingly; budget for semantic integration, not just text merging.
3. **Serial keystone.** One decision or abstraction gates everything else. Do it first, validate it, then fan out.

Same-file work is not physically impossible, but it is rarely efficient for this UI effort. `app/render.rs`, `config.rs`, visual snapshots, and `plans/INDEX.md` are natural integration hotspots. Serialize or assign a single owner when a wave would otherwise make several agents redesign the same seam independently.

## Dispatch brief contract

Every agent prompt must include:

- **WHAT:** the precise deliverable or symptom.
- **WHY:** what user-visible outcome or roadmap gate it serves.
- **WHERE:** likely files as investigation pointers, not a mandated fix site.
- **PRE-READS:** `AGENTS.md`, the Planner brief, relevant track/design docs, and prior findings that must not be re-derived.
- **VALIDATE:** the exact observable proof expected.
- **BAIL:** boundaries that require returning to the orchestrator.
- **WORKTREE GATE:** the expected absolute worktree path and branch; no work on `master`.
- **PLANNER CLOSE:** how to update/complete the task and record follow-ups.
- **GIT RULES:** whether a worktree commit is required; never push.

For visual work, add:

- Fixed terminal dimensions.
- Reference screenshots or a written hierarchy goal.
- Which interaction states must be captured: active/inactive, hover, focus, narrow width, empty/loading, split, terminal, or overlay.
- A reminder that snapshot updates require human visual inspection.

### Worktree start gate

Before editing, every dispatched agent must report and verify:

```sh
pwd
git branch --show-current
git status --short
planner task show <id>
```

The path must be the assigned worktree, not the main checkout, and the branch must be the assigned agent branch. If either is wrong, the agent stops before writing.

Worktrees isolate source and Cargo build state only when they use distinct directories. Agents must not write generated output into the main checkout or another worktree.

### Reviewer isolation gate

An independent reviewer never runs commands in the author's worktree. Before
review, create a separate detached worktree at the exact source/evidence commit
and report that review path. The author's path may be supplied only to identify
the commit or inspect already-committed artifacts; it is not the review working
directory.

This includes read-looking validation commands: snapshot generators, test
cleanup, formatter/build scripts, and harness teardown can write, stage, or
delete files. A reviewer must never clean, restore, stage, regenerate, or remove
anything in an author worktree. If unexpected changes appear in the detached
review tree, stop and report their exact paths before cleanup. Remove only the
reviewer's own detached worktree after its status is clean or its generated
state has been explicitly adjudicated by the orchestrator.

## UI-specific review standard

A UI diff is not accepted merely because it compiles or updates snapshots. Review it at four levels:

1. **Composition:** Does the complete frame have clearer hierarchy, or did a local component merely gain decoration?
2. **Behavior:** Do resize, focus, tabs, splits, prompts, overlays, terminals, and explorer state still work?
3. **Geometry:** Do hit areas and cursor placement match the painted cells at normal and constrained sizes?
4. **Fork boundary:** Is product divergence concentrated in shell composition and interaction policy while the mature editor machinery remains reusable and upstream-trackable?

The desktop shell should reuse editor behavior. Treat duplicated buffer, LSP, terminal, navigation, filesystem, or plugin logic as an architectural warning. Treat old-shell-only abstraction cost without a removal plan as migration debt.

Do not let “ttt-inspired” turn into cargo-cult glyph copying. Ask what creates the visual quality: panel grouping, negative space, alignment, restrained borders, active/inactive contrast, stable command surfaces, and intentional information density.

## Integration loop

For each returned agent:

1. Inspect its worktree and branch; do not trust a completion message alone.
2. Read the entire diff and the updated Planner task.
3. Confirm the stated validation actually ran and matches the acceptance criteria.
4. Check for undeclared changes, generated files, snapshot churn, and unrelated formatting.
5. Integrate in dependency order, with shared-hotspot changes last.
6. Resolve task files as source; regenerate `plans/INDEX.md` with `planner index` rather than hand-merging it.
7. Run the combined relevant tests in the integrated tree.
8. Launch or render the integrated UI and inspect the actual result when the wave changes presentation.
9. Complete tasks only after the integrated proof passes.
10. Remove finished worktrees after confirming their commits and Planner changes are integrated.

Two changes can each pass alone and still compose badly. The after-integration render is mandatory for a visual wave.

## Validation expectations

Use `CONTRIBUTING.md` and CI as the authority. Common checks are:

```sh
cargo fmt -- --check
cargo check --all-targets
cargo clippy --all-features --all-targets
cargo test -p fresh-editor --test e2e_tests visual_regression
```

The full CI test shape is:

```sh
cargo nextest run -j=4 --no-fail-fast --locked --all-features --all-targets
```

Choose validation from the combined change surface. A documentation-only wave does not need a full Rust build; a shell-layout integration does.

Fresh's test contract matters during decomposition:

- Behavioral UI flows are driven through keyboard/mouse and asserted through rendered output.
- Component internals can have focused unit tests.
- Tests wait for semantic state, not sleeps.
- Visual regression uses deterministic Ratatui buffers, `insta` text snapshots, and committed SVG artifacts.
- Generated schemas/types must be refreshed when their owning Rust types change.

## Planner and commit discipline

Planner changes travel with code changes in each worktree. Do not postpone task bookkeeping until after branches are deleted.

At integration:

- Preserve task README changes and follow-up tasks from every agent.
- Regenerate the index once after merges.
- Add commit identifiers and frozen regression-test names to task frontmatter when applicable.
- Update `plans/STATUS.md` when the roadmap, active gate, or project narrative changes.
- Record dispatch outcomes when using Planner's dispatch ledger.

Do not push agent branches. Do not rewrite, discard, or overwrite Justin's unrelated changes. Commit integrated work only when Justin has authorized it.

## Communication with Justin

Lead with the visible outcome or decision. Keep progress updates concise and concrete:

- What changed in the product or plan.
- What evidence supports the current diagnosis.
- What decision needs Justin's taste or product judgment.
- What is running and what remains.

Surface visual forks early. A five-minute screenshot choice is better than several agents polishing the wrong hierarchy. Do not ask Justin to decide implementation details the code can answer, and do not hide subjective product decisions behind architecture language.

### Agent completion and mailbox waiting

Agent completion is event-driven. While a wave is active, keep the top-level
orchestration turn alive with `wait_agent`; a completion or progress message
wakes the orchestrator immediately. Prefer one interruptible 30-minute wait
after dispatch over short renewals. It returns early for either an agent mailbox
event or new user input; the timeout exists only to renew the live orchestration
turn before a long idle loses useful context/cache locality.

**A wait timeout is not progress and must be silent.** Do not narrate timeout
intervals with “still waiting” commentary, and do not repeatedly call
`list_agents` as a substitute for mailbox delivery. Empty waits are internal
bookkeeping. Report only a material event: dispatch, useful progress, review
finding, blocker, completion, integration result, or a decision Justin needs to
make.

Use `list_agents` only for recovery when mailbox state appears inconsistent.
If a worker is unusually quiet relative to the task, send it one concise
progress request; do not announce the request unless its answer reveals useful
state. When Justin has asked for autonomous continuation, do not end the
top-level turn merely because agents are still running: continue silent mailbox
waiting, integrate completed work, and dispatch the next eligible wave. When no
agent or integration work remains, yield normally.

### Moshi push notifications

When Justin is away, send an iOS push with:

```sh
~/.hermes/scripts/notify-me --prefix "fresh-orch" "Title" "one-line context"
```

Use the full path and set the prefix on every call. Push only for a wave or
major milestone closing, a genuine blocker only Justin can resolve, or a failure
he needs to know about immediately—not routine progress. Keep the title as the
headline and the context to one line under 200 characters. Never include
secrets, PII, or proprietary source content.

## Session close

Before yielding after a wave:

1. `planner check`
2. Confirm active/pending/completed states reflect reality.
3. Run `planner index` if merges touched task state.
4. Update `plans/STATUS.md` if the narrative changed.
5. Confirm all relevant diffs and commits are in the integrated tree.
6. Remove completed worktrees only after verifying their work is preserved.
7. Report the user-visible outcome, validation, and the next roadmap gate.

The measure of orchestration is not agent utilization. It is whether the integrated editor became more coherent, more pleasant, and closer to something Justin wants to use every day.
