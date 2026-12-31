# Recurring Automations, Dreamer & Complete 9-Tab Settings Guide

CrustAgent includes a local-first **Recurring Automations** scheduler, an offline **Global Cross-Conversation Dreamer**, and a unified **9-Tab Settings Modal** (`Ctrl+,` / `Cmd+,`).

---

## 1. Recurring Automations (`AutomationsView` & `schedule` Tool)

Automations let you run scheduled repository tasks—morning dependency checks, nightly test sweeps, changelog summaries, or branch hygiene audits—100% locally while CrustAgent is open.

### Opening & Creating Automations in the UI
1. Click the **Clock (`Automations`)** icon in the Left Sidebar (or 52px collapsed icon rail).
2. Click **+ New Automation** and configure:
   - **Workspace:** Which registered project the automation runs inside.
   - **Name & Prompt:** Short title and exact instructions sent on each trigger.
   - **Cadence:**
     - `hourly`
     - `daily` at `HH:MM` (24-hour local time, default `09:00`)
     - `weekday` (`Mon–Fri` at `HH:MM`)
     - `weekly` at `HH:MM`
     - `custom` standard 5-field cron expression (e.g., `0 */4 * * *`)
   - **Conversation Mode:**
     - **`new` (`new chat`):** Starts a clean dedicated conversation for every scheduled run so logs stay isolated.
     - **`same` (`same chat`):** Appends runs into one rolling automation thread.
   - **Model Override:** Inherit your default chat model or pin a specific cost-effective OpenRouter model.

### Managing & Auditing Scheduled Runs
- **Armed / Paused Toggle:** Arm or pause any automation in one click without losing its schedule.
- **Run Now (`Play` button):** Trigger an immediate test execution outside the normal cron clock.
- **Run History:** Expand **Run History** on any automation card to inspect timestamped execution outcomes and jump straight to the generated conversation.
- **Agent-Managed Scheduling (`schedule` tool):** In `Normal` mode, you can also ask the agent in plain English (*"Schedule a weekday 08:30 check that runs `cargo test --workspace` in a new chat"*), which creates or updates the row in `crustagent.db` (`automations` table, Migration `007`).

::: info Security Boundaries Apply Equally to Automations
Scheduled runs execute through the **exact same 5-Stage Security Choke Point** as interactive chats—respecting the workspace's `Default`/`Turbo` mode, saved command prefix whitelists, `HardSafetyFloor`, and `WorkspaceBoundary`.
:::

---

## 2. Complete 9-Tab Settings Reference (`Ctrl+,` / `Cmd+,`)

Every harness knob is inspectable in **Settings**:

### Tab 1 — General (`GeneralSettingsTab`)
- **Global Permission Preset:** Choose **`Default`** (gates file edits + unwhitelisted commands) or **`Turbo`** (auto-allows workspace file edits; still gates unwhitelisted terminal commands), with a live counter showing how many projects override the global preset.
- **Quick Jumps:** Direct shortcuts to **Tool Permissions** and **Network Access Rules**.
- **Classifier Agent (`Manual` vs. `Auto`):**
  - **`Manual` (`$0`):** Uses only deterministic policy + Stage 1 rules.
  - **`Auto`:** Pairs a fast Classifier model with either **`Advisory Only`** (adds risk context to gate cards) or **`ActiveGuard`** triage, plus an optional custom **Classifier Policy Prompt**.
- **Plan Review Policy:** Choose **`Always Ask`** (pauses `/plan` and `/distill` on `PLAN.md` until you click **Proceed**) or **`Auto-Proceed`**.
- **2-Phase Git Commit Attribution (`GitAttributionSection`):** Toggle deterministic `Co-Authored-By:` and redacted `User-Intention:` commit trailers injected via scoped `GIT_CONFIG_*` hooks.

