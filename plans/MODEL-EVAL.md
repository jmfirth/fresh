# Model routing and effort evaluation

This is a secondary operational ledger. The product roadmap remains the work:
**Fresh's power, ttt's taste.** Model evaluation must ride real roadmap tasks;
never create benchmark theater, duplicate implementation, or delay a product
wave merely to collect cleaner model data.

## Current routing defaults

- **GPT-5.6 Sol:** `medium` is the default for authorship, review, and the
  top-level product/architecture seat. Escalate a concrete task to `high` only
  for a new architecture boundary, Tier-C product judgment, or conflicting
  evidence; never use Sol above `high`.
- **GPT-5.6 Luna:** `xhigh` is the preferred economy lane for tightly bounded,
  mechanical, or diagnostic work when callable. Require an exact deliverable,
  a repeatability contract, and an early progress budget; prior Fresh trials
  still rule it out for broad architecture, UX, and silhouette judgment.
- **GPT-5.6 Terra:** no standing routing lane. At every supplied benchmark
  point, Luna or Sol offers more intelligence for no greater cost or comparable
  intelligence for less. Use Terra only by explicit exception when a measured
  constraint makes both Sol `medium` and Luna `xhigh` unsuitable, and record
  that constraint in the dispatch ledger.

Escalate by judgment risk and semantic blast radius, not line count. Record the
model, effort, reported tokens/cost when available, elapsed time when useful,
retries, independent-review findings, and final acceptance in Planner's
dispatch ledger and this file when the result materially changes routing.

## Current Pareto reference

Justin supplied this per-task chart on 2026-07-23. It is preserved verbatim as
the current routing evidence and has not been independently verified in this
repository.

| Model | Effort | CostPerTaskUSD | IntelligenceIndex |
|---|---|---:|---:|
| GPT-5.6 Luna | Low | 0.040 | 33 |
| GPT-5.6 Luna | Medium | 0.055 | 38 |
| GPT-5.6 Luna | High | 0.090 | 46 |
| GPT-5.6 Luna | High+ | 0.135 | 49 |
| GPT-5.6 Luna | Max | 0.210 | 50 |
| GPT-5.6 Terra | Low | 0.100 | 40 |
| GPT-5.6 Terra | Medium | 0.145 | 45 |
| GPT-5.6 Terra | High | 0.235 | 48 |
| GPT-5.6 Terra | High+ | 0.340 | 51 |
| GPT-5.6 Terra | Max | 0.550 | 54 |
| GPT-5.6 Sol | Low | 0.200 | 49 |
| GPT-5.6 Sol | Medium | 0.320 | 53 |
| GPT-5.6 Sol | High | 0.450 | 56 |
| GPT-5.6 Sol | High+ | 0.650 | 58 |
| GPT-5.6 Sol | Max | 1.000 | 59 |
| GPT-5.5 | Low | 0.190 | 43 |
| GPT-5.5 | Medium | 0.350 | 49 |
| GPT-5.5 | High | 0.700 | 53 |
| GPT-5.5 | High+ | 0.850 | 55 |

The meaningful result is dominance, not a subjective quality claim: at every
Terra point, Luna or Sol offers either more intelligence at no greater cost or
the same intelligence for less. Terra therefore has no default routing role.
The operative roster uses Luna `xhigh` as the cheap bounded-work lane and Sol
`medium` for substantive work. Fresh's failed or rework-heavy Luna trials still
justify strict scope and an early progress gate; they do not create a reason to
pay the Terra premium by default.

## Earlier Agentic Index reference (superseded)

Justin supplied this table on 2026-07-23. It is preserved verbatim as routing
evidence and has not been independently verified in this repository. `CostUSD`
is the chart's benchmark cost, not a claim about the cost of one Fresh task.

| Model | Setting | CostUSD | IndexScore |
|---|---:|---:|---:|
| GPT-5.6 Luna | Light | 120 | 42 |
| GPT-5.6 Luna | Medium | 160 | 38 |
| GPT-5.6 Luna | High | 200 | 59 |
| GPT-5.6 Luna | Extra High | 300 | 70 |
| GPT-5.6 Luna | Ultra | 420 | 75 |
| GPT-5.6 Luna | Max | 500 | 72 |
| GPT-5.6 Terra | Medium | 320 | 54 |
| GPT-5.6 Terra | High | 460 | 64 |
| GPT-5.6 Terra | Extra High | 650 | 70 |
| GPT-5.6 Terra | Ultra | 950 | 78 |
| GPT-5.6 Terra | Max | 1850 | 79 |
| GPT-5.6 Sol | Light | 520 | 59 |
| GPT-5.6 Sol | Medium | 720 | 68 |
| GPT-5.6 Sol | High | 1050 | 74 |
| GPT-5.6 Sol | Extra High | 1450 | 77.5 |
| GPT-5.6 Sol | Ultra | 2500 | 80 |
| GPT-5.5 | Light | 500 | 46 |
| GPT-5.5 | Medium | 600 | 58 |
| GPT-5.5 | High | 950 | 72 |
| GPT-5.5 | Ultra | 1700 | 76.5 |
| Claude Opus 4.8 | Medium | 1050 | 67 |
| Claude Opus 4.8 | Max | 2500 | 72.5 |
| Claude Fable 5 | Single | 3700 | 77.5 |
| Gemini 3.1 Pro Preview | High | 650 | 43 |

