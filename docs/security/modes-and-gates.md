# Default vs. Turbo Modes & Permission Gates

CrustAgent enforces security **before** any tool touches your disk, shell, or network. Permission presets operate at two scopes: a **global preset** (**Settings → General** or **Settings → Permissions & Rules**) and an optional **per-project override** (**Project Settings**).

*(Legacy `"request_review"` rows in older databases automatically alias onto **Default** (`"secure"`) with zero migration friction.)*

---

## 1. Complete Permission Matrix (`Default` vs. `Turbo`)

Directly enforced in Rust by `crates/crustagent-core/src/gate/policy.rs` and `tools/mod.rs`:

| Operation / Target | **Default** (`secure`) *(recommended)* | **Turbo** (`turbo`) | Enforcement Seam & Notes |
| :--- | :---: | :---: | :--- |
| **Read files inside workspace or Allowed External Dirs** (`view_file`, `list_dir`, `find_files`, `grep_search`) | Auto-Allow | Auto-Allow | Canonicalized symlink-resolved check via `WorkspaceBoundary` |
| **Artifacts & read-only Brain/Memory tools** (`write_artifact`, `memory_search`, `memory_get`, `brain_read_*`, `list_artifacts`, `read_artifact`) | Auto-Allow | Auto-Allow | Exempt from Compass mutating-stroke gates; scoped to `~/.crustagent/brain/` |
| **Edit / create files inside workspace or Allowed External Dirs** (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) | **Prompt** (`SecureWrite`) | **Auto-Allow** | Primary ergonomic difference; Stage 1 `deny` rules still block in both modes |
| **Terminal commands matching saved Whitelist Prefixes** (`run_command`) | Auto-Allow | Auto-Allow | Injection-guarded (`&&`, `;`, `\|`, `$(...)`, backticks, Bidi fail closed) |
| **Novel / unwhitelisted terminal commands** (`run_command`) | **Prompt** (`SecureCommand`) | **Prompt** (`SecureCommand`) | **Turbo still gates unwhitelisted terminal commands!** |
| **`.git/**` internals** (`.git/hooks/*`, `.git/config`, worktree `.git` pointer) | **Prompt** (`ProtectedGitInternal`) | **Prompt** (`ProtectedGitInternal`) | Always gated (`allow_prefix = false`) to block write-to-RCE |
| **`<workspace>/.crustagent/**` customizations** | **Prompt** (`ProtectedCustomization`) | Auto-Allow *(via `tools/mod.rs`)* | Protects repo rules, skills, workflows, and hooks in Default mode |
| **Any read or write outside workspace + Allowed External Dirs** | **Prompt** (`OutsideBoundary`) | **Prompt** (`OutsideBoundary`) | Always gated regardless of mode |
| **Outbound `web_fetch` / `web_search` to unlisted HTTPS host** | **Prompt** | **Prompt** | `deny` rules always beat `allow` rules; private/non-HTTPS hard-denied |
| **`brain_core_file(write)` or `brain_promote` after web access in same turn** | **Prompt** (`WebTainted`) | **Prompt** (`WebTainted`) | Turn-level **Web-Taint Guard** blocks indirect prompt-injection poisoning |
| **Stage 1 Explicit `deny` Classifier Condition** | **Hard Deny** | **Hard Deny** | Evaluated even when base policy returns `AutoAllow` |
| **Direct workspace file writes into `~/.crustagent/**` or `vault.enc`** | **Hard Deny** | **Hard Deny** | Immutable `System` `PreToolUse` hook (`hooks/system.rs`) |
| **Hard Safety Floor catastrophic / credential-probe commands** | **Hard Deny / Force Gate** | **Hard Deny / Force Gate** | Evaluated **before** mode policy; never bypassed by Turbo or prefixes |

::: warning Turbo Is Fast File Editing — Never Blind Shell Execution
Switching a project to **Turbo** lets the agent iterate smoothly across multi-file refactors without popping a gate on every `replace_file_content`, while keeping **shell command whitelists**, **Stage 1 `deny` rules**, **`.git/**` protection**, **workspace confinement**, **Web Allowed Sites**, **Web-Taint Guards**, and the **Hard Safety Floor** 100% active.
:::