### Tab 2 — Identity & Profile (`IdentityProfileTab`)
- Visual editor for global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` with live `{chars} / {max}` budget bars (`1,000` / `2,000` / `4,000` fixed / `2,000`), one-click file creation or removal, and a **Copy `/interview`** helper.

### Tab 3 — OpenRouter & Models (`OpenRouterTab` & `DecisionModelSection`)
- **API Key & Vault Control:** One-way `sk-or-v1-...` save/clear, keyring backend badge, and AES-256-GCM `vault.enc` passphrase unlock/lock controls on headless systems.
- **Chat Model Catalog (`ModelCatalogSection`):** Sync OpenRouter models, filter by search text, **`Tools`** capability, or price, select your default chat model, and run a live **Test** latency probe.
- **Decision Model (`DecisionModelSection`):** Enable or disable the pre-stroke **Compass** sidecar (`/api/v1/decisions`), filter free vs. paid decision models, and click **Test** to verify live response latency and redacted error diagnostics.

### Tab 4 — Permissions & Rules (`PermissionsTab` & `WebPermissionsSection`)
- **Default vs. Turbo Mode Cards:** One-click visual switcher.
- **Stage 1 Conditional Rules (`classifier_conditions`):** Add deterministic `0ms` `allow` or `deny` rules by tool matcher (`run_command`, `write_to_file`, etc.) and pattern (`command_prefix`, path glob, etc.). **Stage 1 `deny` rules enforce even in Turbo mode.**
- **Clear Session Whitelist:** Wipes all temporary *"Allow for Session"* approvals in one click.
- **Network Access Rules:** Manage persistent `allow` and `deny` HTTPS host/wildcard/path rules for `web_fetch` and `web_search`.

### Tab 5 — External Directories (`AllowedDirsEditor`)
- Grant or revoke per-workspace access to specific sibling folders outside the active repository root (also accessible via each project's **Project Settings** gear icon).

### Tab 6 — Custom Nudges (`NudgesTab`)
- Author custom ephemeral reminders injected every `N` turns or every `N` tool calls, scoped globally or per workspace, without polluting `messages[0]`.

### Tab 7 — Customizations (`CustomizationsTab`)
Five live inspector sub-tabs scoped to `Global (~/.crustagent)` + your active workspace:
1. **Rules:** Shows all discovered cascade rules, priority levels, trigger badges (`always_on`, `glob`, `manual`, `model_decision`), per-rule token estimates, and the live `X / 16,000` token budget bar.
2. **Workflows:** Lists discovered `/workflow` and `/plugin:workflow` runbooks and `// turbo` indicators.
3. **Skills:** Lists installed `SKILL.md` skills, argument hints, and `disable-model-invocation` flags.
4. **Plugins:** Enable/disable global or workspace plugins, view `suggestedPrompts`, and inspect any ignored plugin hook paths before opting into `allow_hooks`.
5. **Hooks:** Inspect `System`, `Global`, and `Workspace` lifecycle hooks, toggle individual user hooks on/off, and toggle **Trust Workspace Hooks (`hooks_trusted`)** for the active repository.

### Tab 8 — Background Agent (`BackgroundAgentTab` — Global Cross-Conversation Dreamer)
Configures CrustAgent's read-only offline consolidation engine (`brain/dreamer.rs`):
- **Trigger Mode:** `Manual Only (/dream or Brain tab)`, `On Idle` (after `idle_minutes` of inactivity, respecting `cooldown_minutes`), or `On Session Close`.
- **Dreamer Model:** Inherit default/classifier model or pin a dedicated OpenRouter model ID.
- **Scope & Proposal Filters:** Toggle `include_all_workspaces`, `max_sessions_per_dream` (default `20`), `include_tool_telemetry`, and individual proposal categories (`propose_promotions`, `propose_merges`, `propose_forgets`, `propose_whitelist_rules`), plus an optional **Custom Focus Prompt** and **Run Dream Now** button.

### Tab 9 — About Harness (`AboutHarnessTab`)
- Displays version metadata (`v0.0.0-alpha.1`), license (`MIT`), active `~/.crustagent/` paths, and architecture summary.
