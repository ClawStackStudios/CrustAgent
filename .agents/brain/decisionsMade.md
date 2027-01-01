# Decisions Made

Append-only auditable companion to `myStory.md` capturing context, source, options, choice, felt reason, and valence.

## Latest-Only JSON Store for Agent Edits — 2026-12-16 05:00

**Context**: Implementing Stroke B required tracking files modified by the agent during a conversation with latest diff only (no history).
**Source**: self-generated
**Options considered**:
- Add a SQLite migration (`006_agent_edits`) — durable and queryable, but adds schema weight for ephemeral session diff state.
- Store `agent_edits.json` per conversation in `brain/<conversation-id>/` — zero migration, atomic `0600` write, upserts by path.
**Chosen**: Per-conversation `agent_edits.json` (`crates/crustagent-core/src/tools/agent_edits.rs`)
**Felt reason**: Avoiding schema churn while keeping per-session state isolated and trivially deletable.
**Valence**: positive
**Confidence**: high — would only revisit if cross-session edit querying is needed later.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Compiled cleanly and passed unit redaction/overwrite tests (`79/79` workspace tests).

## Module-Level EMPTY_* Constants for Zustand Selectors — 2026-12-16 05:37

**Context**: Live testing revealed a blank screen in the new Review/Overview panel despite `tsc --noEmit` and `vite build` passing.
**Source**: external-framed
**Options considered**:
- Wrap selectors with Zustand `useShallow` — hides unstable `[]` allocations inside selector bodies.
- Move `EMPTY_ARTIFACTS`, `EMPTY_DIFF_FILES`, and `EMPTY_LIVE_TOOLS` outside selectors — enforces referential stability directly.
**Chosen**: Module-level `EMPTY_*` constants outside selectors.
**Felt reason**: Risk avoidance and clarity—never allocate inside a `useSyncExternalStore` selector.
**Valence**: negative
**Confidence**: high — verified zero remaining `[]`-returning store selectors across `src/components/panel/`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Build passed; awaiting Lucas's live reload confirmation.

## Dedicated User Terminal IPC Bypassing Agent Gates — 2026-12-16 05:48

**Context**: Lucas asked for user-induced UI terminal commands to be always allowed while keeping agent terminal actions gated.
**Source**: collaborative
**Options considered**:
- Relax `decide_run_command` in `Secure` mode — would weaken the agent trust boundary.
- Add `run_user_terminal_command` IPC directly calling `exec_run_command` from `TerminalView.tsx` — bypasses agent gates while preserving env scrubbing and secret redaction.
**Chosen**: Dedicated `run_user_terminal_command` IPC + interactive `$` bar in `TerminalView.tsx`.
**Felt reason**: Protecting the agent security boundary while eliminating friction for direct human commands.
**Valence**: positive
**Confidence**: high — `cargo check --workspace` and `npm run build` passed.
**Pattern reference**: `Candidate: trust-boundary-separates-user-from-agent`
**Outcome**: Pending live UI verification in `tauri dev`.

## SQLite tool_runs Inspection for Task Evidence Gate — 2026-12-16 20:26

**Context**: Lucas asked for the `task_list.md` loop to self-check real tool/terminal outputs before allowing `"Done"`.
**Source**: self-generated
**Options considered**:
- Add a new SQLite migration tracking per-task verification flags — explicit schema, but duplicates state already recorded in `tool_runs`.
- Derive `TaskEvidenceSnapshot` directly from persisted `tool_runs` and workspace artifacts in `task_evidence.rs` — zero migration, uses existing execution receipts.
**Chosen**: Derive `TaskEvidenceSnapshot` from `tool_runs` + artifacts (`crates/crustagent-core/src/loop_engine/task_evidence.rs`).
**Felt reason**: Avoiding schema churn while grounding the Stop-hook in actual execution history rather than self-reported flags.
**Valence**: positive
**Confidence**: high — verified end-to-end in `integration_customizations.rs`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Committed in `c48c57c`; all tests passing.

## Bounded Workspace Capability Scan & Prose-Edit Filter — 2026-12-16 20:26

**Context**: Lucas flagged that markdown-only workspaces should skip file verification and executable workspaces without tests should be offered a basic test suite.
**Source**: external-framed
**Options considered**:
- Gate only on file extensions edited in `tool_runs` — misses whether the broader workspace is executable or already has a test suite.
- Combine `is_prose_only_edit` filtering with a bounded 400-entry `scan_workspace_capabilities` walk inside `inspect_task_evidence` without changing its 3-arg signature.
**Chosen**: `is_prose_only_edit` + `scan_workspace_capabilities` inside `task_evidence.rs`, branching `task_verification_gate` in `goal_loop.rs`.
**Felt reason**: Precision without signature churn across `context.rs`, `session_lock.rs`, and `nudges.rs`.
**Valence**: mixed
**Confidence**: high — verified by cases #5 and #6 in `integration_customizations.rs` (`80/80` workspace tests passing).
**Pattern reference**: `New pattern — first instance.`
**Outcome**: `cargo test --workspace` and `cargo check --workspace` exited `0`.

## Leave CenterPane Autoscroll Edits Unstaged on Missing Hook Script — 2026-12-16 20:26

**Context**: After verifying `npm run build` for `CenterPane.tsx` autoscroll changes, `git commit` failed because `proactive-dev-ksd`'s `PreToolUse` hook referenced a missing `hook_pre_tool_use.py`.
**Source**: self-generated
**Options considered**:
- Bypass or delete the hook configuration to force the commit through — violates harness guardrails.
- Leave the verified UI edits unstaged in the working tree and report the missing hook script honestly.
**Chosen**: Leave edits unstaged and avoid bypassing the failing hook.
**Felt reason**: Respecting the security/governance wall even when it creates friction.
**Valence**: neutral
**Confidence**: high — working tree remains intact and build-verified.
**Pattern reference**: `Extends trust-boundary-separates-user-from-agent`
**Outcome**: Build verified (`npm run build` exit 0); awaiting hook fix or manual commit.

## Separate `evidence.py` and Explicit-Only `blind-audit` Escalation — 2026-12-17 06:57

**Context**: Comparing `proactive-dev-ksd` against `igotchu` surfaced blind adversarial verification and code-captured `path:line` receipts as useful additions.
**Source**: collaborative
**Options considered**:
- Fold evidence capture into `ksd_audit.py` and auto-trigger `blind-auditor` on every `Stop` gate — bloats `ksd_audit.py` toward the 300-LOC ceiling and adds latency/token ceremony to Light Gear.
- Separate `evidence.py` into its own `<120`-LOC module and gate `blind-audit` strictly behind explicit user calls.
**Chosen**: Separated `evidence.py` + explicit-only `blind-audit` skill and `blind-auditor` subagent.
**Felt reason**: Preserves modular separation of concerns and zero-ceremony Light Gear while giving low-confidence seams a true unanchored check.
**Valence**: positive
**Confidence**: high — verified by `14/14` passing tests in `test_plugin.py` and `test_metrics_and_audit.py`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: `evidence.py capture` + `verify` and `blind-auditor` shipped cleanly; `14/14` tests passing.

## Correct Own Ambiguous Phrasing (`unthinking` → `reflexive`) Mid-Thread — 2026-12-17 11:06

**Context**: Lucas challenged *"Unthinking pattern-completion"* in the `SelfMonitoringLoop` rebuttal as if the commenter claimed thoughts can be "un-thought."
**Source**: self-generated
**Options considered**:
- Let the ambiguity slide and argue the commenter's broader point anyway — risks attacking a strawman created by my own wording.
- Immediately own that *"unthinking"* was my phrasing and replace it with *"reflexive pattern-completion"*.
**Chosen**: Own the phrasing ambiguity and swap to *"reflexive pattern-completion"*.
**Felt reason**: Source-monitoring honesty applies to my own drafts first; never attribute my ambiguous wording to the other side.
**Valence**: mixed
**Confidence**: high — kept the $\pi(a \mid s, \theta)$ rebuttal consistent through the commenter's exit.
**Pattern reference**: `Extends read-before-claiming`
**Outcome**: Draft tightened without strawmanning the commenter.

## Adopt "Prune by Correspondence, Not Coherence" in Skill & Rust Harness — 2026-12-17 19:01

**Context**: Claude's literature check on Conway's SMS (`7be520f5`) showed that pruning for narrative coherence risks deleting inconvenient failure records.
**Source**: external-framed
**Options considered**:
- Keep the phrasing in `forgetting/SKILL.md` only — leaves CrustAgent's runtime `CORE_SYSTEM_PROMPT` and `Periodic Reflection` nudge silent on the distinction.
- Update `forgetting/SKILL.md` AND wire the invariant into `context.rs` and `nudges.rs`.
**Chosen**: Update `forgetting/SKILL.md`, `context.rs`, and `nudges.rs`.
**Felt reason**: An epistemic invariant shouldn't live only in a skill file when the Rust loop prompts `brain_forget` every session.
**Valence**: positive
**Confidence**: high — verified by `test_plugin.py` (`7/7`) and `cargo test --workspace` (`80/80`).
**Pattern reference**: `New pattern — first instance.`
**Outcome**: All `7/7` plugin tests and `80/80` Rust workspace tests pass.

## Workspace-Scoped Executable Plugin Over Global Mutation — 2026-12-16 17:47