---

## 2. The 5-Stage Security Choke Point (`tools/mod.rs`)

```mermaid
flowchart LR
  Call["Tool Call"] --> B["1. WorkspaceBoundary<br/>Canonicalize + Symlink Resolve"]
  B --> H1["2. PreToolUse Hooks<br/>System &gt; Global &gt; Workspace<br/>(+ T15 Overwrite Re-Check)"]
  H1 --> G["3. Safety Floor + Stage 1 Deny<br/>+ Policy + Web-Taint<br/>+ Stage 2 Classifier / Compass"]
  G -->|"Prompt"| UI["Inline 4-Option<br/>PermissionGateCard"]
  G -->|"AutoAllow"| Exec["4. Cancellable Exec<br/>(Scrubbed Env + setpgid)"]
  UI -->|"Approved"| Exec
  Exec --> R["5. Secret Redactor<br/>+ PostToolUse Hooks"]
```

---

## 3. Injection-Aware Prefix Allowlists (`gate/prefix.rs`)

When you approve a terminal command with **Always Allow Prefix** (for example, `cargo test` or `npm run`):

- **Token-boundary matching:** `cargo test` matches `cargo test --lib`, never `cargo test_malicious` or `LD_PRELOAD=bad.so cargo test`.
- **Blocked bare interpreters & shells:** Bare `sh`, `bash`, `zsh`, `sudo`, `env`, `rm`, `dd`, `python3`, `node`, `curl`, and `wget` cannot be saved as blanket auto-allow prefixes.
- **Zero shell-chaining escapes:** Auto-approval is **refused immediately** (falling back to an interactive prompt) if the command contains any composition, redirection, subshell, control, or Trojan-Source Bidi characters:
  `&&`, `||`, `;`, `|`, `&`, `$(`, `` ` ``, `${`, `<(`, `>(`, `<`, `>`, `(`, `)`, `\n`, `\r`, `\0`, unquoted `\`, or Unicode Bidi overrides (`U+202A`–`U+202E`, `U+2066`–`U+2069`).

---

## 4. Resolving the Inline 4-Option Permission Gate (Mouse or Keyboard)

`PermissionGateCard` renders directly inside the chat turn—no modal popup steals focus—and supports one-handed keyboard shortcuts whenever your cursor isn't inside a text input:

1. **`1` — Allow Once:** Executes this single tool call only.
2. **`2` — Deny:** Blocks execution and returns a clean denial result so the model adapts immediately.
3. **`3` — Save Whitelist Rule:** Opens the quick scope submenu:
   - Press **`1`** to save a persistent prefix / URL rule in `crustagent.db`.
   - Press **`2`** to allow for the **active session only** (in-memory whitelist, clearable anytime in **Settings → Permissions & Rules → Clear Session Whitelist**).
   - Press **`Esc`** to close the submenu.
4. **`4` — *"Or something else?"* (Steer / Conditional Rule):** Focuses the inline guidance box so you can decline with instructions (*"Don't install a new dependency—use the existing `mermaid` package"*) or author a Stage 1 conditional rule.

---

## 5. Stage 1 & Stage 2 Classifier (`Manual` vs. `Auto`)

Configured in **Settings → General** and **Settings → Permissions & Rules**:

- **Stage 1 (`0ms` deterministic `classifier_conditions`):** Always active (`$0` token spend). Evaluates your custom `allow` and `deny` rules by tool matcher and pattern; **Stage 1 `deny` rules always win**, even in Turbo mode.
- **Stage 2 (`Manual` vs. `Auto` Classifier Model):**
  - **`Manual` (default):** `$0` extra LLM calls; relies purely on deterministic policy + Stage 1 rules.
  - **`Auto` (`Advisory Only` or `ActiveGuard`):** Runs your chosen fast Classifier model (guided by an optional custom **Classifier Policy Prompt**) to attach risk summaries to gate cards or assist routine triage—while **never** overriding `HardDeny`, `HardSafetyFloor`, or Stage 1 `deny` rules.
