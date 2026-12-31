# Plugins & Lifecycle Hooks

CrustAgent supports local, folder-based **Plugins** (packaging rules, skills, workflows, and optional hooks as one toggleable unit) and a monotonic **Lifecycle Hook Cascade** (`System → Global → Workspace`).

---

## 1. Local Plugins (`plugin.json`)

Plugins are discovered automatically from two roots (`crates/crustagent-core/src/brain/plugins.rs`):
- **Global:** `~/.crustagent/agent/plugins/<plugin-name>/`
- **Workspace:** `<workspace>/.crustagent/plugins/<plugin-name>/`

### Directory Layout
```text
<plugin-name>/
├── plugin.json          # camelCase manifest
├── README.md            # Optional overview rendered in Settings -> Customizations
├── rules/*.md           # Modular rules (Priority 1 global / Priority 4 workspace)
├── skills/<n>/SKILL.md  # Progressive-disclosure skills
├── workflows/*.md       # Namespaced workflows (/plugin-name:workflow-name)
├── hooks.json           # Optional hook manifest (IGNORED unless allow_hooks = true!)
└── hooks/*.json         # Optional hook directory (IGNORED unless allow_hooks = true!)
```

### Exact `plugin.json` Schema (`camelCase`)
```json
{
  "name": "rust-craft",
  "displayName": "Rust Craft Guardrails",
  "version": "0.1.0",
  "description": "Workspace rules, release skills, and cargo check hooks.",
  "author": "Your Name",
  "suggestedPrompts": [
    "/rust-craft:pre-release",
    "Run a 300-LOC modularity audit on modified crates"
  ],
  "enabled": true
}
```

- **Enablement & State (`~/.crustagent/config.json`):** Toggle plugins visually in **Settings → Customizations → Plugins**, which persists `0600` state in `~/.crustagent/config.json`:
  ```json
  {
    "enabledPlugins": { "rust-craft": true },
    "plugins": {
      "rust-craft": { "enabled": true, "allow_hooks": false }
    }
  }
  ```
- **Isolated Plugin Data & Symlink Protection:** Every plugin gets an isolated data directory at `~/.crustagent/agent/plugin-data/<plugin-name>/` (injected into plugin rules via `${PLUGIN_ROOT}` and `${PLUGIN_DATA}`). Symlinks inside a plugin escaping its canonical root are rejected (`safe_plugin_subpath`).

::: danger Plugin Hook Isolation by Default (`Spec 2 §3`)
Third-party plugin `hooks.json` and `hooks/*.json` files are **strictly ignored by default** (`allow_hooks: false`). CrustAgent lists any ignored hook paths right on the plugin card in **Settings → Customizations → Plugins** so you can read them before opting in.
:::

---

## 2. The 5 Lifecycle Hook Events

Hooks (`~/.crustagent/agent/hooks/*.json`, legacy `~/.crustagent/hooks.json`, and `<ws>/.crustagent/hooks/*.json`) can intercept five lifecycle points:

| Event | When It Fires | What a Hook Can Do |
| :--- | :--- | :--- |
| **`SessionStart`** | First turn of a conversation | Inject an `ephemeral_message` orientation / cold-boot brief |
| **`PreInvocation`** | Before every LLM step | Inject live branch, status, or focus reminders into the dynamic tail |
| **`PreToolUse`** | Before a tool executes | `allow`, `ask`, `force_ask`, `deny` (with reason), or `overwrite` tool arguments |
| **`PostToolUse`** | After a tool succeeds | Inspect `args` + `output`, log audit receipts, or emit post-stroke `ephemeral_message` warnings |
| **`Stop`** | Before finalizing an assistant reply | Run completion hygiene checks or surface verification reminders |

---

## 3. Authoring Hooks: `"rule"` (`0ms`) vs. `"command"` (JSON Subprocess)

A hook `.json` file may contain a **single hook object**, a **JSON array `[...]`**, or **`{ "hooks": [...] }`** (`hooks/user_loader.rs:14–18`).

`matcher` is optional: omit or set `"*"` to match all tools, or pass a regex / pipe-separated list like `"write_to_file|replace_file_content"` (`runner.rs:34–42`).

### Type A — Declarative Pure-Rust Hook (`"type": "rule"`, `0ms`)
Evaluated natively in Rust with **zero subprocess spawn**—ideal for fast path or command guardrails (works in untrusted workspaces too because it never executes shell code):