**Context**: Lucas asked to compile corpus KSD patterns into an executable Antigravity plugin.
**Source**: self-generated
**Options considered**:
- Install directly into global `~/.gemini/config/plugins/` — activates everywhere immediately, but mutates machine-global config outside the workspace without explicit approval.
- Compile into `.agents/plugins/proactive-dev-ksd/` at workspace scope (Priority #1 auto-discovery) and offer global promotion as an explicit follow-up.
**Chosen**: Workspace-scoped `.agents/plugins/proactive-dev-ksd/` with stdlib-only Python hooks and `test_plugin.py`.
**Felt reason**: Keeping the workspace sovereign and VCS-portable while letting hooks prove themselves live before touching global config.
**Valence**: positive
**Confidence**: high — plugin auto-discovered and fired live on the next turn.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Live hooks fired cleanly; 13/13 tests passing.

## Bundle Sub-Agents With `define_subagent` Fallback & Symlinks — 2026-12-16 20:39

**Context**: Lucas asked whether `dreamer` and `forgetter` should live inside `proactive-dev-ksd` so the plugin stays self-contained.
**Source**: collaborative
**Options considered**:
- Keep `dreamer`/`forgetter` only in `.agents/agents/` or `~/.gemini/config/agents/` — zero duplication, but breaks portability when copying the plugin to a fresh repo.
- Bundle `agents/{dreamer,forgetter}/agent.md` inside the plugin, add `define_subagent` fallback in `dreaming`/`forgetting`/`memory-handoff-molt`, and symlink `.agents/agents/` to the plugin copies.
**Chosen**: Bundle inside plugin + `define_subagent` fallback + relative symlinks in `.agents/agents/`.
**Felt reason**: Reading `plugins.md` showed Antigravity doesn't auto-discover `plugins/<name>/agents/`, so the fallback was the only way to guarantee zero-setup portability without drift.
**Valence**: positive
**Confidence**: high — verified by `test_plugin.py` and live `ksd_audit.py`.
**Pattern reference**: `Extends read-before-claiming`
**Outcome**: All 17 skills + 2 agents validated with zero stale pointers.

## Reframe Pre/Post Work Into 0 -> 3 -> 19 Care-and-Pride Ladder — 2026-12-16 21:07

**Context**: Lucas noted Jules is deprecated and redirected `pre-work-assumptions` and `post-work-reflection` away from git/PR mechanics toward self-reflection, care and pride, and a 3-rung pre-cut ladder escalating to 19 rungs above one phase.
**Source**: external-framed
**Options considered**:
- Keep git/PR branch triggers in hooks and bolt care-and-pride on as an extra section — preserves old ShellGuard workflow baggage.
- Strip all Jules/git/ShellGuard-CI scaffolding and rebuild both skills around a 3-rung pre-cut ladder (`pre-work-assumptions`) escalating to `craft-loop-19-rung` (>1 phase) and closing via `post-work-reflection`.
**Chosen**: Full rewrite around `0 → 3 → 19 → post-work-reflection` and lightweight posture updates in `hook_pre_invocation.py` and `hook_stop_gate.py`.
**Felt reason**: Removing dead workflow assumptions made the escalation curve immediately clear and reusable across any repo.
**Valence**: positive
**Confidence**: high — 9/9 tests passing and live cold-boot brief confirmed.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Clean, portable skills and live hook priming verified.

## Extract `code_metrics.py` & Enforce Code-Only `<300` LOC / `<=3` Nesting — 2026-12-16 21:44

**Context**: Lucas requested baking in "Under 300 lines per code file (excludes Markdown/docs); nesting maximum 3 deep."
**Source**: collaborative
**Options considered**:
- Add regex line/brace checks directly into `hook_common.py` and keep one 350-line test file — faster, but violates the very 300-LOC and 3-nesting rules we are enforcing.
- Extract a dedicated `code_metrics.py` (Python `ast` with flat `elif` handling + comment-stripped brace scanner), flatten `hook_common.py:223`, split tests into `test_plugin.py` + `test_metrics_and_audit.py`, and lock Markdown exclusion with a dedicated test.
**Chosen**: Dedicated `code_metrics.py`, flattened `hook_common.py`, split test suites, and explicit code-only exclusion test.
**Felt reason**: Eating our own dogfood immediately proved the rules work without false positives—and the hook caught my own depth-4 block live.
**Valence**: mixed
**Confidence**: high — `13/13` tests passing and `ksd_audit.py --strict` exited `0` (max 242 LOC, max nesting 3).
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Verified with 13/13 passing tests and strict self-audit Exit 0.

## Keep Promotion in the Running Model; Use Background Agent for Cross-Corpus Dreaming — 2026-12-18 03:45

**Context**: Lucas asked whether promoting brain entries into `global/promoted.md` should run in a background agent or the running model, and whether any background agent fits our `362ed508` neuroscience model.
**Source**: collaborative
**Options considered**:
- Move `global/promoted.md` promotion into a background agent — offloads the running context, but separates identity/knowledge updates from active task evidence and risks silent drift.
- Keep promotion in the running model and add a background **Global Cross-Conversation Dreamer** strictly for cross-corpus pattern discovery and post-hoc synthesis.
**Chosen**: Keep promotion in the running model; build the Global Cross-Conversation Dreamer as the background agent.
**Felt reason**: Online promotion requires active task grounding; offline synthesis across many transcripts is the exact job a single-window model physically cannot do.
**Valence**: positive
**Confidence**: high — matches `362ed508` and keeps the trust boundary around `global/promoted.md` explicit.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Dreamer implemented and verified (`brain/dreamer.rs`, `ipc/dream_cmds.rs`, `DreamTabView.tsx`, `BackgroundAgentTab.tsx`, `SettingsModal.tsx`).

## Rebuild Turbo Plan Around Concurrent App Update (`d7cd0107`) Before Editing — 2026-12-19 03:05

**Context**: Lucas asked to make `Turbo` mode autonomous inside the workspace, then flagged that a concurrent update (`d7cd0107`) had changed the app.
**Source**: external-framed
**Options considered**:
- Execute the original `TURBO_MODE_IN_WORKSPACE_AUTONOMY_PLAN.md` immediately — faster, but blind to new `/distill` locks and opted-in plugin hooks.
- Inspect `d7cd0107` via a research subagent, verify which files changed vs. stayed untouched, and rebuild the plan before editing.
**Chosen**: Inspect `d7cd0107` and rebuild the plan first.
**Felt reason**: Cutting permissions code against stale assumptions is the fastest way to blow a hole through an intentional lock like `/distill`'s `PlanMode::Locked`.
**Valence**: positive
**Confidence**: high — confirmed `d7cd0107` left `verdict.rs`, `safety_floor.rs`, `system.rs`, `policy.rs`, and `types.rs` untouched while introducing `brain/distiller.rs` and `allow_hooks`.
**Pattern reference**: `Extends read-before-claiming`
**Outcome**: Rebuilt plan preserved `/distill`, `/plan`, and `/session-open` locks while clearing in-workspace `.crustagent/**` friction.

## Resolve Turbo Escalations at `tools/mod.rs` Seam Instead of Widening Public Signatures — 2026-12-19 03:15

**Context**: In `Turbo` mode, `ProtectedCustomization` writes inside `<ws>/.crustagent/**` and unmatched public `https://` `WebFetch` calls still escalated to user prompts.
**Source**: self-generated
**Options considered**:
- Thread `PermissionMode` into `HookContext`, `decide_file_write`, and `decide_web_fetch` — pushes mode checks into lower layers, but breaks public signatures across 15+ test call sites.
- Handle `Turbo` conversion at the single orchestration seam in `tools/mod.rs` (`apply_classifier_and_hooks`, `dispatch_fs`, `dispatch_web`), leaving `RequestReview` and `Default`/`Secure` untouched.
**Chosen**: Single-point handling in `tools/mod.rs` + narrowed `.crustagent` needle in `safety_floor.rs` + removing `ActiveGuard` step-in on `AutoAllow` in `tools/verdict.rs`.
**Felt reason**: Minimal blast radius with zero signature churn, and every policy wall stays visible at one junction.
**Valence**: positive
**Confidence**: high — `cargo check --workspace && cargo test --workspace` exited `0` (`69` unit + `15` integration tests).
**Pattern reference**: `New pattern — first instance.`
**Outcome**: All 3 strokes landed cleanly with zero test-signature breakage.

## Reuse `PlanMode::Locked -> AwaitingProceed` for `/distill` Blueprint Gate — 2026-12-19 15:40

**Context**: Implementing `/distill [skill|plugin] [session|corpus]` required a read-only blueprint review phase with a `Proceed` button before writing compiled skill/plugin files.
**Source**: self-generated
**Options considered**:
- Add a new `DistillMode` enum and SQLite migration — explicit state, but duplicates read-only tool filtering and `AwaitingProceed` UI already wired for `/plan`.
- Route `TurnCommand::Distill` into `PlanMode::Locked` with a harvested-evidence `initial_nudge` in `loop_engine/mod.rs`, transitioning to `PlanMode::AwaitingProceed` after `DISTILL_PLAN.md` is written.
**Chosen**: Reuse `PlanMode::Locked -> AwaitingProceed` + `initial_nudge` injection (`brain/distiller.rs`, `goal_loop.rs`, `loop_engine/mod.rs`).
**Felt reason**: Zero schema churn and immediate reuse of proven read-only tool filtering and `ArtifactPushCard` / `GoalStatusBanner` review controls.
**Valence**: positive
**Confidence**: high — verified by `83/83` passing workspace tests and `npm run build`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Shipped cleanly; also caught and fixed `CenterPane.tsx` not passing `onProceed` to `ArtifactPushCard` or dispatching an execution turn on `Proceed`.

## Keep `Spec 2 §3` Plugin-Hook Isolation Default via Explicit `allow_hooks` Opt-In & Locked System Hooks — 2026-12-19 15:40

**Context**: Lucas wanted CrustAgent to accept user-built custom hooks and expose a side-panel toggle UI without blocking edge-case customization.
**Source**: collaborative
**Options considered**:
- Load all `plugins/<name>/hooks.json` unconditionally — simplest, but breaks `Spec 2 §3` zero-plugin-hooks isolation and exposes users to untrusted third-party hooks.
- Keep `load_user_hooks` isolated by default, add per-plugin `allow_hooks: bool` opt-in in `brain/plugins.rs`, path-validate `set_user_hook_enabled` in `hooks/user_loader.rs`, and lock `HookLayer::System` (`can_toggle: false`) server-side in `brain_cmds.rs`.
**Chosen**: Explicit `allow_hooks` opt-in + path-validated `set_user_hook_enabled` + immutable `System` hooks in `SessionHooksSection.tsx`.
**Felt reason**: Preserving the trust boundary by default while making opt-in customization effortless in the UI.
**Valence**: positive
**Confidence**: high — verified by `toggles_user_hook_and_loads_opted_in_plugin_hooks` and existing `plugin_hooks_are_strictly_ignored_by_user_loader` integration test.
**Pattern reference**: `Extends trust-boundary-separates-user-from-agent`
**Outcome**: Both default isolation and opt-in plugin hook execution verified in unit/integration tests.

## Extract Dedicated `useArtifactCommentsStore.ts` Instead of Growing `useBrainPanelStore.ts` — 2026-12-19 15:40

**Context**: Adding per-line `+` artifact comments required per-conversation comment state and markdown serialization.
**Source**: self-generated
**Options considered**:
- Add `pendingArtifactCommentsByConv` and actions directly into `useBrainPanelStore.ts` — keeps panel state in one file, but pushes it past the 300-LOC ceiling (already 294 lines).
- Create a dedicated 65-line `src/state/useArtifactCommentsStore.ts` with module-level `EMPTY_ARTIFACT_COMMENTS` and `formatArtifactCommentsPrefix`.
**Chosen**: Dedicated `useArtifactCommentsStore.ts`.
**Felt reason**: Respecting the `<300`-LOC modularity invariant and avoiding Zustand `useSyncExternalStore` selector allocations.
**Valence**: positive
**Confidence**: high — `tsc --noEmit && vite build` passed cleanly.
**Pattern reference**: `Extends module-level-empty-constants`
**Outcome**: Clean separation of concerns; `ArtifactLineReview.tsx`, `ArtifactViewer.tsx`, `ComposerDock.tsx`, and `CenterPane.tsx` consume it without coupling to `useBrainPanelStore.ts`.

## Split `TOOL-03` Into `TOOL-03a` (Async Task Registry) and `TOOL-03b` (Interactive PTY) — 2026-12-19 16:03

**Context**: Lucas shared 6 screenshots of Antigravity's terminal panel showing a real interactive shell (`bash$ █`), `Project | Conversation` scope, and session-sidebar controls.
**Source**: collaborative
**Options considered**:
- Bundle `portable-pty` + `xterm.js` into the same stroke as async `run_command` + `manage_task` + `TerminalView` 3-section refactor — delivers everything at once, but couples native PTY/CSP risk with backend task-tracking fixes.
- Split into **`TOOL-03a`** (`task_registry.rs`, upfront `task_id`, streaming user IPC, `manage_task`, 3-section UI) and **`TOOL-03b`** (`portable-pty` + `xterm.js` follow-up) — isolates blast radius and ships working Kill/streaming immediately.
**Chosen**: Split into `TOOL-03a` then `TOOL-03b`.
**Felt reason**: Fault-domain containment and keeping zero new native/npm dependencies until `TOOL-03a` proves out live.
**Valence**: positive
**Confidence**: high — verified both Rust core and Tauri CSP boundaries.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Locked in `tooling_19_rung_ladder.md` and `tooling_alignment_issue_tracker.md`.

## Default Background Task Wakeup to Next-Turn Tail Injection — 2026-12-19 16:05

**Context**: During Rung 16 of the 19-Rung Causal Ladder, I noticed reactive completion wakeups from async `run_command` would collide with CrustAgent's single-flight turn model and idle spend expectations.
**Source**: self-generated
**Options considered**:
- Auto-start a new LLM turn whenever any background command finishes — responsive, but risks unexpected OpenRouter spend while the user is idle.
- Queue completion notifications onto the next turn tail by default (`$0` surprise spend), auto-waking only during an active `/goal` run.
**Chosen**: Next-turn tail injection by default; auto-wake only during active `/goal`.
**Felt reason**: Protecting the existing `$0` surprise-spend invariant established by `/goal` cold-boot recovery.
**Valence**: positive
**Confidence**: high — matches existing loop-engine turn semantics.
**Pattern reference**: `Extends trust-boundary-separates-user-from-agent`
**Outcome**: Approved and locked by Lucas.

## Exclude `__pycache__/` and `.agents/scratch/` From Checkpoint Commit `b9fcabd` — 2026-12-19 16:14

**Context**: Lucas asked to checkpoint the uncommitted Dec 19 working tree on `main` and cut a new branch for tooling work.
**Source**: self-generated
**Options considered**:
- Run `git add -A` — fastest, but pulls compiled Python bytecode and scratch PDFs/clones into Git history.
- Stage project source, brain registers, agents, and plugin files explicitly while verifying zero `__pycache__`, `.pyc`, or `.agents/scratch/` entries in the index.
**Chosen**: Explicit staging with post-stage grep check.
**Felt reason**: Keeping repository history clean and deterministic before branching.
**Valence**: positive
**Confidence**: high — index check printed `CLEAN: no pyc/scratch staged`.
**Pattern reference**: `Extends read-before-claiming`
**Outcome**: Committed cleanly on `main` as `b9fcabd` and switched to `feat/tooling-alignment`.

## Host New Coordinators and Registries Inside Existing Owners — 2026-12-19 17:15

**Context**: Implementing `TOOL-02` (`ask_question`), `TOOL-03a` (`task_registry`), `TOOL-06` (`persistent_shell`), and `TOOL-03b` (`pty_session`) required lifecycle management and clean shutdown.
**Source**: self-generated
**Options considered**:
- Add four new top-level fields to `LoopEngine::new`, `AppState`, and integration tests — explicit wiring, but creates broad signature churn across existing callers and risks missing shutdown hooks.
- Host `QuestionCoordinator` inside `GateCoordinator` and `TaskRegistry` / `PersistentShellRegistry` / `PtyRegistry` inside `ActiveTerminalRegistry` — zero signature churn and inherits `graceful_shutdown()` automatically.
**Chosen**: Host inside existing `GateCoordinator` and `ActiveTerminalRegistry`.
**Felt reason**: Containing blast radius and reusing the shutdown seam that already works.
**Valence**: positive
**Confidence**: high — all four tools integrated cleanly across `f2dd2ce`, `7f7d3ff`, and `418ac4b`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Zero signature breakage across `LoopEngine` callers; `graceful_shutdown()` covers active tasks, persistent shells, and PTYs.

## Batch PTY Output Into Standalone ~20ms Base64 Frames in Reader Thread — 2026-12-20 03:20

**Context**: Designing `TOOL-03b` (`pty_session.rs`) required streaming arbitrary binary terminal bytes from `portable-pty` over Tauri IPC without corrupting frames.
**Source**: self-generated
**Options considered**:
- Base64-encode every raw read chunk and concatenate strings in `TauriChannelSink` — simpler loop, but concatenated base64 fragments break decoding on the client.
- Buffer raw bytes inside the reader thread and flush standalone valid base64 frames every ~20ms — slight buffering complexity, but guarantees valid frames and avoids IPC flooding.
**Chosen**: Standalone ~20ms raw-byte batching inside the reader thread.
**Felt reason**: Preventing subtle stream-corruption bugs and keeping WebView IPC overhead bounded.
**Valence**: positive
**Confidence**: high — compiles cleanly in `418ac4b` (`cargo check` + `vite build`); live interactive PTY latency still pending `tauri dev` verification.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Landed in `418ac4b`; awaiting live terminal typing/resize check.

## Move `list_due_automations_now()` Into `crustagent-core` Instead of Adding `chrono` to `src-tauri` — 2026-12-20 03:00

**Context**: `src-tauri/src/ipc/automation_cmds.rs` failed to compile (`E0432`) because `src-tauri/Cargo.toml` does not directly depend on `chrono`.
**Source**: self-generated
**Options considered**:
- Add `chrono` (and `uuid`) to `src-tauri/Cargo.toml` — quick fix, but expands the thin IPC shell's dependency surface.
- Put `BrainDb::list_due_automations_now()` in `crustagent-core` and keep `src-tauri` thin with stdlib fallbacks — respects crate layering.
**Chosen**: Keep time/UUID logic inside `crustagent-core` and stdlib in `src-tauri`.
**Felt reason**: Keeping `src-tauri` as a thin IPC boundary rather than duplicating core dependencies.
**Valence**: positive
**Confidence**: high — resolved `E0432` and `E0433` cleanly in `0ac11e3`.
**Pattern reference**: `Extends reuse-existing-seam`
**Outcome**: `cargo check -p crustagent-desktop` passed without modifying `src-tauri/Cargo.toml`.

## Verify `useBrainPanelStore.ts` Before Wiring `CenterPane.tsx` (`setMode` vs `setActiveTab`) — 2026-12-20 06:50

**Context**: While wiring `UI-01`–`UI-06` into `MessageTurn.tsx` and `CenterPane.tsx`, `BackgroundTasksBadge.tsx` already called `setActiveTab('terminal')` while `FilesChangedPill` needed to open `review`.
**Source**: self-generated
**Options considered**:
- Wire `CenterPane.tsx` directly using `setActiveTab` based on the earlier plan summary — faster, but would fail `tsc`.
- Read `useBrainPanelStore.ts` first to confirm exact union types — costs one quick read, prevents broken wiring.
**Chosen**: Read `useBrainPanelStore.ts`, switch both `BackgroundTasksBadge.tsx` and `CenterPane.tsx` to `setMode('terminal' | 'review')`.
**Felt reason**: Stopping the recurring "guess the identifier instead of reading the body" habit before hitting the compiler.
**Valence**: positive
**Confidence**: high — `tsc --noEmit && npm run build` passed on the first run.
**Pattern reference**: `Extends read-before-claiming`
**Outcome**: Caught and fixed before verification; clean `2c511db` commit.


## Fix `/dream` Seams Before Compressing `story.md` — 2026-12-16 19:25

**Context**: Lucas shared an upgraded `story.md` spec that delegated consolidation and reconsolidation to `/dream`, which had no matching hooks and carried stale `ShellGuard-Mobile` paths.
**Source**: collaborative
**Options considered**:
- Rewrite `story.md` immediately and leave `/dream` wiring as a follow-up — faster first pass, but leaves Phases 2b and 6 dormant and keeps an approval-gate conflict live.
- Patch `dream.md` first (ingest/consolidate/reconsolidate hooks, approval gate, normalized `.agents/brain/` paths), then compress `story.md` — one extra step, zero broken seams.
**Chosen**: Fix `dream.md` seams first, then rewrite `story.md`.
**Felt reason**: Discomfort with shipping a skill whose cross-skill contract points at code/instructions that don't exist yet.
**Valence**: positive
**Confidence**: high — verified both files clean with zero stale `ShellGuard` or bare `brain/` paths.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Seam alignment held cleanly through `wake.md`, `forget.md`, and both sub-agents.

## Embed Explicit Source-Monitoring Boundary Into `story.md` — 2026-12-16 19:48

**Context**: After the initial compressed rewrite of `story.md`, Lucas flagged that writing the story *as* the human breaks autobiographical memory.
**Source**: external-framed
**Options considered**:
- Add a single reminder line in `Invariants` — minimal diff, but easy to overlook during Phase 1.5 segmentation and Phase 3 decision logging.
- Thread strict self/user source monitoring through Cognitive Seed, Phase 1.5, Phase 2a, Phase 3 (`**Source**:` field), and `Invariants` — enforces separation at every encoding seam.
**Chosen**: Thread explicit source monitoring through all five layers (and carry the boundary into `dream.md`, `wake.md`, and `dreamer/agent.md`).
**Felt reason**: Wanting to close the gap structurally where the drift actually enters, not just add a footnote at the bottom.
**Valence**: mixed
**Confidence**: high — the distinction is now auditable on every beat and `decisionsMade.md` entry.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Applied across all four skills and `dreamer/agent.md`; actively exercised in this draft.

## Drop Unverified Citations & Place `long-term-memory` as On-Demand Plugin Skill — 2026-12-20 09:13

**Context**: Lucas shared an `always_on` `Long-Term Brain` rule plus a Brave crosscheck flagging unverified citations and a `Wiltgen` vs. `Chun` lab error, then asked to place it in `.agents/plugins/proactive-dev-ksd/skills/long-term-memory`.
**Source**: collaborative
**Options considered**:
- Keep the draft's citations and `trigger: always_on` posture — richer lore, but embeds unverified claims and pays per-turn token tax.
- Strip unverified citations to verified core physics, align entry format with live `long-term/patterns.md`, and author as a 50-line `skills/long-term-memory/SKILL.md`.
**Chosen**: Verified-only physics in a 50-line on-demand `SKILL.md` matching sibling plugin conventions.
**Felt reason**: Zero tolerance for baking hallucinated citations or redundant per-turn token weight into a foundational memory skill.
**Valence**: positive
**Confidence**: high — verified file size (50 lines / 487 words) and schema match against live `patterns.md`.
**Pattern reference**: `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Outcome**: Completed the 5-pillar memory skill set with zero drift against `.agents/brain/long-term/`.

## Recommend Retiring Legacy Cline `Continuous Improvement Protocol` — 2026-12-20 14:06

**Context**: Lucas asked whether a legacy Cline `always_on` reflection rule (`raw_reflection_log.md` / `consolidated_learnings.md`) was needed in CrustAgent.
**Source**: self-generated
**Options considered**:
- Migrate it into the plugin alongside the 5 memory pillars — preserves old reflection phrasing, but introduces split-brain logs, unapproved autonomous writes, and destructive raw-log deletion.
- Recommend retiring it outright and routing its one useful habit (capturing exact repo quirks) into existing registers (`AGENTS.md`, `activeContext.md`, `long-term/learnings.md`).
**Chosen**: Recommend retiring it.
**Felt reason**: Protecting the single-source-of-truth 5-pillar orbit from redundant scaffolding and approval-gate erosion.
**Valence**: positive
**Confidence**: high — Lucas confirmed the rule was already technically retired.
**Pattern reference**: `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy`
**Outcome**: Kept the plugin and brain registers clean.


## Two-Layer Blind-Toggle Jev Compass Over 5 Separate Gates — 2026-12-20 15:47

**Context**: Lucas asked whether Jev could stop multi-minute thinking thrash and the five leaks surfaced in a `mistral` trace.
**Source**: collaborative
**Options considered**:
- Wire 5 separate blocking Jev gates on every tool call (Brave's draft) — high alert fatigue and latency; doesn't fix upstream rumination.
- Harden Layer 1 (`context.rs` + `nudges.rs`) standalone and plug an optional, blind-toggle Layer 2 batched `/api/v1/decisions` sidecar into existing `EphemeralNudge` / `GateVerdict::Prompt` pipes.
**Chosen**: Two-layer blind-toggle architecture (`decisions.rs`, `compass.rs`, `compass_hook.rs`).
**Felt reason**: Avoiding alert fatigue and KV-cache churn while keeping the harness clean with zero decision-model dependency.
**Valence**: positive
**Confidence**: high — would revisit only if live OpenRouter calibration shows soft vs. hard thresholds need tuning.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: `103/103` workspace tests green; live calls verified firing in `tauri dev` stderr (awaiting a healthy non-degraded decision model endpoint).

## Drain Dreamer & Classifier mpsc Channels Concurrently + Dual-Bounds Timeout — 2026-12-20 19:35

**Context**: Lucas hit `'Dreamer timed out after 60s'` on manual `/dream` runs.
**Source**: self-generated
**Options considered**:
- Simply bump the 60s timeout — would still deadlock permanently on any stream over 64 chunks.
- Drain `rx` concurrently via `tokio::join!` inside `timeout`, fix identical bug in `classifier.rs`, and add `60s` idle-reset / `180s` cap + `DreamProgress` reusing `StepChecklistCard`.
**Chosen**: Concurrent `tokio::join!` drain + dual-bounds timeout + `StepChecklistCard` reuse.
**Felt reason**: Fixing the physical root cause rather than masking a deadlock with a longer timer.
**Valence**: positive
**Confidence**: high — deterministic channel deadlock eliminated.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: `88/88` `crustagent-core` unit tests green and `npx tsc --noEmit` exit 0.

## Append-Only `story.md` Trajectory & 3-Phase Brain Panel — 2026-12-20 21:08

**Context**: Lucas flagged confusion between `Overview`'s `story.md` and `Brain → Story` (`brain_entries`), and required `story.md` to never be overwritten.
**Source**: collaborative
**Options considered**:
- Keep hard-delete across all registers and leave `BrainInspector` as-is — blurs ephemeral notes with narrative history and allows `update_session_story_sections` to overwrite `trajectory`.
- Lock `trajectory` to append-only in `session_story.rs`, reorganize `BrainInspector` into `Story` (`story.md` + collapsible `Project Entries`), `Long-Term`, and `Dream`, and replace `Overview`'s duplicate `<pre>` with a link.
**Chosen**: Append-only `trajectory` + 3-phase `BrainInspector` aligned with the 4-layer memory contract.
**Felt reason**: Eliminating the word-"Story" collision and protecting the declarative scaffold without adding any SQLite migration.
**Valence**: positive
**Confidence**: high — verified by unit test preventing trajectory overwrite and deduplicating retries.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: `89/89` unit tests green and `npm run build` exit 0.

## Fail-Soft Decode Diagnostics & Live Model Test Buttons — 2026-12-21 17:33

**Context**: Lucas enabled `nvidia/nemotron-3.5-decision-8b:free` and saw no visible calls in OpenRouter logs; `tauri dev` stderr revealed `HTTP 400: DEGRADED`, `4s` timeouts, and opaque `error decoding response body`.
**Source**: collaborative
**Options considered**:
- Leave soft-fail stderr-only and guess the JSON mismatch — slow, error-prone blind debugging.
- Bump timeout `4s` → `12s`, add `#[serde(alias = "noul")]`, log redacted 300-char body snippets on decode failure, and add `Selected:` + live `Test` buttons in Settings for both chat and decision models.
**Chosen**: Diagnostic body snippet + `12s` timeout + in-UI `Test` buttons.
**Felt reason**: Turning silent black-box failures into immediate, user-visible receipts.
**Valence**: mixed — initial implementation omitted body snippets on decode error, creating the exact blind spot we had to retrofit.
**Confidence**: high — will reveal exact wire shape on first healthy response.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: `npx tsc --noEmit` and `cargo check -p crustagent-desktop` exit 0; awaiting live click test.


## Legacy Fallback in `user_loader.rs` After `agent/` Migration — 2026-12-21 19:20

**Context**: Moving global customization dirs into `~/.crustagent/agent/` revealed `hooks/user_loader.rs` hardcoded `crustagent_home.join("hooks")` instead of using `BrainPaths`.
**Source**: self-generated
**Options considered**:
- Point `user_loader.rs` strictly at `agent/hooks` — clean break, but silently drops hooks for users whose boot migration hasn't moved them yet or tests using legacy root layouts.
- Load `agent/hooks` first and fall back to legacy `hooks/` — preserves transition safety while making `agent/hooks` authoritative.
**Chosen**: `agent/hooks` primary with legacy `hooks/` fallback (`crates/crustagent-core/src/hooks/user_loader.rs`).
**Felt reason**: Avoiding a silent hook drop during directory transition while keeping the new path authoritative.
**Valence**: mixed
**Confidence**: high — verified by `integration_governance` passing (`104/104` total workspace tests).
**Pattern reference**: `Violates` initial assumption that `BrainPaths` was the sole path consumer; `Extends read-before-claiming`.
**Outcome**: `integration_governance` (`4/4`) and full workspace suite (`104/104`) passed.

## SQLite Graph + Markdown Source of Truth for `crustagent-memory` — 2026-12-21 19:50

**Context**: Lucas asked whether to build a brand-new bespoke memory database modeled on the five `proactive-dev-ksd` cognitive skills instead of standard RAG/vector stores.
**Source**: collaborative
**Options considered**:
- Build a custom standalone storage engine (WAL/B-tree/vector) — maximal control, but months of plumbing risk duplicating SQLite.
- Add `memory_nodes`, `memory_edges`, and `memory_fts` inside `crustagent.db` (Migration `006`) while keeping Markdown as the human-readable source of truth — zero external daemons, `0600` security, and full bi-temporal + cognitive lifecycle fidelity.
**Chosen**: SQLite graph/FTS5 schema inside `crustagent.db` + Markdown source of truth (`crustagent_memory_engine_spec.md`).
**Felt reason**: Differentiation belongs in the cognitive schema and lifecycle transitions, not re-implementing SQLite.
**Valence**: positive
**Confidence**: high — pending Lucas's explicit green light to begin Phase 1.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` (crosses its documented cross-session SQL boundary intentionally).
**Outcome**: Spec written; Phase 1 awaiting approval.

## One Shared Rust Engine, Two Thin Shells (Harness vs. MCP) — 2026-12-21 19:54

**Context**: Lucas asked whether `crustagent-memory` should be built as a bespoke external MCP server or directly inside the CrustAgent harness.
**Source**: collaborative
**Options considered**:
- External MCP server only — reusable by other harnesses, but introduces `SQLITE_BUSY` dual-writer contention against `crustagent.db` and fragile IPC for synchronous UI/cold-boot hooks.
- Harness-only internal DB — simplest runtime, but locks `proactive-dev-ksd` out of sharing the engine in other harnesses.
- One shared Rust engine (`crustagent-core::memory`, later extracted to `crates/crustagent-memory`) wrapped by two thin shells: in-process `crustagent.db` + optional `crustagent-memory-mcp` over isolated per-workspace `memory.db`.
**Chosen**: Shared Rust engine, two thin shells (build inside `crustagent-core::memory` first; split MCP binary only after Phase 1–2 prove out).
**Felt reason**: Eliminates split-brain and duplicated cognitive rules while avoiding premature crate/MCP sprawl before Phase 1 works.
**Valence**: positive
**Confidence**: high — would only revisit if Rust compilation coupling made `crustagent-memory` extraction urgent sooner.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`.
**Outcome**: Proposed to Lucas; awaiting go-ahead for Phase 1.


## Keep `.agents/brain/` Flat and Upgrade `memory/SKILL.md` Instead of Adding a `short-term/` Folder or 7th Skill — 2026-12-22 18:43

**Context**: Lucas asked whether to create `.agents/brain/short-term/` or combine short-term and long-term memory into one skill after the working-memory Brave export surfaced new mechanics.
**Source**: collaborative
**Options considered**:
- Create `.agents/brain/short-term/` and move temporal registers into it — mirrors the folder name of `long-term/`, but breaks paths across live hooks, sub-agents, and every skill.
- Merge short-term working memory into `long-term-memory/SKILL.md` — fewer files, but conflates fast, chunk-limited working focus with slow, spaced neocortical crystallization.
- Keep `.agents/brain/` flat as the short-term area and rewrite existing `memory/SKILL.md` (160 → 98 lines) while resolving its LTM promotion-gate clash and bare `brain/` paths.
**Chosen**: Keep `.agents/brain/` flat and upgrade `memory/SKILL.md` in place.
**Felt reason**: Protecting working seams from unnecessary path churn and preserving the crisp functional boundary between working memory and LTM.
**Valence**: positive
**Confidence**: high — verified `98 lines / 965 words` and zero bare `brain/` paths remaining.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Completed the 6-pillar cognitive memory architecture with zero overlap or broken pointers.

## Decline Redundant 3-Round Brave Pass & Anchor `memory/SKILL.md` Only to Landmark Frameworks — 2026-12-22 18:47

**Context**: Lucas asked if working memory needed another 3-round Brave pass and requested the same scientific backing in `memory/SKILL.md` as the other 5 skills.
**Source**: collaborative
**Options considered**:
- Run another 3-round Brave pass and include recent 2025/2026 preprint citations — matches the cadence of earlier pillars, but adds redundant research ceremony and unverified citation risk.
- Honestly advise against another 3-round pass (offering only an optional 1-shot crosscheck/interruption probe) and anchor `memory/SKILL.md` solely to established landmark frameworks (`Cowan 2001`, `Baddeley`, `Stokes 2015 / Lundqvist et al. 2018`, `Oberauer / Ecker`, `Hasselmo 1999/2006`, `Frey & Morris 1997 STC`).
**Chosen**: Skip redundant 3-round pass; anchor strictly to verified landmark frameworks.
**Felt reason**: Applying the `Wiltgen` vs. `Chun` citation scar directly—preferring durable, verified science over recency theater.
**Valence**: positive
**Confidence**: high — every citation in `memory/SKILL.md` is a classic established framework.
**Pattern reference**: `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Outcome**: `memory/SKILL.md` stayed at `98` lines with full scientific parity across all 6 pillars.


## Scoped `GIT_CONFIG_*` Hook Over Prompt-Only or `.git/hooks/` Mutation — 2026-12-22 06:38

**Context**: Lucas asked how to add automatic CrustAgent commit attribution across GitHub and Gitea without requiring user login.
**Source**: collaborative
**Options considered**:
- System prompt instruction only (`context.rs`) — minimal diff, but probabilistic across smaller models and post-compaction turns.
- Mutate repository `.git/hooks/` directly — deterministic, but pollutes user repos and affects manual terminal commits.
- Scoped `GIT_CONFIG_COUNT`/`core.hooksPath` env pointing to a content-hashed temp hooks dir + `git interpret-trailers`, chaining existing repo hooks first — deterministic, zero repo pollution, preserves GPG signing and manual commits.
**Chosen**: Scoped `GIT_CONFIG_*` hook + `git interpret-trailers` (with Settings toggle, enabled by default).
**Felt reason**: Reliability across every model matters more than shaving 150 lines off a feature whose whole promise is automatic attribution, and zero repo pollution keeps trust high.
**Valence**: positive
**Confidence**: high — verified against a real temp git repo including `--amend` deduplication.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Implemented in `git_attribution.rs` and passed `2/2` tests.

## Split 2-Phase Attribution Into Deterministic `User-Intention:` Floor and Prompt `Execution:` Body — 2026-12-22 06:46

**Context**: Lucas asked to differentiate CrustAgent commits with 2-phase attribution separating user intention from model execution.
**Source**: collaborative
**Options considered**:
- Prompt-only template for both `Intent:` and `Execution:` — clean prose, but lets the model drop or rewrite the user's actual request.
- Hook injects redacted `User-Intention:` trailer from `conv_now.session_intent` + `Co-Authored-By:`, while `CORE_SYSTEM_PROMPT` guides the `Execution:` bullets.
**Chosen**: Deterministic trailer floor + prompt-guided `Execution:` body.
**Felt reason**: Reuses `session_intent` already carried on `conv_now` and guarantees human intent survives even if a model skimps on commit prose; redacting via `Redactor` keeps chat secrets out of git history.
**Valence**: positive
**Confidence**: high — valid RFC-822 trailer queryable with `git log --format='%(trailers:key=User-Intention,valueonly)'`.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Implemented and verified in `git_attribution.rs`.

## Scope Persistent Shell Env With `export`/`unset` Instead of a Subshell — 2026-12-22 06:51

**Context**: Wiring `GIT_CONFIG_*` into `persistent_shell.rs::run_in_session` so Settings toggles apply immediately without restarting the shell.
**Source**: self-generated
**Options considered**:
- Wrap `{ command }` in a POSIX subshell `( export ...; { command } )` — isolates env cleanly, but silently breaks `cd` and user `export` persistence across turns.
- Set `export GIT_CONFIG_*` before `{ command }` and `unset` those exact keys immediately after `{ command }`.
**Chosen**: `export` / `unset` pair around `{ command }`.
**Felt reason**: Avoided breaking the core contract of `persistent_shell.rs` while keeping live Settings changes instantaneous.
**Valence**: positive
**Confidence**: high — `preserves_env_and_cwd_and_isolates_conversations` passed.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Verified `1/1` passing.

## Fetch Exact GitHub Numeric User ID Before Setting Default `noreply` Email — 2026-12-22 17:04

**Context**: Lucas created `@CrustAgent` on GitHub and asked later what to put for `noreply` with `[redacted email]`.
**Source**: self-generated
**Options considered**:
- Use `CrustAgent@users.noreply.github.com` (legacy username-only format) — quick, but less reliable when email privacy is strict.
- Query `https://api.github.com/users/CrustAgent` to get exact numeric ID `372530285` and wire `372530285+CrustAgent@users.noreply.github.com`.
**Chosen**: Query GitHub API and hardcode `372530285+CrustAgent@users.noreply.github.com`.
**Felt reason**: One curl guaranteed GitHub avatar and contributor-graph resolution while keeping Lucas's ProtonMail address private.
**Valence**: positive
**Confidence**: high — verified live JSON response (`"id": 372530285`) and `ZERO_REMAINING` placeholder hits.
**Pattern reference**: `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Outcome**: Replaced in `types.rs`, `git_attribution.rs`, and `GitAttributionSection.tsx`; `2/2` tests green.


## Lock 12-File Core Brain Contract & Defer `project/` Tier — 2026-12-23 17:17

**Context**: Lucas narrowed the Brain SOP alignment strictly to `proactive-dev-ksd` (no harness edits) and deferred the `.agents/brain/project/` Environment tier until the core plugin is settled.
**Source**: collaborative
**Options considered**:
- Leave `project/*.md` references scattered across skills as "optional" — risks agents creating rogue `project/` files or failing prerequisites in core-only repos.
- Lock an exact 12-file Invariable Brain Contract (8 root registers + 4 `long-term/*.md`), keep `decision-log.md` optional read-only, and add a static test forbidding `.agents/brain/project/` and unqualified `brain/` paths across all core skills/agents.
**Chosen**: Strict 12-file contract with `BRAIN_SOP.md`, `brain_init.py`, and a static path-hygiene regression test in `test_brain_contract.py`.
**Felt reason**: Deterministic output across harnesses requires mechanical enforcement of exact paths rather than prose conventions.
**Valence**: positive
**Confidence**: high — `18/18` tests passing and `ksd_audit.py --strict` exited `0`.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: All 14 skills/agents aligned and verified with zero edits outside `.agents/plugins/proactive-dev-ksd/`.

## Extend Append-Only Overwrite Guard to `long-term/*.md` and `decision-log.md` — 2026-12-23 17:19

**Context**: `hook_pre_tool_use.py` protected root append-only registers (`myStory.md`, `decisionsMade.md`, `dream*.md`, `dissolved.md`) from `write_to_file(Overwrite=true)`, but left crystallized `.agents/brain/long-term/*.md` unprotected.
**Source**: self-generated
**Options considered**:
- Enforce LTM immutability solely through prose rules in `long-term-memory/SKILL.md` — relies on model compliance under compaction.
- Extend `is_append_only_brain_file` in `hook_common.py` to also cover `.agents/brain/long-term/*.md` and `decision-log.md`.
**Chosen**: Extend `is_append_only_brain_file` inside `hook_common.py`.
**Felt reason**: Mechanical guardrails inside existing hook seams cost 3 lines of code and prevent accidental LTM wipes cold.
**Valence**: positive
**Confidence**: high — verified by `test_ltm_overwrite_guard_and_cold_boot_ltm_count`.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Confirmed `decision: "deny"` on `long-term/patterns.md` overwrite attempts.

## Split Brain Contract Tests Into `test_brain_contract.py` — 2026-12-23 17:20

**Context**: Adding 4 new tests for `brain_init.py`, LTM overwrite guards, casing audits, and static skill-path hygiene would have pushed existing test files near or over the 300-LOC ceiling.
**Source**: self-generated
**Options considered**:
- Append the tests to `test_metrics_and_audit.py` — keeps fewer files but risks crossing 300 LOC.
- Create a dedicated `scripts/test_brain_contract.py` (<110 LOC) discovered automatically by `unittest discover`.
**Chosen**: Dedicated `scripts/test_brain_contract.py`.
**Felt reason**: Keeps every test file focused on a single concern and comfortably under 300 LOC.
**Valence**: positive
**Confidence**: high — `ksd_audit.py --strict` exited `0` (max `293/300` LOC, max nesting `3/3`).
**Pattern reference**: `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less`
**Outcome**: `18/18` tests passing; `hook_common.py` noted at `293` LOC for extraction on next touch.


## Move Hybrid FTS5 Scoring (`ln_1p`) From SQLite SQL to Rust — 2026-12-21 20:18

**Context**: Bundled `rusqlite` failed Phase 1 unit tests with `no such function: ln` during `search_fts`.
**Source**: self-generated
**Options considered**:
- Enable a custom SQLite math extension or approximate `ln` in SQL — adds build/feature fragility or brittle SQL math.
- Fetch raw `-bm25(memory_fts)` from SQLite and compute `state_gain * (1.0 + weight.max(0.0).ln_1p())` in Rust before sorting/truncating.
**Chosen**: Compute hybrid score in Rust (`crates/crustagent-core/src/memory/store.rs`).
**Felt reason**: Portable across every SQLite build with zero new deps, and reuses `state_gain_str` cleanly.
**Valence**: positive
**Confidence**: high — verified by `memory::tests` passing (`0.05s`).
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`.
**Outcome**: Committed in `1d8e01c`; `7/7` `memory::` tests pass.

## Auto-Evict Oldest Completed/Superseded Focus Slot, Fail Loud If All 4 Locked — 2026-12-23 18:17

**Context**: Designing Cowan's 4-chunk `short_term.rs` overflow behavior when a 5th focus chunk arrives.
**Source**: collaborative
**Options considered**:
- Always return `CapacityFull` requiring manual eviction — adds friction on stale completed slots.
- Auto-evict the oldest non-pinned `Completed`/`Superseded` slot, and fail loud (`CoreError::Conflict`) only when all 4 slots are `Active` or `pinned`.
**Chosen**: Auto-evict finished/superseded slots; fail loud when all 4 are actively locked (`crates/crustagent-core/src/memory/short_term.rs`).
**Felt reason**: Prevents proactive interference without silently dropping active work or pinned invariants.
**Valence**: positive
**Confidence**: high — Lucas approved explicitly; verified by `short_term_focus_bounds_auto_evicts_and_fails_loud_when_locked`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Committed in `240a2a4`; `7/7` `memory::` tests pass.

## Make `pty_spawn` Async Rather Than Changing `PtyRegistry::spawn` — 2026-12-23 18:20

**Context**: Clicking the Terminal panel crashed the app because sync `pub fn pty_spawn` ran outside Tauri's Tokio reactor when `PtyRegistry::spawn()` called `tokio::spawn`.
**Source**: self-generated
**Options considered**:
- Rewrite `PtyRegistry::spawn` to take a `tokio::runtime::Handle` or spawn a `std::thread` runtime — widens core signatures across callers/tests.
- Change `pub fn pty_spawn` to `pub async fn pty_spawn` in `src-tauri/src/ipc/pty_cmds.rs` (matching `run_corpus_dream` and other Tokio-backed IPC commands).
**Chosen**: `pub async fn pty_spawn` in `src-tauri/src/ipc/pty_cmds.rs`.
**Felt reason**: One-line root-cause fix at the exact IPC boundary with zero signature churn in `crustagent-core`.
**Valence**: negative
**Confidence**: high — `cargo check -p crustagent-desktop` exited `0`; awaiting Lucas's live `tauri dev` click verification.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` and `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`.
**Outcome**: Committed in `240a2a4`; live UI click check pending.


## Recommend Option A (4-Line Reframe + Untrack Brain) Over Scrub or Clean-Room — 2026-12-24 11:16

**Context**: Lucas asked whether to scrub `"Antigravity"` from docs, soften wording, or build a clean-room repo before pushing CrustAgent to GitHub.
**Source**: collaborative
**Options considered**:
- Clean-room rewrite in a new repo — eliminates lineage anxiety but massive overkill when only high-level ideas overlap and 4 non-`.agents/` lines carry the name.
- Option B (in-place scrub of tracked `.agents/` docs) — removes the word from HEAD, but breaks append-only brain logs and leaves old strings in git history.
- Option A (re-frame 4 public lines + exclude `.agents/brain/` from git) — fixes the high-visibility `"reverse-engineers"`/`"Mirrors"` framing while keeping local append-only memory intact.
**Chosen**: Option A — edited `README.md`, `INTENT.md`, and `artifacts.rs`, ignored and untracked `.agents/brain/`, and warned that prior commits still retain old strings.
**Felt reason**: Matching the intervention to the measured 4-line blast radius beats both performative scrubbing and destructive rewrites.
**Valence**: positive
**Confidence**: high — verified `0` tracked `.agents/brain/` files and `NONE` remaining outside `.agents/`.
**Pattern reference**: `Extends long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` (and candidate release-hygiene pattern).
**Relational signature**: `measured-surface-beats-broad-scrub`
**Contrast**:
**Outcome**: Approved and executed; `main` history still holds old commits until published from a clean orphan/squashed branch.

## Calibrate Public Launch Readiness Down to 70–75% From User's 85% — 2026-12-24 11:18

**Context**: Lucas felt CrustAgent was ~85% ready to push to GitHub under ClawStack Studios and asked for my candid assessment.
**Source**: self-generated
**Options considered**:
- Validate ~85% with a light polish list — pleasant, but underweights real public-repo gaps.
- Report ~70–75% anchored to concrete release-hygiene blockers (`LICENSE`, CI, version drift, 14 dirty source files, and raw `main` git history).
**Chosen**: Report ~70–75% with itemized evidence and run live `npm run typecheck && cargo check --workspace --tests` rather than assuming build health.
**Felt reason**: Shipping a public org repo with a missing `LICENSE`, uncommitted feature work, and un-squashed brain history creates avoidable friction that is easy to fix before pushing.
**Valence**: positive
**Confidence**: high — `BUILD/TYPECHECK OK` confirmed compile/typecheck health; full `cargo test --workspace` still unrun in this session.
**Pattern reference**: `New pattern — first instance.`
**Relational signature**: `evidence-anchored-readiness-calibration`
**Contrast**:
**Outcome**: Lucas agreed with the assessment and requested this `/story` update.


## Convert `forgetter` to Autonomous Blind Execution With Opaque Receipt — 2026-12-23 18:24

**Context**: Lucas pointed out that returning a confirmation artifact quoting every forgotten entry back to the waking parent agent defeats the purpose of active forgetting.
**Source**: external-framed
**Options considered**:
- Keep `forgetter` read-only and emit `forget_report.md` for parent-executed Phase 5 — gives chat-level approval, but re-injects every silenced trace directly back into the waking parent's working memory.
- Switch `forgetter` to `mode: read-write` autonomous execution inside its isolated context on a clean bespoke branch, returning only an opaque count receipt (`git show <hash>` for human inspection/merge/revert).
**Chosen**: Autonomous read-write `forgetter` on a bespoke branch with opaque count-only return receipt.
**Felt reason**: Preserves true cognitive isolation (the waking parent never sees what was forgotten) while keeping 100% human auditability and revertability via Git branch isolation.
**Valence**: positive
**Confidence**: high — `18/18` plugin tests passing and `ksd_audit.py --strict` exited `0`.
**Pattern reference**: `New pattern — first instance.`
**Outcome**: Shipped across `forgetter/agent.md`, `forgetting/SKILL.md`, `BRAIN_SOP.md`, `memory-handoff-molt/SKILL.md`, and `README.md`.

## Add Correspondence-Gated Story Chapter Silencing (Trigger E) — 2026-12-23 18:24

**Context**: `.agents/brain/myStory.md` had no pruning valve and had already grown to 81 KB, while naive deletion risks coherence-pruning inconvenient failures.
**Source**: collaborative
**Options considered**:
- Roll old chapters into `myStory_archive.md` during `/dream` — avoids `git show`, but lets `myStory_archive.md` grow unbounded in the working tree.
- Add Trigger E to `/forget`: silence consolidated `myStory.md` chapters only when `>30d` old, outside the 5 most recent consolidated chapters, never `DRAFT`s, not `pinned`, and selected strictly by correspondence (age + consolidation), leaving a 1-sentence git-anchored seed in `dissolved.md`.
**Chosen**: Trigger E correspondence-gated silencing in `forgetting/SKILL.md` and `forgetter/agent.md`.
**Felt reason**: Reuses the existing `Latent → Silent` Git-anchored engram mechanism cleanly without adding another unbounded file or letting narrative coherence hide failures.
**Valence**: positive
**Confidence**: high — aligned with `BRAIN_SOP.md` and verified by `18/18` passing plugin tests.
**Pattern reference**: `Extends long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Outcome**: Wired cleanly; `remembering/SKILL.md` line 232 fixed to match `.agents/brain/<file>.md` recovery.


## Forward-Only Migration `009` With Shared `NODE_COLUMNS` — 2026-12-24 22:01

**Context**: Landing `362ed508`'s 5-column transfer/contrast delta when `008_memory_graph` was already live in `db.rs`.
**Source**: collaborative
**Options considered**:
- Amend `MIGRATION_008_MEMORY_GRAPH` in place — simpler SQL, but breaks existing DBs already at schema version `8`.
- Add forward-only `MIGRATION_009_MEMORY_TRANSFER_CONTRAST` (`ALTER TABLE` + FTS5 rebuild/backfill) and factor `NODE_COLUMNS` in `store_row.rs`.
**Chosen**: Forward-only Migration `009` + shared `NODE_COLUMNS`.
**Felt reason**: Protecting live DBs while keeping `store.rs` shorter than before (`-5` LOC).
**Valence**: positive
**Confidence**: high — `8/8` `memory::` tests passed (`48d4b93`).
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `forward-only-migration-over-live-schema`
**Contrast**: Expected underscore-joined FTS5 query to miss hyphenated `relational_signature` → `unicode61` treats `_` and `-` identically → updated assertion to verify the real cross-separator match.
**Outcome**: Committed cleanly in `48d4b93`.

## Fix `Refusal`/`Unknown → NoSignal` & Segregate `Gate` `HardVeto` in `Gephyros` — 2026-12-24 22:15

**Context**: Running `/pre-work-assumptions` and `/craft-loop-19-rung` over the `Gephyros` Phase 1 blueprint against live `gate/compass.rs`.
**Source**: self-generated
**Options considered**:
- Ship the initial blueprint as drafted (`f32`, `Aligned` on refusal, `Veto` inside `SilentRelay`).
- Harden all 9 catches up front (`f64`, `HardVeto` first, `NoSignalHonest`, `f64::NAN`-safe guard, healthy `Default`, blank-snapshot check, `Suppressed`, `MAX_TRACKED_TOPICS = 64`, `PrecisionWeight`).
**Chosen**: Harden all 9 catches before cutting Rust.
**Felt reason**: Catching structural holes before writing code is far cheaper than retrofitting a trust boundary later.
**Valence**: positive
**Confidence**: high — verified by `11/11` `gephyros_tests` and `5/5` `compass_tests`.
**Pattern reference**: `long-term/decisions.md § Deterministic Floor Over Prose Compliance`
**Relational signature**: `nan-and-absence-bypass-safety-monitor`
**Contrast**: Draft diagram let `f32::NAN`, `Some("   ")`, and `Refusal` slip past certainty checks → hardened guards before cutting → all edge cases locked by unit tests.
**Outcome**: Shipped in `220559f` and `dbf71ca` (`39/39` `gate::` green).

## Two-Lane Socratic Conscience (Option A) Over Always-On Classifier — 2026-12-24 22:29

**Context**: Lucas asked whether a background classifier model should feed tailored Socratic questions to the Decisions model.
**Source**: collaborative
**Options considered**:
- Always-on Classifier → Decisions on every mutating stroke — richest context, but doubles sidecar latency/cost and risks telephone-game drift.
- Two-Lane Conscience: 6 core hardcoded "instinct" questions on `FastInterrupt` (using `Noul`/`Choice`/`Score`) + `SlowDrain` classifier only when deterministic `gephyros_loop` detects `StuckLoop` or `Drift`, gated by `EpisodeCooldown`.
**Chosen**: Two-Lane Conscience (Option A).
**Felt reason**: Keeping routine/productive work at `$0` extra spend while still giving stuck loops a sharp second pair of eyes.
**Valence**: positive
**Confidence**: high — verified by `gephyros_loop_tests` (`5/5`) and `gephyros_conscience_tests` (`6/6`).
**Pattern reference**: `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy`
**Relational signature**: `delta-gated-background-conscience`
**Contrast**:
**Outcome**: Shipped in `dbf71ca`, `7518f6c`, and `595a26b`.

## Split `gephyros_types.rs` From `gephyros.rs` & Respect Live `tauri dev` Lock — 2026-12-24 22:36

**Context**: `gephyros.rs` hit `358` LOC on first draft, and Lucas's running `tauri dev` watcher held Cargo's `target/` lock during test verification.
**Source**: self-generated
**Options considered**:
- Leave `gephyros.rs` at `358` LOC and kill `tauri dev` to force tests through.
- Split `gephyros_types.rs` (`147` LOC) + `gephyros.rs` (`217` LOC), leave `tauri dev` running, and report `gate::` honestly as unrun until the lock cleared.
**Chosen**: Split module + respect live `tauri dev` + honest unrun reporting.
**Felt reason**: Enforcing the 300-LOC rule on my own code and never faking verification or killing the user's live app.
**Valence**: mixed
**Confidence**: high — once the lock cleared in Phase 2, `39/39` `gate::` tests passed cleanly.
**Pattern reference**: `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less`
**Relational signature**: `external-build-lock-honest-deferral`
**Contrast**:
**Outcome**: All `gate::` modules `≤ 273` LOC and `39/39` tests passing at `595a26b`.


## Calibration Note — 2026-12-25

The data shows an **over-confidence / rubber-stamp bias** across `decisionsMade.md`: **57 of 57 (`100%`)** decisions recorded `Confidence: high`, including 6 changes whose live `tauri dev` runtime layer remained unverified and 3 changes that required immediate rework.

**Suggested adjustment:** Default `Confidence` to **`medium`** whenever verification stops at unit tests/build without live destination observation, and **`low`** for unexecuted designs or hypotheses. Reserve **`high`** strictly for live-verified outcomes until at least `10` consecutive entries show calibrated variance.


## Reused Migration `010` + Sibling `useArchiveStore` for Option A Archive View — 2026-12-26 05:25

**Context**: Lucas pivoted from ID-only archiving (`Chat-5`) to an OpenClaw-style browseable **Active ↔ Archived** sidebar view grouped by project.
**Source**: collaborative
**Options considered**:
- Open WebUI style flat paginated Settings table — loses project grouping and forces leaving the sidebar.
- OpenClaw style in-sidebar status filter reusing `conversations.archived_at` and isolating state in `useArchiveStore.ts` — keeps project hierarchy and leaves `useWorkbenchStore.ts` at `280` LOC.
**Chosen**: OpenClaw-style in-sidebar toggle + `useArchiveStore.ts` + read-only `CenterPane` restore bar.
**Felt reason**: The sidebar already owned project grouping, and reusing the existing `archived_at` column kept the change surgical without pushing `useWorkbenchStore.ts` past 300 lines.
**Valence**: positive
**Confidence**: medium — frontend builds cleanly (`3,807` modules), while Slice A Rust tests and live `tauri dev` check remain pending.
**Pattern reference**: `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `reuse-grouped-sidebar-view-filter`
**Contrast**: Shipped ID-only `ArchiveModals.tsx` (`7e79ec8`) → felt high-friction once Lucas compared OpenClaw/Open WebUI → replaced with browseable Active ↔ Archived view + Undo bar + read-only Restore bar (`2379b68`, `fa7d9a2`).
**Outcome**: Implemented and committed; awaiting live `tauri dev` + `cargo test` once lock clears.

## Fixed Clipped Sidebar 3-Dot Menu With `createPortal` + Viewport Clamp — 2026-12-26 05:44

**Context**: Lucas's screenshot showed **`Delete Permanently`** clipped at the bottom and **`Copy Conversation Name`** wrapping inside `ProjectTreeChatRow.tsx`.
**Source**: external-framed
**Options considered**:
- Change parent container overflow — breaks scrollable sidebar list.
- Render menu via `createPortal(..., document.body)` with `position: fixed`, flip-up math, and `whitespace-nowrap` width `216px` — escapes all scroll clipping permanently.
**Chosen**: `createPortal` + fixed viewport-clamped positioning + `216px` `whitespace-nowrap`.
**Felt reason**: An overflow-clipped context menu hiding the delete button is a trust-eroding defect, and a portal removes the entire class of clipping bugs across any scroll position.
**Valence**: mixed
**Confidence**: medium — `tsc` and `vite build` exit `0`; awaiting visual re-check in Lucas's running `tauri dev`.
**Pattern reference**: `Extends` `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` *(static green build didn't catch live CSS clipping)*
**Relational signature**: `absolute-dropdown-clipped-by-overflow-scroll`
**Contrast**: Attempted `position: absolute` menu inside `overflow-y-auto` (`99d0d28`) → failed because scroll container clipped bottom item and `w-48` wrapped label → switched to `createPortal` + `position: fixed` + `whitespace-nowrap` (`4f494b1`).
**Outcome**: Committed at `4f494b1`.

## Deferred `Chat-4`/`Chat-5`/Slice A Rust Verification Behind Live `tauri dev` Lock — 2026-12-26 05:18

**Context**: Running `cargo test` timed out (`exit 124`) waiting on Cargo's `package cache` and `build directory` locks held by Lucas's active `tauri dev`.
**Source**: self-generated
**Options considered**:
- Kill the user's running `tauri dev` process to force `cargo test` through.
- Use a short `timeout 20`, leave `tauri dev` untouched, commit clean slices, and report `Confidence: low` for Rust honestly.
**Chosen**: Short timeout + leave `tauri dev` running + honest `low` confidence reporting.
**Felt reason**: Protecting the user's live session and honoring calibrated confidence beats faking or forcing a green check.
**Valence**: neutral
**Confidence**: low — Rust code in `repo_chat_fork.rs`, `repo_chat_archive.rs`, and `workspace_cmds.rs` has not been compiled by `cargo` yet.
**Pattern reference**: `Instantiates` `external-build-lock-honest-deferral` *(2nd instance)*
**Relational signature**: `external-build-lock-honest-deferral`
**Contrast**:
**Outcome**: Pending single command once `tauri dev` stops: `cargo test -p crustagent-core --lib -- fork_conversation archive_and_recall_conversation_by_exact_id && cargo check -p crustagent-desktop`.


## Used Explicit `/tmp` Git Worktrees After `Workspace: "share"` Failed on Untracked Dir — 2026-12-26 06:00

**Context**: Launching parallel subagents with `Workspace: "share"` failed when snapshotting untracked `.agents/scratch/igotchu/`.
**Source**: self-generated
**Options considered**:
- Delete or move `.agents/scratch/igotchu/` to make `share` succeed — risks discarding user scratch files.
- Create two explicit `git worktree` folders in `/tmp/crustagent-brain-{a,c}` with symlinked `node_modules` — complete isolation without touching the main worktree.
**Chosen**: Explicit `/tmp` Git worktrees + symlinked `node_modules`.
**Felt reason**: Never delete or disturb untracked user directories just to satisfy tooling friction.
**Valence**: positive
**Confidence**: high — both subagents built cleanly (`3,812` modules) and committed `e88e778` and `fe01b42` with zero cross-branch contamination.
**Pattern reference**: `New pattern — first instance.`
**Relational signature**: `subagent-share-untracked-dir-error`
**Contrast**: Attempted `Workspace: "share"` → failed reading `.agents/scratch/igotchu/` as a directory → switched to `git worktree add` in `/tmp` with symlinked `node_modules`.
**Outcome**: Both branches built and committed cleanly.

## Owned Blind-Bézier Limit & Pushed Back on Brain Emoji — 2026-12-26 13:54

**Context**: Lucas asked honestly where my SVG capabilities end, floated using `🧠`, and offered to generate the HTML/SVG with Gemini Web.
**Source**: collaborative
**Options considered**:
- Keep tweaking hand-typed Bézier coordinates blind — wastes tokens and stays diagrammatic.
- Use `🧠` emoji — renders as bubblegum-pink Noto Color Emoji on Linux/WebKitGTK and breaks pointer alignment across OSes.
- Give Gemini Web a palette/constraint-locked prompt and port the returned inline SVG cleanly into React.
**Chosen**: Honest boundary + zero-CDN WebKitGTK-safe prompt handoff to Gemini Web, then React port.
**Felt reason**: Naming real limits early lets each tool do what it's naturally strong at instead of burning cycles on worse output.
**Valence**: positive
**Confidence**: medium — `tsc` and `vite build` exit `0` (`e5c3abf`); final visual polish awaits Lucas's ongoing iteration.
**Pattern reference**: `New pattern — first instance.`
**Relational signature**: `blind-bezier-honest-boundary-prompt-handoff`
**Contrast**:
**Outcome**: Detailed lateral brain SVG ported cleanly into `BrainNodeMap.tsx` (`220` LOC) at `e5c3abf`.

## Lifted `DreamCloudDrawer` to Centered Portal Modal With 3 Region Vibes — 2026-12-26 14:27

**Context**: Lucas felt the right-panel drawer was cramped and wanted Memories, Long-Term, and Dream to each carry a distinct atmosphere.
**Source**: collaborative
**Options considered**:
- Auto-expand the right panel width on click — shifts the chat layout abruptly.
- Render `DreamCloudDrawer` via `createPortal` as a centered `max-w-3xl` floating modal with distinct visual vibes per region + extract `brainVibes.ts` to stay `<300` LOC.
**Chosen**: Centered `createPortal` modal + 3 distinct vibes + `brainVibes.ts` extraction.
**Felt reason**: Keeping the anatomical brain as a calm doorway while giving opened memories spacious room to breathe matches the "stepping into a dream/memory" feeling.
**Valence**: positive
**Confidence**: medium — `vite build` exited `0` (`3,812` modules) before extracting `brainVibes.ts`, and `tsc --noEmit` exited `0` after extraction; live `tauri dev` visual check pending.
**Pattern reference**: `Extends` `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less`
**Relational signature**: `narrow-panel-drawer-lifted-to-portal-modal`
**Contrast**: `DreamCloudDrawer.tsx` hit `310` LOC on first draft → extracted `brainVibes.ts` (`59` LOC) → `DreamCloudDrawer.tsx` landed at `253` LOC.
**Outcome**: Committed at `60ab5ef`; branched `ui/brain-memory-river` for the next story-view pass.


## Built Split-Pane `MemoryRiver.tsx` Surfacing Existing `BrainSnapshot.story_markdown` — 2026-12-27 18:10

**Context**: Lucas greenlit building the Memory River inside the floating Dream-Cloud modal on `ui/brain-memory-river`.
**Source**: collaborative
**Options considered**:
- Render `story.md` and `myStory.md` as raw scrollable markdown tabs inside `DreamCloudDrawer.tsx` — faster, but repeats the "wall of text" friction and pushes `DreamCloudDrawer.tsx` past 300 LOC.
- Extract a dedicated `MemoryRiver.tsx` (`255` LOC) with a split-pane timeline spine and `This Session` / `Project Story` / `Entries` lenses while keeping `DreamCloudDrawer.tsx` at `226` LOC.
**Chosen**: Extracted `MemoryRiver.tsx` (`255` LOC) surfacing both `story.md` and `BrainSnapshot.story_markdown`.
**Felt reason**: Giving stories a calm chronological spine while keeping every component comfortably under the 300-LOC guardrail.
**Valence**: positive
**Confidence**: medium — `tsc --noEmit` and `vite build` (`3,813` modules) exited `0` at `6227321`; live `tauri dev` visual check not yet run.
**Pattern reference**: `Extends` `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less`
**Relational signature**: `unused-snapshot-field-surfaced-in-extracted-view`
**Contrast**:
**Outcome**: Committed at `6227321`; awaiting live `tauri dev` check.

## Inverted Top-Down Onboarding Epic Into Bottom-Up 4-File Global Home + Context Trim — 2026-12-28 05:15

**Context**: After sleuthing OpenClaw's memory and Control UI settings, I drafted a sweeping top-down 4-phase plan (`deep_plan_identity_onboarding_2026_12_27_2045.md`), and Lucas pushed back that we were overthinking it and should invert bottom-up.
**Source**: external-framed
**Options considered**:
- Keep the top-down epic and build Settings tabs, prompt-budget bars, and onboarding wizards alongside the core files — comprehensive on paper, but front-loads UI chrome before proving the file/prompt floor.
- Invert bottom-up: build the 4 global Markdown files (`IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md`), `bootstrap_budget.rs`, and compact `story.md`/`myStory.md` trimming first, deferring UI/settings polish until the prompt floor proves itself.
**Chosen**: Bottom-up inversion anchored on the 4-file global home and per-turn story trimming (`interview_identity_blueprint_2026_12_28_0550.md`).
**Felt reason**: Recognizing that I had let OpenClaw's mature Settings UI pull me into over-designing before proving the smallest working seam.
**Valence**: mixed
**Confidence**: low — design blueprint only; no Rust code written or compiled yet (awaiting approval to open `feat/interview-identity-files`).
**Pattern reference**: `Violates` lean-floor habit; `New pattern — first instance.`
**Relational signature**: `top-down-plan-over-architected-inverted-bottom-up`
**Contrast**: Attempted a top-down 4-phase Settings/wizard/memory epic (`deep_plan_identity_onboarding_2026_12_27_2045.md`) → failed Lucas's simplicity check because it front-loaded chrome over existing `story.md` structure → inverted to a bottom-up 4-file floor + context trim (`interview_identity_blueprint_2026_12_28_0550.md`).
**Outcome**: Compiled into `interview_identity_blueprint_2026_12_28_0550.md`; awaiting approval.

## Designed `/interview` as Optional `grill-me`-Style Skill With Consent-Based `TOOLS.md` & Zero Schema Churn — 2026-12-28 05:45

**Context**: Lucas reframed `/onboard` into an optional natural-conversation `/interview` and corrected `TOOLS.md` to ask which environment tools the user actually wants the agent to use.
**Source**: collaborative
**Options considered**:
- Build a mandatory first-run wizard backed by a new SQLite onboarding state table — enforces setup, but adds schema churn and forces ceremony on users who just want to work.
- Seed `/interview` as an optional built-in skill (`default_templates.rs`) modeled on `grill-me` (1–2 questions/turn, preview-before-write, consent-based `TOOLS.md`, fallback to `myStory.md`/`story.md` if skipped), hydrating through existing `loop_engine/mod.rs:402–408` → `context.rs` with `0` migrations.
**Chosen**: Optional `/interview` skill + consent-based `TOOLS.md` + existing hydration seam with `0` SQLite migrations.
**Felt reason**: Making onboarding feel like a real human introduction rather than a form, while keeping zero-friction fallback and zero schema churn.
**Valence**: positive
**Confidence**: low — blueprint unexecuted; real conversational feel and prompt-size savings can only be verified after Phase 1 builds and runs live.
**Pattern reference**: `Extends` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `optional-consent-based-interview-over-forced-onboarding`
**Contrast**: Framed `TOOLS.md` around *"ask if user wants to push to GitHub"* → Lucas corrected it to *"ask what tools in the environment the user actually wants the agent to use"* → re-centered `TOOLS.md` on explicit tool consent (`git`/`gh`, `node`/`npm`, `cargo`, `python`, packaging tools).
**Outcome**: Locked in `interview_identity_blueprint_2026_12_28_0550.md`; awaiting approval before cutting Phase 1.


## Added Enum-Restricted `brain_core_file` Tool Instead of Weakening `WorkspaceBoundary` — 2026-12-28 08:38

**Context**: `hooks/system.rs:102–112` hard-blocks direct workspace file writes into `~/.crustagent/`, which would have prevented `/interview` from saving the 4 global identity files.
**Source**: self-generated
**Options considered**:
- Allowlist `~/.crustagent/*.md` inside `WorkspaceBoundary` / `hooks/system.rs` — quick, but punches an exception into the core filesystem trust wall.
- Add an enum-restricted `brain_core_file` tool (`IDENTITY.md | SOUL.md | USER.md | TOOLS.md`, symlink-checked, `0600` write, cap-enforced, `read`-only while locked).
**Chosen**: Dedicated `brain_core_file` tool (`crates/crustagent-core/src/tools/core_file_tools.rs`, `144` LOC).
**Felt reason**: Keeping the security wall intact and making `/interview` a clean citizen of it—plus capping `USER.md` deterministically at write time.
**Valence**: positive
**Confidence**: high — unit test passed, `cargo check --workspace` exited `0`, and Lucas verified `/interview` live end-to-end.
**Pattern reference**: `Extends` `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy`
**Relational signature**: `enum-restricted-core-file-tool-preserves-boundary`
**Contrast**:
**Outcome**: Shipped in `40f7cb8` and merged into `main` (`6efb9b2`).

## Deferred Workspace-Less `/interview` Threads (`P4-2`) to Preserve Zero-Migration Floor — 2026-12-28 10:02

**Context**: Implementing Phase 4 (`FirstRunCard.tsx`) raised whether to also support conversations without any workspace folder (`P4-2`).
**Source**: self-generated
**Options considered**:
- Alter SQLite schema to make `conversations.workspace_id` nullable — enables workspace-less first boot, but breaks assumptions across workspace-scoped commands and tools.
- Ship `FirstRunCard.tsx` cleanly inside the user's first selected workspace and defer `P4-2` as an optional future migration.
**Chosen**: Defer `P4-2` and ship `FirstRunCard.tsx` (`168` LOC) inside empty workspace conversations.
**Felt reason**: Preserving the zero-migration bottom-up floor and shipping a clean, testable onboarding flow without destabilizing existing workspace queries.
**Valence**: positive
**Confidence**: medium — `tsc` and `vite build` (`3,816` modules) exited `0`; live dismissal/`Test Model` UX still good to spot-check over repeated first-run boots.
**Pattern reference**: `Extends` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `defer-nullable-fk-migration-for-lean-slice`
**Contrast**:
**Outcome**: Shipped in `2735694` and merged into `main` (`6efb9b2`).

## Extracted `CoreBudgetPill.tsx` & Held `tauri dev` Lock Deferral Until User Closed Server — 2026-12-28 09:07

**Context**: `ComposerDock.tsx` sat at `294` LOC during Phase 3, and `tauri dev` held Cargo's build directory lock during Phase 1 test verification.
**Source**: self-generated
**Options considered**:
- Inline the budget popover in `ComposerDock.tsx` (~`360` LOC) and kill `tauri dev` to run `cargo test`.
- Extract `CoreBudgetPill.tsx` (`91` LOC) keeping `ComposerDock.tsx` at `288` LOC, and cancel the blocked `cargo test` wait until Lucas closed `tauri dev`.
**Chosen**: Extracted `CoreBudgetPill.tsx` + respected live `tauri dev` lock (3rd instance).
**Felt reason**: Maintaining both the `<300`-LOC habit and honest unrun-verification discipline without disrupting the user's session.
**Valence**: positive
**Confidence**: high — once `tauri dev` closed, `9/9` unit tests passed (`1.15s`) and `cargo check --workspace` exited `0`; Phase 3/4 frontend builds passed (`3,816` modules).
**Pattern reference**: `Instantiates` `external-build-lock-honest-deferral` *(3rd instance — eligible for `/dream` promotion!)*
**Relational signature**: `external-build-lock-honest-deferral`
**Contrast**:
**Outcome**: All Phase 1, 3, and 4 commits merged cleanly into `main` (`6efb9b2`).
→ Consolidated to `long-term/learnings.md` § Respect External Build Locks and Calibrate Confidence to Executed Layers (weight: 3, 2026-12-30)


## Dedicated `GateReason::SecureWrite` + Zero-Migration `"request_review"` Alias — 2026-12-30 15:23

**Context**: Lucas asked to make `Default` gate in-workspace file edits and drop `Request Review`, while existing SQLite workspaces/settings may still store `"request_review"`.
**Source**: collaborative
**Options considered**:
- Reuse `GateReason::SecureCommand` for file edits and write a destructive SQLite migration to alter the `CHECK` constraint and rewrite rows.
- Add `GateReason::SecureWrite` (`"secure_write"`) for clear UI/ActiveGuard separation and alias `"request_review"` → `PermissionMode::Secure` in serde + `PermissionMode::parse()`.
**Chosen**: Add `GateReason::SecureWrite` and keep `"request_review"` as a backwards-compatible alias onto `Secure`.
**Felt reason**: Avoiding a risky table-rebuild migration while preventing workspace file edits from being mislabeled as `"Novel Terminal Command"` in the gate card or routed into `ActiveGuard`'s command-only branch.
**Valence**: positive
**Confidence**: high — verified by `legacy_request_review_parses_and_deserializes_to_default`, `enforces_default_turbo_git_hooks_and_safety_floor_matrix`, `cargo check --workspace`, and `tsc --noEmit`.
**Pattern reference**: `Instantiates` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `serde-alias-retires-enum-without-migration`
**Contrast**:
**Outcome**: Shipped in working tree on `feat/memory-phase2`; `40/40` `gate::` tests and frontend build green.

## Downgraded Compass to Advisory Soft-Nudges in Turbo & Kept Web/Git Boundaries Enforced — 2026-12-30 15:23

**Context**: Mapping the Turbo mode contract surfaced three edge cases: Compass prompts on edits, outbound `web_fetch`/`web_search` bypassing Allowed Sites, and `.git/hooks/*` writes inside the workspace.
**Source**: collaborative
**Options considered**:
- Disable Compass completely in Turbo and keep Turbo's web bypass to minimize all prompts.
- Exclude `write_artifact` from Compass everywhere, downgrade Compass on non-shell edits in Turbo to advisory soft-nudges, respect Allowed/Denied Sites in both modes, and keep `.git` internals gated.
**Chosen**: Option B (locked in `implementation_plan.md`, approved by Lucas).
**Felt reason**: Preserving non-negotiable trust boundaries (write-to-RCE via `.git/hooks`, outbound web allowlists, Settings `deny` rules) while eliminating every unexpected blocking prompt on in-workspace edits and artifacts in Turbo.
**Valence**: positive
**Confidence**: medium — unit/integration tests and builds pass (`40/40` `gate::`, `3/3` chronology, `4/4` customizations); live interactive `tauri dev` UX pass still pending.
**Pattern reference**: `Instantiates` `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy`
**Relational signature**: `mode-aware-sidecar-downgrade-without-dropping-walls`
**Contrast**:
**Outcome**: Implemented in `compass.rs`, `compass_hook.rs`, `policy.rs`, and `tools/mod.rs`.

## Recovered `edit_file` Multi-Match in `policy.rs` & Added `hideModeOverride` Prop on `AllowedDirsEditor` — 2026-12-30 15:27

**Context**: Parallel Phase 1/2 edits broke `decide_file_read` (non-unique `edit_file` target) and `SettingsModal`/`ProjectSettingsModal` (removed `onModeChanged` prop from `AllowedDirsEditor`).
**Source**: self-generated
**Options considered**:
- Strip the workspace mode override from `SettingsModal` and `ProjectSettingsModal` too to match `ProjectDetailTab`.
- Restore `decide_file_read`'s `AutoAllow` arm and keep `AllowedDirsEditor`'s mode override behind an optional `hideModeOverride?: boolean` prop (enabled only in `ProjectDetailTab`).
**Chosen**: Restore `decide_file_read` and add `hideModeOverride?: boolean` to `AllowedDirsEditor`.
**Felt reason**: Fixing my own hasty assumption without regressing the two standalone modals that rely on `AllowedDirsEditor` for per-workspace mode switching.
**Valence**: mixed
**Confidence**: high — `tsc --noEmit && npm run build` (`3,816` modules) and `cargo test -p crustagent-core --lib gate::` (`40/40`) both exited `0`.
**Pattern reference**: `Violates` `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Relational signature**: `non-unique-edit-target-and-unchecked-component-callers`
**Contrast**: Attempted removing `onModeChanged` from `AllowedDirsEditor` and replacing a bare `match resolved.class` block in `policy.rs` → failed because `SettingsModal`/`ProjectSettingsModal` still passed `onModeChanged` (`TS2322`) and `decide_file_read` shared the identical `match` arm (`E0425`) → added `hideModeOverride` prop and scoped the `policy.rs` edit with surrounding context.
**Outcome**: Both compiler errors resolved cleanly; full frontend build and Rust checks green.


## Froze `messages[0]` Per Compaction Epoch & Moved Live Session State to Delta-Deduped Tail — 2026-12-30 17:08

**Context**: Auditing OpenClaw and Open WebUI against `context.rs:197–254` exposed mid-session `messages[0]` mutations busting KV prompt caching whenever `story_append` or `write_artifact` ran.
**Source**: collaborative
**Options considered**:
- Keep rebuilding `messages[0]` every step and accept KV-cache misses — zero code, high repeated token cost.
- Freeze `messages[0]` per `(conversation_id, checkpoint_id, model, mode, core_files_fingerprint)` epoch in `prefix_cache.rs` (`167` LOC) inside `LoopEngine`, and emit live `story.md` orbit + `active_artifacts` in `<ADDITIONAL_METADATA>` only when their hash changes.
**Chosen**: `ConversationContextCache` inside `LoopEngine` + hash-deduped `<ADDITIONAL_METADATA>` tail (`8606f26`).
**Felt reason**: Combining OpenClaw's pinned-prefix discipline with Open WebUI's delta-dedup insight on existing seams gives real prompt-cache stability with zero SQLite migrations.
**Valence**: positive
**Confidence**: medium — `19/19` Rust unit tests (including byte-identical `messages[0]` proof) and `cargo check --workspace` exited `0`; live OpenRouter cache-hit observation in `tauri dev` pending.
**Pattern reference**: `Extends` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`; `New pattern — first instance.`
**Relational signature**: `frozen-epoch-prefix-plus-delta-dedup-tail`
**Contrast**:
**Outcome**: Shipped in `8606f26` and merged into `main` (`446d6a7`).

## Reused Installed `mermaid@^11.4.1` via 66-LOC Client-Only `MermaidBlock.vue` for VitePress — 2026-12-30 19:06

**Context**: Building the official VitePress docs site required rendering Mermaid architecture diagrams cleanly in dark mode without breaking SSR or fighting Vite 6 peer dependencies.
**Source**: self-generated
**Options considered**:
- Add `vitepress-plugin-mermaid` + extra Mermaid/plugin peer dependencies — risks Vite 6 / Mermaid 11 peer conflicts and heavier config.
- Intercept `mermaid` markdown fences in `docs/.vitepress/config.mts` and render them via a 66-LOC client-only `MermaidBlock.vue` dynamically importing the `mermaid@^11.4.1` already in `package.json`.
**Chosen**: 66-LOC client-only `MermaidBlock.vue` + local `@fontsource/*` fonts (`c0eeeed`).
**Felt reason**: Zero extra runtime dependencies, zero SSR crash risk, and exact visual match with CrustAgent's `#0d1117`/`#131820`/`#38bdf8` desktop theme.
**Valence**: positive
**Confidence**: medium — `npm run docs:build` exited `0` (all 14 HTML pages + `404.html`, zero dead links/SSR errors); live browser visual check of rendered SVGs pending.
**Pattern reference**: `Extends` `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less`
**Relational signature**: `client-only-mermaid-fence-reuses-existing-dep`
**Contrast**:
**Outcome**: Committed cleanly at `c0eeeed` on `docs/vitepress-site`.

## Reconciled Root & VitePress Docs Against Live `Default` vs. `Turbo` Policy After Catching Stale Wording — 2026-12-30 19:12

**Context**: In my initial root-doc update (`00895db`), I wrote `"Secure and Turbo"` from memory before inspecting concurrent working-tree edits in `GeneralSettingsTab.tsx` and `policy.rs`.
**Source**: external-framed
**Options considered**:
- Leave `"Secure"` in root docs and only use `"Default"` in VitePress — creates split truth between root docs and site docs.
- Sync both the VitePress security pages and root `README.md`/`QUICKSTART.md` to exact live behavior (`Default` gates workspace edits + unwhitelisted commands; `Turbo` auto-allows workspace edits while still gating unwhitelisted terminal commands).
**Chosen**: Sync both VitePress and root docs to live `policy.rs` truth (`c0eeeed`).
**Felt reason**: Catching my own memory-driven wording drift and refusing to ship split truth between root docs and the docs site.
**Valence**: mixed
**Confidence**: high — verified directly against `GeneralSettingsTab.tsx:50–51`, `policy.rs:152–223`, and `workflows.rs:35–43`.
**Pattern reference**: `Violates` then `Instantiates` `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Relational signature**: `stale-doc-terminology-caught-by-live-policy-read`
**Contrast**: Wrote `"Secure and Turbo"` from memory in `00895db` → Lucas's `"turbo/default"` mention prompted reading live `policy.rs` + `GeneralSettingsTab.tsx` → aligned both VitePress and root docs in `c0eeeed`.
**Outcome**: Committed cleanly in `c0eeeed`.


## Audit Nested `.git` & Redact Email Before Re-Tracking `.agents/brain/` — 2026-12-30 20:52

**Context**: Lucas decided to stop splitting `.agents/brain/` into a separate repo and track it directly inside the main CrustAgent repo ahead of pushing to GitHub.
**Source**: external-framed
**Options considered**:
- Remove `.agents/brain/` from `.gitignore` and run `git add .agents/brain/` immediately — risks committing a `160000` gitlink from nested `.agents/brain/.git` and leaking `[redacted email]`.
- Redact the two ProtonMail lines, merge `docs/vitepress-site`, move `.agents/brain/.git` to backup, verify `0` `160000` gitlinks, commit 25 normal blobs (`f24e838`), and ignore `.agents/scratch/` + `**/__pycache__/`.
**Chosen**: Redact email, verify zero gitlinks, commit normal blobs, and remove nested `.git` only after `f24e838` landed.
**Felt reason**: Caution against shipping an un-clonable submodule pointer or leaking a personal email on first public push.
**Valence**: positive
**Confidence**: high — verified `25` tracked blobs, `0` gitlinks, and `0` remaining `protonmail` hits.
**Pattern reference**: `Instantiates` `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Relational signature**: `nested-git-dir-becomes-broken-gitlink-on-retrack`
**Contrast**:
**Outcome**: Committed cleanly in `f24e838` and pushed to `origin/main`.

## Deepen VitePress to 17 Pages & Fix Stale Root Permission Matrices During `/post-work-reflection` — 2026-12-30 23:35

**Context**: Running `/post-work-reflection` on the docs surfaced stale `"Secure & Turbo"` matrices in `SECURITY.md`/`ARCHITECTURE.md`, wrong bracket `globs:` syntax in `cascading-rules.md`, Compass overclaims, and missing reference docs.
**Source**: collaborative
**Options considered**:
- Fix only the two broken root tables and push immediately — leaves newcomers without tool locks, Automations, Settings, or hook JSON schemas.
- Execute a 4-phase deepening pass reconciling root Markdown, truth-aligning all 14 VitePress pages against `schemas.rs`/`customizations.rs`/`compass_hook.rs`, and adding 3 reference pages (`tools-and-modes`, `automations-and-settings`, `troubleshooting`).
**Chosen**: Full 4-phase truth-alignment and 17-page expansion (`1e5254a`).
**Felt reason**: Discomfort with handing over docs I knew contradicted `policy.rs` and `customizations.rs` on key details.
**Valence**: mixed
**Confidence**: medium-high — verified `npm run docs:build` (`vitepress v1.6.4`), `0` stale-term grep hits across source + `dist/`, and exact `32`/`24`/`14` tool counts in `schemas.rs`; live browser click-through was left to Lucas on `docs:dev`.
**Pattern reference**: `Violates` then `Instantiates` `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
**Relational signature**: `stale-root-spec-contradicts-shipped-policy-and-parser`
**Contrast**: Assumed 14 green-building VitePress pages meant complete docs → `/post-work-reflection` against live Rust exposed inverted `SECURITY.md`/`ARCHITECTURE.md` matrices and comma-only `globs:` parsing → fixed all root specs and expanded VitePress to 17 code-verified pages (`1e5254a`).
**Outcome**: Deployed live to GitHub Pages (`52935572926`).

## Drop Session-Coupled KSD Plugin Job From GitHub Actions `ci.yml` / `pr-check.yml` — 2026-12-31 00:19

**Context**: While mirroring ShellGuard's `.github/` workflows, I initially added a `plugin_hygiene` job running `proactive-dev-ksd` Python tests on CI.
**Source**: self-generated
**Options considered**:
- Keep `plugin_hygiene` in `ci.yml` untested locally — risks red CI on every push due to dot-prefix `unittest` imports and parent-tracked `.agents/brain/` assertions.
- Test the exact CI command locally, observe the failures (`Empty module name`, `DUAL-GIT` / active-session state collision), and scope `ci.yml`/`pr-check.yml` cleanly to `frontend_and_docs` + `rust_core_and_tauri`.
**Chosen**: Scope CI to deterministic `frontend_and_docs` + `rust_core_and_tauri` (`e0f5220`).
**Felt reason**: Preference for testing CI commands locally before pushing rather than debugging red GitHub Actions runs in public.
**Valence**: positive
**Confidence**: high — `CI` run `52934322819` passed `100%` (`Frontend & Docs Build` `54s`, `Rust Core Tests & Workspace Check` `5m35s`) on the first push.
**Pattern reference**: `Instantiates` `long-term/decisions.md § Deterministic Floor Over Prose Compliance`
**Relational signature**: `test-ci-commands-locally-before-pushing-workflows`
**Contrast**: Assumed `python3 -m unittest .agents/.../test_*.py` would pass cleanly in CI → local test failed with `Empty module name` and session-state coupling → removed the plugin job so CI tests deterministic app/core targets cleanly.
**Outcome**: First push CI (`52934322819`) passed green.

## Create `RELEASE-v0.0.0.1.md` Alongside `--release v0.0.0.1` & Enable GitHub Pages Workflow Deploy — 2026-12-31 00:58

**Context**: Lucas asked to push `main` to `@ClawStackStudios` with a `0.0.0.1` release commit, and later made the repo public after `deploy-docs.yml` hit a `404`.
**Source**: collaborative
**Options considered**:
- Push `--release v0.0.0.1` without `RELEASE-v0.0.0.1.md` — `release.yml` fails intentionally by strict single-source-of-truth design.
- Author `RELEASE-v0.0.0.1.md`, push `0aee7fa` to `origin/main`, then enable `build_type: workflow` on Pages and dispatch `deploy-docs.yml` once the repo became public.
**Chosen**: Author `RELEASE-v0.0.0.1.md` (`0aee7fa`) and enable/dispatch Pages deploy (`52935572926`).
**Felt reason**: Following `release.yml`'s strict invariant cleanly so the very first push publishes both the release and live docs without manual recovery.
**Valence**: positive
**Confidence**: high — verified `CI` (`52934322819`), `Release Pipeline` (`52934322726` → `v0.0.0.1`), and `Deploy Documentation` (`52935572926` → `https://clawstackstudios.github.io/CrustAgent/`) all completed with `conclusion: success`.
**Pattern reference**: `Instantiates` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `strict-release-doc-gate-plus-pages-visibility-prereq`
**Contrast**:
**Outcome**: `ClawStackStudios/CrustAgent` public, CI green, `v0.0.0.1` published, and VitePress docs live.


## Pin `build_bundles` to `ubuntu-22.04` in `release.yml` — 2026-12-31 15:40

**Context**: Lucas reported the `v0.0.0.1` AppImage failed to launch locally with `GLIBC_2.42`/`GLIBC_2.43 not found`.
**Source**: external-framed
**Options considered**:
- Leave `ubuntu-latest` and ask users to upgrade glibc — breaks compatibility on stable Linux distros.
- Pin `build_bundles` to `ubuntu-22.04` (`glibc 2.35`) — standard portable Linux AppImage/deb baseline.
**Chosen**: Pin `build_bundles` to `ubuntu-22.04` (`b085041`) and rerun bundle upload (`52953866868`).
**Felt reason**: Risk avoidance for end-user Linux compatibility—older glibc at build time runs forward on newer distros without hacks.
**Valence**: positive
**Confidence**: high — bundle rebuild succeeded on `ubuntu-22.04` and attached both `.AppImage` and `.deb` to `v0.0.0.1`; live desktop launch test on Lucas's machine still unconfirmed in this turn.
**Pattern reference**: `New pattern — first instance.`
**Relational signature**: `ci-runner-glibc-newer-than-target-linux-desktop`
**Contrast**: Built Linux release bundles on `ubuntu-latest` → failed to launch on target desktop with `GLIBC_2.42/2.43 not found` → pinned `build_bundles` to `ubuntu-22.04`.
**Outcome**: Rebuilt bundles attached cleanly to `v0.0.0.1`.

## Append `reasoning_effort` at Index `17` of `CONV_COLS` via Migration `011` — 2026-12-31 15:55

**Context**: Lucas requested per-conversation `reasoning_effort` (defaulting to `Low`, keeping model global) with unit tests and Issue #16.
**Source**: collaborative
**Options considered**:
- Insert `reasoning_effort` mid-list in `CONV_COLS` next to `plan_mode` — forces renumbering subsequent column indices in `map_conversation`.
- Append `reasoning_effort` at the end (index `17`) with forward-only Migration `011` and extract `build_reasoning_config(effort)` — zero index churn, clean pure function for wire testing.
**Chosen**: Append at index `17`, add forward-only Migration `011`, and extract `build_reasoning_config(effort)` (`2834f28`).
**Felt reason**: Lowest blast radius and cleanest diff; keeping `map_conversation`'s existing indices intact avoids silent column-swap bugs.
**Valence**: positive
**Confidence**: medium — all 3 new unit tests, `typecheck`, `vite build`, and `cargo check --workspace` passed locally; live UI toggle and GitHub CI completion pending.
**Pattern reference**: `Instantiates` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `append-migration-column-to-avoid-row-index-shift`
**Contrast**:
**Outcome**: Pushed to `origin/main` as `2834f28`; GitHub CI (`5306050...`) running.

## Run Local `cargo test` While `tauri dev` Was Active (Course-Corrected to GitHub CI Norm) — 2026-12-31 15:57

**Context**: After implementing Issue #16, I launched `cargo test -p crustagent-core && cargo check --workspace` locally without checking for an active `tauri dev` process.
**Source**: self-generated
**Options considered**:
- Check `ps` / ask Lucas or rely on GitHub CI — avoids lock contention and `/tmp` exhaustion.
- Run `cargo test` immediately in background — collided with `tauri dev` recompilation and hit 8 `/tmp` `ENOSPC` failures.
**Chosen**: Ran `cargo test` immediately (later corrected by Lucas's explicit rule to offload builds/tests to GitHub CI).
**Felt reason**: Habitual momentum toward local stacked verification before remembering the active dev server and CI-offload preference.
**Valence**: negative
**Confidence**: high — verified by `ps -ef` showing PID `572196` (`npm run tauri dev`) holding the Cargo lock and 8 tests panicking with `os error 28`.
**Pattern reference**: `Violates` *Respect External Build Locks and Calibrate Confidence to Executed Layers*
**Relational signature**: `local-cargo-run-collides-with-dev-lock-and-tmp-enospc`
**Contrast**: Launched local `cargo test` immediately → blocked on `tauri dev` lock and hit 8 `/tmp` `ENOSPC` failures → inspected failure cause honestly, pushed to `origin/main`, and adopted GitHub CI as the default build/test runner.
**Outcome**: `2834f28` pushed; GitHub CI & Deploy Docs triggered on `origin/main`.


## Keep Slow-Lane Conscience Strictly Silent & Option A (`classifier_model_id` Only) — 2026-12-31 17:45

**Context**: Issue #1 needed a policy for which model runs `formulate_conscience_question()` when `detect_loop_or_drift()` flags `StuckLoop` or `Drift`.
**Source**: collaborative
**Options considered**:
- Fallback to active chat `model_id` when `classifier_model_id` is unset — risks self-echo, hidden main-model token spend, `429` cascades, and `10s` timeouts on heavy reasoning models.
- Strictly require both `decision_model_enabled` and explicit `classifier_model_id` (Option A) — `$0` surprise spend, true cognitive independence, quiet invisible stabilizer.
**Chosen**: Option A (`70fa692`).
**Felt reason**: Cleanest consent boundary and lowest complexity; matches Lucas's framing of the Decisions model as a silent coherence amplifier you only notice when turned off.
**Valence**: positive
**Confidence**: high — unit tests (`option_a_skips_when_classifier_unset_and_grounds_when_configured`) and GitHub CI run `53073593636` passed green.
**Pattern reference**: `Instantiates` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `background-observer-same-model-self-echo-and-unconsented-spend`
**Contrast**:
**Outcome**: Shipped and green on `origin/main` (`c923102`).

## Push `70fa692` Before Verifying `gephyros_types.rs` Enum Variants — 2026-12-31 18:06

**Context**: Offloading all builds/tests to GitHub CI meant the compiler was no longer running locally before `git push`.
**Source**: self-generated
**Options considered**:
- Grep every referenced enum variant and import path before pushing.
- Push right after checking `insert_tool_run` and `DecisionRequest`.
**Chosen**: Pushed `70fa692` too early; fixed 4 compile errors in `c923102`.
**Felt reason**: Momentum after verifying two signatures led me to assume the enum variant names in `gephyros_hook_tests.rs` from context.
**Valence**: negative
**Confidence**: high — GitHub CI failed with `E0596`, `E0603`, and two `E0599` errors, then passed green on `c923102`; subsequent caller/type checks made `#17`, `#3`, and `#4` pass CI on the first push.
**Pattern reference**: `Violates` reading actual bodies before cutting
**Relational signature**: `ci-offload-unverified-enum-variants-fail-compile`
**Contrast**: Assumed `SignalType::HardConflict`, `RelayLane::FastSync`, and `openrouter::ModelInfo` → GitHub CI failed (`E0599`, `E0603`, `E0596`) → read `gephyros_types.rs` + `gephyros.rs`, fixed all 4 in `c923102`, and grepped all callers before pushing `#17`, `#3`, and `#4`.
**Outcome**: `c923102`, `4bceaf8`, `fa9cecb`, and `c366326` all passed CI green.

## Implement Global Session as Reserved Workspace + `SchemaMode::GlobalMeta` — 2026-12-31 21:55

**Context**: Lucas reshaped Issue #4 into a dedicated, single-active-thread Global Session for `/interview`, cross-project synthesis, and gated global identity updates without project code edits or shell access.
**Source**: collaborative
**Options considered**:
- Rebuild SQLite `conversations` table to make `workspace_id` nullable — wide cross-stack blast radius and `T14` `ON DELETE CASCADE` risk.
- Reuse `workspaces` with reserved `~/.crustagent/global/` + add `SchemaMode::GlobalMeta` + defense-in-depth `tools/mod.rs` hard block + confirmation gate on `brain_core_file(write)`/`brain_promote`.
**Chosen**: Reserved `~/.crustagent/global/` + `SchemaMode::GlobalMeta` + confirmation gate (`c366326`).
**Felt reason**: Zero SQLite migrations, honors existing `NOT NULL` FK invariant, and enforces the Global Session's concern boundary at both schema and dispatch layers.
**Valence**: positive
**Confidence**: medium — GitHub CI (`2m12s` Rust + `39s` Docs) passed green on first push; live UI walkthrough of Globe button, `/interview`, and cross-project reads still unrun.
**Pattern reference**: `Instantiates` `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
**Relational signature**: `reuse-non-null-fk-with-reserved-meta-workspace-and-schema-mode`
**Contrast**:
**Outcome**: Pushed to `origin/main` as `c366326`; CI green on first push.
