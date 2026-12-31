# Plugins & Lifecycle Hooks

CrustAgent supports local, folder-based **Plugins** (packaging rules, skills, workflows, and optional hooks as one toggleable unit) and a monotonic **Lifecycle Hook Cascade**.

---

## 1. Local Plugins (`plugin.json`)

Plugins are discovered from two roots:
- **Global:** `~/.crustagent/agent/plugins/<plugin-name>/`
- **Workspace:** `<workspace>/.crustagent/plugins/<plugin-name>/`

### Plugin Directory Layout
```text
<plugin-name>/
├── plugin.json          # Name, displayName, version, description, author, suggestedPrompts
├── README.md            # Optional documentation surfaced in Settings -> Customizations
├── rules/*.md           # Modular rules (Priority 1 global / Priority 4 workspace)
├── skills/<n>/SKILL.md  # Progressive-disclosure skills
├── workflows/*.md       # Namespaced workflows (<plugin>:<name>)
└── hooks/               # IGNORED BY DEFAULT unless explicitly opted in via allow_hooks!
```

- **State & Enablement:** Managed in `~/.crustagent/config.json` (`enabled_plugins` & `plugins.<name>.{enabled, allow_hooks}`) or visually in **Settings → Customizations**.
- **Isolated Plugin Data:** Each plugin receives its own data directory under `~/.crustagent/agent/plugin-data/<plugin-name>/`, and symlink traversal outside the plugin root is rejected (`safe_plugin_subpath`).

::: danger Plugin Hook Isolation by Default
Third-party plugin `hooks/` and `hooks.json` files are **strictly ignored by default** (`allow_hooks: false`). CrustAgent surfaces any ignored hook paths in **Settings → Customizations** so you can inspect them and explicitly opt in per plugin only if you trust them.
:::

---

## 2. The 5 Lifecycle Hook Events

User hooks (`~/.crustagent/agent/hooks/*.json` and `<ws>/.crustagent/hooks/*.json`) can intercept five lifecycle points:

| Event | When It Fires | Typical Use |
| :--- | :--- | :--- |
| **`SessionStart`** | First turn of a conversation | Cold-boot orientation / ephemeral status brief |
| **`PreInvocation`** | Before every LLM step | Inject live git/branch or focus reminders |
| **`PreToolUse`** | Before tool execution | Enforce custom guardrails, prompt, deny, or sanitize args |
| **`PostToolUse`** | After successful tool execution | Audit logging & post-stroke checks |
| **`Stop`** | Before finalizing an assistant reply | Verification reminders & completion hygiene |

---

## 3. Monotonic Hook Cascade & Security Guarantees

Hooks always resolve monotonically—**a lower layer can tighten a decision, never weaken an upper layer:**

```mermaid
flowchart LR
  S["1. System Hooks (Immutable)<br/>Plan Lock · Reconstruction Lock<br/>Hard-Block ~/.crustagent writes · Vault Block"]
  G["2. Global User Hooks<br/>~/.crustagent/agent/hooks/*.json"]
  W["3. Workspace Hooks<br/>&lt;ws&gt;/.crustagent/hooks/*.json<br/>(Requires hooks_trusted = true!)"]

  S -->|"deny &gt; force_ask &gt; ask &gt; allow"| G --> W
```

- **Immutable System Layer:** Built-in `System` hooks (`hooks/system.rs`) cannot be edited, shadowed, or toggled off (`can_toggle: false`).
- **Workspace `hooks_trusted` Gate (`T13`):** Shell `"command"` hooks inside a cloned repo's `<ws>/.crustagent/hooks/` **fail closed** until you explicitly trust hooks for that workspace in **Project Settings**.
- **Overwrite Re-Validation (`T15`):** If any `PreToolUse` hook rewrites tool arguments, the overwritten arguments unconditionally re-run `WorkspaceBoundary`, `HardSafetyFloor`, and `System PreToolUse`.
- **Bounded Execution (`T16`):** Command hooks run with closed `stdin`, `setpgid` process-group cleanup on timeout (`10s`/`30s`), and a `64 KiB` stdout cap.
