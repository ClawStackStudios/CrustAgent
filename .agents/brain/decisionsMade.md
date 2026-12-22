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