### Routing interpretation

- Luna `xhigh` is the chart's standout bounded-work value point: 70 at 300.
- Luna `ultra` is the anomaly worth testing: 75 at 420, above Sol `high`'s 74
  at 1050 and near Terra `ultra`'s 78 at 950.
- Terra `xhigh` ties Luna `xhigh` on aggregate score at more than twice the
  listed cost. Historical Fresh success remains useful evidence of capability,
  but does not establish a standing lane at that premium.
- Sol `high` is the architecture/review knee. Higher Sol efforts are prohibited
  here because their chart gains are small relative to cost.
- Aggregate solve score does not measure product taste, architectural judgment,
  failure severity, or whether green authored tests omitted the dangerous case.
  Independent review remains part of the router.

## Real-task trial ledger

### #SF7T — visual review-pack manifests

**Luna `high` initial author — completed**

- Commit: `83dea49fc39c62f7a2f28daa9351e8d72e6daecd`
- Reported tokens: 152,134
- Authored validation: 8 focused tests, fmt, diff check, Planner check
- Local quality: small readable footprint, deterministic serialization, useful
  pure tests, no baseline churn
- Independent Sol `high` result: `REWORK`
- Review findings: grid claim was not typed or checked against the captured
  buffer; manifest failures were swallowed and could partially publish; actual
  snapshot path was absent; tests did not exercise filesystem emission or prove
  legacy behavior; schema/version and machine-facing types were underspecified.
- Interpretation: strong bounded implementation, incomplete auditability and
  semantic-perimeter reasoning. Independent review was necessary.

**Luna `ultra` review rework — completed, independent re-review pending**

- Session: `019f8ddc-7051-7d62-b3bc-b1a4ec6812f9`
- Commit: `ee9bbfb2c`
- Reported tokens: 415,638
- Result: added typed geometry, per-capture grid validation, fallible
  finalization, atomic manifest-file publication, explicit snapshot paths,
  schema versioning, typed references, and isolated filesystem tests.
- Limitation reported by the author: publication of the manifest itself is
  atomic, but the Markdown/SVG/snapshot artifact set is not one cross-file
  transaction.
- Efficiency observation: the run spent substantial time investigating
  `insta` internals and consumed 2.7x the initial High pass's tokens. Assess
  correctness separately from throughput in the independent re-review.
- Independent Sol `high` result: `REWORK`. The typed grid, schema, stronger
  references, deterministic artifacts, filesystem coverage, and legacy bytes
  were materially improved, but three perimeter gaps remained: a
  review-context flow could still silently use legacy `finalize`/Drop and leave
  an incomplete pack; the claimed snapshot path ignored the Insta settings
  active during capture; and the atomic-publication failure test never reached
  the temp-write/rename boundary.
- Routing consequence: the remaining bounded correction moved to Terra
  `xhigh`; Luna Ultra does not receive another iteration on this task.
- Terra `xhigh` correction: commit `42bbc10e9`, independently reviewed `PASS`.
  It made context-bearing finalize/Drop misuse fail loudly without double-panic,
  captured the actual active Insta path/settings per step, and exercised a
  post-temp-write rename failure that preserves the old manifest and cleans up
  the temporary file. Both focused configurations passed 16/16. Terra token
  and wall-time figures were not surfaced, so no numerical efficiency claim is
  made; qualitatively it closed the bounded perimeter in one correction pass.
- Combined-tree validation then found one integration-harness miss: two shared
  helper tests hardcoded the `e2e_tests` crate name and failed when compiled
  under `layout_geometry`. Terra corrected the class in `7ae8ec3fd` by deriving
  and exactly asserting the active integration-crate/module path. This raised
  the task to three rework attempts and reinforces that isolated authored tests
  and independent source review do not replace composition gates.
- This remains a targeted Ultra experiment. Luna `xhigh` is no longer a default
  after the subsequent #R3YQ trial repeated the same latency pattern.

## Evaluation rule

After roughly ten accepted implementation tasks—or earlier if a severe pattern
is obvious—compare:

1. First-pass acceptance versus rework.
2. Number and severity of independent-review findings.
3. Whether misses were local coding errors or broader semantic/judgment errors.
4. Retries and orchestrator integration effort.
5. Wall time and reported tokens/cost where available.
6. Cost per accepted change, not benchmark score or authored-test greenness.

Change routing only when real-task evidence is strong enough to outweigh one
task's variance. Do not hold the Fresh roadmap open waiting for ten perfect
samples.

## Superseded Terra-first routing trial — 2026-07-23

The first session consumed roughly 70% of the weekly subscription allowance in
about 14 elapsed hours. The quality was high, but the stack overused Sol for
implementation, duplicate preflights, source review, and visual review after the
core architecture and product contracts were already ratified.

The session temporarily adopted this rule:

- Spawned Sol is escalation-only; the top-level Sol orchestrator retains product
  and architecture judgment.
- Terra `high` is the default bounded reviewer and visual/evidence critic. It
  may author only a small mechanical trial with tight proof until Fresh-specific
  evidence justifies broader development use.
- Terra `xhigh` is the default substantial developer and owns broad cross-layer
  implementation plus high-blast-radius review. #8YZW is positive evidence for
  this route; Terra `high` has no comparable Fresh authorship result yet.
- One combined Terra review is the default. Separate source and visual reviewers
  require a concrete independence or workload reason.
- Scoped correction and provenance reviews do not repeat unchanged audits.

The experiment worked: #8YZW and #QPSD both reached accepted outcomes through
Terra-authored work plus independent review. Justin then retired the route in
favor of Sol `medium` as the default. The result is evidence about Terra's
capability, not a reason to keep a parallel model-routing policy alive. The
current defaults above are authoritative; retain this section only as the
historical trial record.

### #R3YQ — canonical desktop-shell review fixture

**Luna `xhigh` initial author — abandoned before edits**

- Session: `019f8f0f-beb8-7eb0-a480-326d3a51825f`
- Reported tokens: 181,944
- Result: extensive repository and harness investigation, but no worktree
  changes before interruption.
- Routing consequence: the task moved to Sol `high`. Together with #SF7T, this
  is sufficient evidence that Luna is not an overnight implementation default
  for this repository yet, even on bounded deterministic test infrastructure.
  Reconsider only with a much smaller mechanical task and a strict early
  progress budget.

**Sol `high` takeover — accepted after two review corrections**

- Commits: `8f6df2ee3`, `ec4b3b4e2`, `76450da5c`
- Result: reusable 12-scene canonical fixture contract and public-flow
  witnesses, with no premature desktop snapshot/SVG baselines.
- Independent review caught false-positive explorer/split/status witnesses and
  a roadmap-order coupling between panel/sidebar survival. Both classes were
  corrected; the integrated canonical suite passes 8/8 and the shared helper
  suite 19/19.
- Interpretation: Sol reached concrete implementation and an accepted product
  boundary where Luna did not, but still benefited materially from adversarial
  review. Model tier does not replace proof design.

### #732W — bottom-panel presentation state

**Terra `xhigh` author — accepted after three review corrections**

- Commits: `df04cb238`, `7e1f381b7`, `4f20e274e`, `ed25215da`
- Result: per-window desired/effective panel policy, geometry pruning without
  tree/PTY destruction, persistence, focus-safe collapse/reveal, singleton
  utility routing, preferred-row resizing, and symmetric terminal focus
  transitions.
- Independent Sol `high` preflight shaped the initial design, then review found
  MRU bypasses, plugin reveal/maximize/resize seams, and two key-context
  asymmetries. Terra corrected each class with real-action probes; integrated
  validation passes 47 geometry tests, 3,017 library tests, the canonical 8/8
  fixture, and web-scene parity.
- Interpretation: Terra handled a broad cross-layer implementation coherently,
  but accepted quality still depended on repeated Sol perimeter review. Route
  similarly stateful interaction work as Terra-author/Sol-review, budgeting
  review iterations rather than assuming first-pass closure.

### #ETV8 — first coherent desktop workbench frame

**Sol `high` author — accepted after three independent-review corrections**

- Result: the desktop-default shell now composes the continuous sidebar,
  semantic compact tabs, priority status, centered modal Quick Open, responsive
  survival, and structural focus grammar through shared TUI/mouse/PTY/web
  geometry. The permanent 12-scene pack passed visual review at 19/20.
- Review value: the initial authored gates were green, but independent source
  and visual review found same-frame geometry hybridity, incomplete palette
  modality, invisible/color-only focus cues, clipped-action hit mismatches,
  web semantic overrun, and several non-discriminating witnesses. Three bounded
  correction rounds closed the classes; final source review found no correctness
  blocker and combined-tree gates passed.
- Interpretation: Sol was effective on the architecture-heavy vertical slice,
  but frontier authorship did not replace adversarial review or direct visual
  inspection. Budget explicit source + visual critics for future shell slices;
  treat authored-test greenness as the start of acceptance, not its end.

### #8YZW — terminal-first desktop bottom panel

**Terra `xhigh` author — accepted after one proof-only review correction**

- Result: role-aware UtilityDock presentation with a fixed cached action rail,
  nondestructive collapse, exact PTY/pointer geometry, native-web action parity,
  and a canonical plus pointer-driven visual pack. Independent visual review
  passed at 19/20.
- Independent source review found no production-code defect in the first source
  commit. It did find five acceptance witnesses that were too weak or absent:
  new-terminal identity across survival, editor-focused collapse, real PTY drag
  agreement, boundary mouse forwarding, and browser action execution. Terra
  added discriminating end-to-end proofs in one correction; final source review
  passed.
- Interpretation: the Terra-author/Sol-review route was materially more
  efficient here than using Sol for both authorship and repeated correction.
  The bounded architecture contract let Terra deliver coherent production code
  on its first pass, while Sol added value at the proof perimeter.
