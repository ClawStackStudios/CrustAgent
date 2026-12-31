# Default vs. Turbo Modes & Permission Gates

CrustAgent enforces security **before** any tool executes. Permission modes live at two layers: a **global preset** (**Settings → General / Permissions & Rules**) and an optional **per-project override** (**Project Settings**).

---

## 1. The Exact Permission Matrix (`Default` vs. `Turbo`)

Directly enforced in Rust by `crates/crustagent-core/src/gate/policy.rs`:

| Operation / Target | **Default** Mode *(recommended)* | **Turbo** Mode | Notes |
| :--- | :---: | :---: | :--- |
| **Read files inside workspace** (`view_file`, `list_dir`, `find_files`, `grep_search`) | Auto-Allow | Auto-Allow | Canonicalized path check via `WorkspaceBoundary` |
| **Read files inside Allowed External Dirs** | Auto-Allow | Auto-Allow | Explicitly opted-in per project |
| **Artifacts & read-only Brain/Memory tools** (`write_artifact`, `memory_search`, `memory_get`, `brain_read_*`) | Auto-Allow | Auto-Allow | Scoped to active workspace & `0600` brain dirs |
| **Edit / create files inside workspace** (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) | **Prompt** | **Auto-Allow** | Primary ergonomic difference between Default & Turbo |
| **Terminal commands matching saved Whitelist Prefixes** | Auto-Allow | Auto-Allow | Injection-guarded (`&&`, `;`, `\|`, `$()`, backticks fail closed) |
| **Novel / unwhitelisted terminal commands** (`run_command`) | **Prompt** | **Prompt** | **Turbo still requires whitelist approval for terminal commands!** |
| **`.git/**` internals** (`.git/hooks/*`, `.git/config`) | **Prompt** | **Prompt** | Always gated (prevents write-to-RCE) |
| **`<workspace>/.crustagent/**` customizations** | **Prompt** | Auto-Allow *(via `tools/mod.rs`)* | Protects repo rules/skills/plugins in Default mode |
| **Read/Write outside workspace + allowed dirs** | **Prompt** | **Prompt** | Always gated |
| **Outbound `web_fetch` / `web_search` to unmatched HTTPS site** | **Prompt** | **Prompt** | Allowed/Denied URL rules in **Settings → Permissions & Rules** |
| **`brain_core_file(write)` or `brain_promote` after web read in same turn** | **Prompt** | **Prompt** | Turn-level **Web-Taint Guard** |
| **Direct workspace file writes into `~/.crustagent/**`** | **Hard Deny** | **Hard Deny** | Immutable System Hook (`hooks/system.rs`) |
| **Hard Safety Floor catastrophic commands** (`rm -rf /`, `mkfs`, `dd`, credential exfil, etc.) | **Hard Deny / Force Gate** | **Hard Deny / Force Gate** | **Never** bypassed by Turbo or saved prefixes |

::: warning Turbo is NOT "YOLO mode"
**Turbo** removes confirmation friction on routine **in-workspace code edits**, while keeping **terminal command whitelists**, the **Hard Safety Floor**, **`.git/**` protection**, **workspace confinement**, **Web Allowed Sites**, and the **Web-Taint Guard** firmly locked.
:::

---

## 2. The 5-Stage Security Choke Point

Every tool call flows through one deterministic pipeline in `tools/mod.rs`:

```mermaid
flowchart LR
  Call["Tool Call"] --> B["1. WorkspaceBoundary<br/>Canonicalize + Symlink Check"]
  B --> H1["2. PreToolUse Hooks<br/>System &gt; Global &gt; Workspace"]
  H1 --> G["3. Policy + Safety Floor<br/>+ Web-Taint + Classifier"]
  G -->|"Prompt"| UI["Inline 4-Option<br/>PermissionGateCard"]
  G -->|"AutoAllow"| Exec["4. Cancellable Exec"]
  UI -->|"Approved"| Exec
  Exec --> R["5. Secret Redactor<br/>+ PostToolUse Hooks"]
```

---

## 3. Resolving the Inline 4-Option Permission Gate

When a tool triggers a prompt, `PermissionGateCard` renders inline in the chat stream with up to four choices:

1. **Allow Once** — permits this single invocation only.
2. **Always Allow Prefix / Allow Site** — saves a reusable rule (`cargo test`, `npm run`, or an HTTPS domain). Command prefix matching rejects shell chaining (`&&`, `||`, `;`, `|`, `$(...)`, backticks, newlines) so a saved `cargo test` prefix can never authorize `cargo test && curl evil.com`.
3. **Allow for Session** — adds an in-memory session whitelist entry (clearable anytime in **Settings → Permissions & Rules**).
4. **Deny / *"Or something else?"* (Option 4)** — decline with a plain-English reason, steer the agent onto another approach, or describe a reusable conditional allow/deny rule.

---

## 4. Stage 1 & Stage 2 Classifier (`Manual` vs. `Auto`)

Orthogonal to Default/Turbo mode, **Settings → General / Permissions & Rules** offers a two-stage Classifier:
- **Stage 1 (`0ms` deterministic):** Evaluates your saved conditional allow/deny rules (`classifier_conditions`) immediately with zero LLM calls.
- **Stage 2 (`Manual` vs. `Auto`):** Optional fast classifier model that summarizes risk (`Advisory Only`) or assists gate triage (`ActiveGuard`) without ever overriding `HardDeny` or the `HardSafetyFloor`.