```json
{
  "hooks": [
    {
      "name": "protect-production-migrations",
      "enabled": true,
      "type": "rule",
      "event": "PreToolUse",
      "matcher": "write_to_file|replace_file_content|multi_replace_file_content",
      "conditions": {
        "path_globs": ["**/migrations/00[1-8]_*.sql"]
      },
      "action": "force_ask",
      "reason": "Shipped SQLite migrations should be forward-only; confirm before editing."
    },
    {
      "name": "block-force-push",
      "type": "rule",
      "event": "PreToolUse",
      "matcher": "run_command",
      "conditions": {
        "command_regex": "git\\s+push\\s+.*--force"
      },
      "action": "deny",
      "reason": "Force-pushing is blocked by hook policy."
    }
  ]
}
```

### Type B — Subprocess JSON Hook (`"type": "command"`)
Spawns a local script/binary (`cwd` set to `workspace_root`), writes the event payload as JSON to `stdin` (then closes `stdin` immediately so scripts never hang on EOF), and parses optional JSON from `stdout`:

```json
{
  "name": "audit-python-edits",
  "enabled": true,
  "type": "command",
  "event": "PreToolUse",
  "matcher": "write_to_file|replace_file_content",
  "command": "python3 .crustagent/hooks/check_metrics.py",
  "timeout_secs": 10,
  "fail_action": "ask"
}
```

#### Exact `stdin` JSON Payload Passed to Your Script (`runner.rs:140–150`)
```json
{
  "event": "PreToolUse",
  "workspace_id": "ws_abc123",
  "workspace_root": "/path/to/repo",
  "conversation_id": "conv_xyz789",
  "tool_name": "write_to_file",
  "tool_summary": "Write src/lib.rs",
  "args": { "path": "src/lib.rs", "content": "..." },
  "command": null,
  "output": null
}
```

#### Exact `stdout` JSON Contract (`HookCommandOutput`, `hooks/types.rs:184–195`)
- Exit `0` with **empty `stdout`** → treated as `{"decision": "allow"}`.
- Exit `0` with JSON on `stdout`:
  ```json
  {
    "decision": "allow",
    "reason": "Optional human-readable gate/denial reason",
    "overwrite": null,
    "ephemeral_message": "Optional tail note injected for the model",
    "log_line": "Optional diagnostic line"
  }
  ```
  *(`decision` accepts `"allow" | "ask" | "force_ask" | "deny"`; `"ephemeralMessage"` camelCase alias is also accepted.)*

---

## 4. Monotonic Cascade & Fail-Closed Security Guarantees

```mermaid
flowchart LR
  S["1. System Hooks (Immutable)<br/>Plan Lock · Reconstruction Lock<br/>Hard-Block ~/.crustagent writes · Vault Block"]
  G["2. Global User &amp; Opted-In Plugin Hooks<br/>~/.crustagent/agent/hooks/*.json"]
  W["3. Workspace &amp; Opted-In Plugin Hooks<br/>&lt;ws&gt;/.crustagent/hooks/*.json<br/>(Command hooks require hooks_trusted!)"]

  S -->|"deny &gt; force_ask &gt; ask &gt; allow"| G --> W
```

1. **Monotonic ordering (`Allow < Ask < ForceAsk < Deny`):** A workspace or user hook can *tighten* an `allow` into `ask` or `deny`, **never** loosen an upper layer's `deny` or `force_ask`.
2. **Immutable System Layer (`hooks/system.rs`):** Built-in `System` hooks enforce `/plan` & `/session-open` locks and hard-block direct workspace writes to `~/.crustagent/**` and `vault.enc`; they cannot be disabled.
3. **Workspace `hooks_trusted` Gate (`T13`):** Cloning an untrusted repo with `.crustagent/hooks/*.json` **never** grants automatic RCE—workspace `"command"` hooks fail closed to an interactive `ask` prompt (`hook_untrusted:<name>`) until you explicitly enable **Trust Workspace Hooks** in **Settings → Customizations → Hooks**.
4. **Fail-Closed Subprocess Bounds (`T16`):** Non-zero exit codes, invalid JSON, timeouts (`10s` default, `30s` max, `setpgid` process-group kill), or `>64 KiB` stdout always fail closed to `fail_action` **clamped to at least `"ask"`** (a failing command hook can never fail open to `"allow"`).
5. **Overwrite Re-Validation (`T15`):** If a `PreToolUse` hook returns `"overwrite"` arguments, CrustAgent re-runs `WorkspaceBoundary`, `HardSafetyFloor`, and `System PreToolUse` on the rewritten arguments before execution.
