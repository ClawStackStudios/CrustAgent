# CrustAgent — SECURITY.md

> **Core Invariant:** *Build features around security, never security around features.*  
> When a security boundary creates friction during legitimate work, we refine the design inside the boundary—we never punch holes in the wall.

This document defines **CrustAgent's** threat model, in-app permission architecture, OpenRouter API key lifecycle (OWASP), WebView/IPC hardening, and release verification gates for Milestone `v0.0.0.1`.

---

## 1. Trust Boundaries & Threat Model

An AI coding harness operates at the intersection of **untrusted inputs** (LLM outputs, third-party repository files, terminal output, Markdown artifacts) and **high-privilege local capabilities** (filesystem access, shell execution, paid API credentials).

CrustAgent enforces strict isolation across four trust zones:

```mermaid
flowchart TB
    subgraph Z1["Zone 1: Untrusted Inputs"]
        LLM["LLM Responses &amp; Tool Args"]
        REPO["Repo Files &amp; Terminal Output"]
    end

    subgraph Z2["Zone 2: Presentation Sandbox (Tauri WebView)"]
        UI["React UI (Strict CSP, Sanitized Markdown)<br/>Zero Raw API Keys · Zero Direct Shell/FS Access"]
    end

    subgraph Z3["Zone 3: Trusted Native Core (Rust Backend)"]
        IPC["Typed IPC Gatekeeper"]
        GATE["Permission Gate<br/>Default/Turbo + Prefix + Hard Safety Floor"]
        BOUND["Path Canonicalizer &amp; Worktree Boundary"]
        KEY["OS Keyring Wrapper + Zeroize"]
        REDACT["Central Secret Redactor"]
        OR["OpenRouter TLS Client (Pinned Host)"]
    end

    subgraph Z4["Zone 4: Host OS &amp; External Network"]
        VAULT["OS Credential Store<br/>(libsecret / Keychain / CredMan)"]
        FS["Workspace &amp; Allowed External Dirs"]
        PROC["Sanitized Child Processes"]
        API["https://openrouter.ai/api/v1/*"]
    end

    Z1 -->|"Parsed &amp; Scrubbed"| Z3
    Z2 <-->|"Least-Privilege Tauri IPC"| IPC
    IPC --> GATE
    GATE --> BOUND --> FS
    GATE --> PROC
    KEY <--> VAULT
    OR -->|"TLS 1.2+ Bearer Key"| API
    OR -.-> KEY
    REDACT -.->|"Scrubs Logs, Errors, Outputs"| Z2

    style Z1 fill:#3f0d12,stroke:#f87171,color:#f8fafc
    style Z2 fill:#1e293b,stroke:#64748b,color:#f8fafc
    style Z3 fill:#0f172a,stroke:#38bdf8,color:#f8fafc
    style Z4 fill:#064e3b,stroke:#34d399,color:#f8fafc
```

### Primary Threats Mitigated
1. **API Key Exfiltration:** Key theft via XSS in WebView, local config leaks, log/crash dumps, SQLite inspection, redirect hijacking, or child-process `env` dumping.
2. **Workspace Escape & Traversal:** Reading or overwriting sensitive host files (`~/.ssh`, `~/.aws`, `/etc`, other projects) via `../`, symlinks, or malicious repository files.
3. **Command Injection & Piggybacking:** Prompt-injected or model-hallucinated shell payloads hiding destructive commands behind an approved prefix (e.g., `cargo test && curl ...`).
4. **WebView XSS / Code Execution:** Malicious HTML/JS embedded inside repository files, tool outputs, or generated Markdown/Mermaid artifacts executing inside the desktop window.
5. **SQL Injection & Local Data Exposure:** Unsanitized queries into `crustagent.db` or overly permissive local file permissions on `~/.crustagent/brain/`.

---

## 2. OpenRouter API Key Security (OWASP Lifecycle)

Every stage of the OpenRouter API key lifecycle is locked down inside the Rust backend:

### A. Entry (One-Way IPC)
- The Settings UI uses a masked password input with browser/WebView autofill and spellcheck disabled.
- On submit, the key is sent once via `invoke("set_api_key", { key })` and immediately cleared from React component state.
- **One-way boundary:** No IPC command ever returns the raw API key to the WebView. The frontend can only query `get_api_key_status`, which returns `{ configured: bool, masked_tail: Option<String> }` (e.g., `sk-or-...a1b2`).

### B. Storage at Rest
- **Primary (Desktop OS Credential Vault):** Stored in the host OS credential vault via Rust's `keyring` crate (`sync-secret-service` + `crypto-rust` on Linux, Keychain on macOS, Credential Manager on Windows).
  - Service identifier: `com.crustagent.desktop` / account: `openrouter_api_key`.
- **Encrypted Fallback Vault (Webtop / Container / proot / Headless Linux):** When no OS Secret Service daemon is available (or when `CRUSTAGENT_FORCE_VAULT=1` is set), CrustAgent falls back to an AES-256-GCM encrypted vault at `~/.crustagent/vault.enc` (mode `0600`, inside `~/.crustagent/` mode `0700`, outside `brain/` and outside workspaces, with AAD mode binding and symlink rejection). The user chooses between two unlock modes in Settings:
  1. **Passphrase-Locked (Recommended):** Key derived via **Argon2id** (`m=64 MiB`, `t=3`, `p=1`, 16-byte CSPRNG salt) + **AES-256-GCM** (12-byte CSPRNG nonce). True cryptographic confidentiality at rest; the user enters the passphrase once per app session to unlock into zeroized RAM (`Lock` wipes RAM on demand).
  2. **Auto-Unlocked (Webtop / proot Convenience):** Encrypted with **AES-256-GCM** using a domain-separated key derived from a 256-bit random local master key stored in `~/.crustagent/.vault.key` (mode `0600`). Eliminates startup prompts and prevents plaintext key exposure on disk; honest threat boundary: any process with full read access to the user's home directory can read both files. Switching to Passphrase-Locked or deleting the key zeroes and removes `.vault.key`.
- **Prohibited storage locations:** Never written in plaintext to `localStorage`, `sessionStorage`, `~/.crustagent/brain/`, `crustagent.db`, `.env` files, plaintext JSON/TOML configs, or workspace directories. Both `vault.enc` and `.vault.key` are hard-blocked against shell probes in `gate::safety_floor`.

### C. In Memory
- Wrapped in `zeroize::Zeroizing<String>` inside Rust so key bytes are overwritten in RAM when dropped.
- Custom `Debug` / `Display` implementations on credential structs always print `[REDACTED]` to prevent accidental leakage via `dbg!`, `tracing`, or panic backtraces.

### D. In Transit (HTTPS / TLS)
- All OpenRouter calls execute **exclusively from Rust** via `reqwest`—the WebView never makes direct network requests to OpenRouter.
- **Strict TLS:** Enforce `TLS 1.2+` minimum with native OS root certificate verification (`danger_accept_invalid_certs` is strictly forbidden).
- **Origin Pinning & Redirect Safety:** Requests are sent strictly to `https://openrouter.ai/api/v1/...`. Redirects to any non-`openrouter.ai` host must **never** forward the `Authorization: Bearer` header.
- **Hardcoded App Attribution:** Every request attaches:
  - `Authorization: Bearer <key>`
  - `X-OpenRouter-Title: CrustAgent`
  - `X-Title: CrustAgent`
  - `HTTP-Referer: https://crustagent.app`

### E. Redaction & Process Isolation
- A central `security::redactor` scrubs both the exact active key and regex patterns (`sk-or-v1-[A-Za-z0-9_-]+`, `Authorization:\s*Bearer\s+\S+`) from:
  - Application logs and error messages sent to the UI
  - SQLite `tool_runs` records
  - Terminal `stdout` and `stderr` returned to the model or rendered in chat
- **Child Process Env Scrubbing:** `run_command` strips `OPENROUTER_API_KEY` (and any CrustAgent-internal secrets) from spawned subprocess environments so a command cannot exfiltrate credentials via `env` or `printenv`.

---

## 3. In-App Permissions & Workspace Boundary Model

### Path Canonicalization & Git Worktrees
Before any file tool executes, `security::boundary` resolves the requested path:
1. Anchor relative paths to the active workspace root.
2. Canonicalize existing ancestors via `std::fs::canonicalize` (resolving all `..` segments and symlinks), then re-append any not-yet-created leaf filename for `write_to_file`.
3. Classify the resolved canonical path into one of three buckets:
   - `InsideWorkspace`: strictly within the canonical active workspace root.
   - `InsideAllowedExternal`: strictly within a directory explicitly added by the user to this workspace's `workspace_allowed_dirs`.
   - `OutsideBoundary`: anywhere else on the filesystem.
4. **Git Worktrees:** When a workspace contains a `.git` file (`gitdir: ...`), CrustAgent records `git_common_dir` for repo/branch metadata while keeping filesystem confinement anchored strictly to the worktree's own canonical root (never silently granting access to sibling worktrees or parent directories).

### Permission Matrix (`Default` vs. `Turbo`)
Permission mode (**Default** — stored internally as `secure`, with backward-compatible `"request_review"` alias — or **Turbo**) is configured globally in **Settings → General / Permissions & Rules** and overridable per workspace. The active mode applies uniformly to the workspace root **and** its explicitly allowed external directories.

| Tool / Action | Inside Workspace or Allowed External Dirs | Outside Boundary |
| :--- | :--- | :--- |
| **File Reads** (`view_file`, `list_dir`, `find_files`, `grep_search`) | Auto-allowed (Default & Turbo) | **Always Gated** (user must approve or add external dir) |
| **File Writes / Edits** (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) | **Default:** Gated (`SecureWrite`, unless allowlisted)<br/>**Turbo:** Auto-allowed (subject to Stage 1 `deny` & `.git/**` floor) | **Always Gated** |
| **Terminal (`run_command`)** | **Default & Turbo:** **Always Gated unless matched by a saved safe prefix rule** or session whitelist (subject to Safety Floor & Stage 1 `deny`) | **Always Gated** |
| **Artifacts & Read-Only Brain/Memory** (`write_artifact`, `memory_search`, `memory_get`, `brain_read_*`) | Scoped strictly inside `~/.crustagent/brain/` (auto-allowed) | **Blocked** |
| **Global Identity & Promotion Writes** (`brain_core_file(write)`, `brain_promote`) | Enum/cap-validated (`0600`, no symlinks); **Force-Gated on web-tainted turns**; direct `write_to_file` into `~/.crustagent/**` is **Hard-Denied** | **Blocked** |
| **Web Fetch & Search** (`web_fetch`, `web_search`) | **Whitelisted site:** Auto-allowed<br/>**Blacklisted site:** Hard-denied (`deny` beats `allow`) | **Unlisted site:** Always Gated (Default & Turbo)<br/>**Private/Local/Non-HTTPS:** Hard-denied |

- **Protected `.git/**` Internals:** Even though `.git/` lies inside the workspace, any file write targeting `.git` or `.git/**` (`hooks`, `config`, worktree `.git` pointer) is **always gated** (`ProtectedGitInternal`, `allow_prefix = false`) in both Default and Turbo modes to prevent write-to-RCE.
- **Turn-Level Web-Taint Guard:** Whenever `web_fetch` or `web_search` succeeds in the current turn, any subsequent `brain_core_file(action="write")` or `brain_promote` call in that turn forces an explicit human confirmation gate—preventing indirect prompt injection from web pages from silently poisoning global identity or cross-project memory.

### Web Access & Hard Network Safety Floor (`web_fetch`, `web_search`)
- **Default-Gated URL Policy:** When no matching Allow/Deny rule exists in **Settings → Permissions & Rules** (`web_permission_rules`), every `web_fetch` and `web_search` request pauses and surfaces the inline Permission Gate (`Allow Once`, `Always Allow "<host>"`, `Always Deny "<host>"`, or `Deny`). Blacklist (`deny`) rules always override whitelist (`allow`) rules.
- **Canonical Patterns & Validation:** Supports exact host (`docs.rs`), subdomain wildcard (`*.github.com`, minimum 2 base labels — rejects `*`, `*.com`), and host + path prefix (`github.com/rust-lang/` on `/` segment boundaries).
- **Hard Network Safety Floor (Non-Negotiable):**
  - Strict **`https://` only** (rejects `http://`, `file://`, `ftp://`, `data:`, and embedded `user:pass@` credentials).
  - **Anti-SSRF & DNS Pinning:** Resolves DNS via `tokio::net::lookup_host`, blocks all loopback (`127.0.0.0/8`, `::1`), RFC1918 private, link-local / cloud metadata (`169.254.0.0/16`), CGNAT (`100.64.0.0/10`), ULA (`fc00::/7`), and IPv4-mapped IPv6 equivalents, and pins validated `SocketAddr`s into `reqwest` via `resolve_to_addrs`.
  - **Manual Hop-by-Hop Redirect Control:** Automatic redirects are disabled (`redirect::Policy::none()`); each redirect hop (max 5) re-runs the Safety Floor and Deny/Allow checks, refusing silent cross-host redirects to unlisted domains.
  - **Client Isolation & Untrusted Framing:** Uses an isolated `reqwest` client with zero OpenRouter credentials or cookies, 2 MiB streaming download cap, text MIME allowlist, `html2text` extraction capped at 24 KiB, central `Redactor` scrubbing, and explicit untrusted-data framing.

### Injection-Aware Prefix Allowlists (`Default` & `Turbo`)
When a user selects **Always Allow Prefix** on a gated command (e.g., `cargo test`):
- Prefix matching only applies to **clean single-command invocations** at token boundaries (`cargo test --lib` matches; `cargo test_evil` and `LD_PRELOAD=x.so cargo test` do not).
- Bare shell, escalation, interpreter, and destructive binaries (`sh`, `bash`, `sudo`, `env`, `rm`, `dd`, `python3`, `node`, `curl`, `wget`, etc.) are ineligible as saved prefix rules.
- Auto-approval is **immediately refused** (falling back to an explicit user prompt) if the command string contains any shell chaining, backgrounding, piping, substitution, control, or Bidi-spoofing constructs:
  - `&&`, `||`, `;`, `|`, `&`, `$(`, `` ` ``, `${`, `\n`, `\r`, `\0`, `<(`, `>(`, `<`, `>`, `(`, `)`, unquoted `\`, or Unicode Bidi/Trojan Source overrides (`U+202A`–`U+202E`, `U+2066`–`U+2069`).

### Hard Safety Floor (Always Enforced — Even in Turbo Mode)
Evaluated **before** Default/Turbo policy and never bypassable by mode toggles:
- **Catastrophic filesystem/device commands:** `rm -rf /`, `rm -rf ~`, `rm -rf $HOME`, `rm -rf /*`, `mkfs.*`, raw device `dd of=/dev/...`, `chmod -R 777 /`, fork bombs (`:(){ :|:& };:`), `curl|sh`.
- **Credential-store exfiltration probes:** direct invocations attempting to read host keyrings (`secret-tool`, `security find-generic-password`, `cmdkey`, `kwallet-query`, `freedesktop.secrets`, `.crustagent`, `vault.enc`, `.vault.key`, `OPENROUTER_API_KEY`).
- **Out-of-boundary command targets:** explicit absolute/home/parent paths outside the active workspace and its explicitly allowed external directories (while allowlisting benign virtual sinks like `/dev/null`).
- **Honest Turbo Boundary:** Turbo mode auto-allows in-workspace file edits (outside `.git/**` and `.crustagent/**`), while **terminal commands still require saved whitelist prefix matches or explicit approval**; when you approve or whitelist a command, it runs as your host OS user inside a scrubbed environment.

---

## 4. WebView, IPC & Local Storage Hardening

| Layer | Hardening Control |
| :--- | :--- |
| **Tauri 2.0 Capabilities** | `capabilities/default.json` grants only `core:event/window/app:default` + `dialog:allow-open` on window `main` — **zero** `fs:*`, `shell:*`, `http:*`, or `opener:*` plugin permissions. |
| **Content Security Policy (CSP)** | Strict prod CSP in `tauri.conf.json`: `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost https://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'` (plus Vite HMR `devCsp`). Fonts (`@fontsource/inter`, `@fontsource/jetbrains-mono`) are bundled locally. |
| **Markdown & Mermaid XSS** | Raw HTML tags in Markdown are disabled (`react-markdown` without `rehype-raw`), dangerous URI schemes are blocked, code highlighting uses pure-JS `rehype-highlight` (zero Wasm/eval), and Mermaid runs with `securityLevel: 'strict'`, `htmlLabels: false`, and `DOMPurify` SVG sanitization forbidding `<foreignObject>`. |
| **Artifacts & SQLite (`crustagent.db`)** | `write_artifact` enforces strict filename regex `^[A-Za-z0-9][A-Za-z0-9._-]{0,127}\.md$` (no `..` or reserved OS names). SQLite uses 100% bound parameterized queries, `PRAGMA foreign_keys = ON`, `PRAGMA secure_delete = ON`, WAL mode, and `0600` file perms inside `0700` `~/.crustagent/brain/` dirs. |
| **Hard-Delete Privacy (`brain_forget`)** | Forgotten entries are permanently deleted from both Markdown files and `crustagent.db` (zeroed by `secure_delete = ON`, protected from crash resurrection by `brain_file_state.dirty`). |

---

## 5. OWASP Release Verification Checklist (Issue #13 Gate)

Before tagging `v0.0.0.1` (and any subsequent release), the following checks must pass:

- [ ] **Key Isolation:** Inspect WebView DevTools memory/network/localStorage and `~/.crustagent/brain/crustagent.db` — zero occurrences of the raw OpenRouter key.
- [ ] **Redaction Tests:** Unit tests confirm `sk-or-v1-...` and exact active keys are scrubbed from error chains, logs, and `run_command` stdout/stderr.
- [ ] **Boundary Escape Tests:** Unit tests confirm `../` traversal, symlink escapes pointing outside workspace, and non-existent leaf paths outside boundary all classify as `OutsideBoundary` and gate.
- [ ] **Prefix Injection Tests:** Unit tests confirm `cargo test && whoami`, `cargo test; ls`, and `cargo test $(id)` are rejected by a `cargo test` prefix rule.
- [ ] **Safety Floor Tests:** Unit tests confirm catastrophic commands and keyring-lookup commands gate even when workspace mode is `Turbo`.
- [ ] **XSS Smoke Check:** Rendering an artifact containing `<script>alert(1)</script>`, `<img src=x onerror=alert(1)>`, and `[x](javascript:alert(1))` produces inert text with zero execution.
- [ ] **Dependency Audit:** Run `cargo audit` (if installed) and `npm audit --omit=dev` prior to release tagging.

---

## 6. Post-MVP Governance & Workbench Hardening (`T12`–`T18`)

| Trap ID | Threat / Surface | Enforced Control |
| :--- | :--- | :--- |
| **`T12`** | Silent writes to `.crustagent/**` (rules, hooks, workflows, plugins) | `GateReason::ProtectedCustomization` forces explicit confirmation on writes inside `.crustagent/**`. |
| **`T13`** | Untrusted repo `.crustagent/hooks/*.json` executing shell commands | Monotonic cascade `System → Global → Workspace` (`deny > force_ask > ask > allow`); workspace `"command"` hooks fail closed unless `workspaces.hooks_trusted = 1`. |
| **`T14`** | SQLite `conversations` rebuild firing `ON DELETE CASCADE` | Orthogonal `plan_mode` & `goal_*` added strictly via forward-only `ALTER TABLE ADD COLUMN` (Migrations `004`–`005`). |
| **`T15`** | User `PreToolUse` hook `"overwrite"` redirecting a safe call to `vault.enc` / `/etc` | Overwritten args unconditionally re-run `WorkspaceBoundary`, `HardSafetyFloor`, and `System PreToolUse`. |
| **`T16`** | Hung or FD-leaking command hooks freezing tool dispatch | Closed `stdin`, `setpgid` group kill on `10s`/`30s` timeout + `CancellationToken`, `64 KiB` stdout cap, fail-closed `ask`/`deny`. |
| **`T17`** | Runaway `/goal` loops or surprise API spend on cold restart | Default `25`-continuation ceiling (`Continue +25`), 3-strike identical-error pause, cold-boot `active → paused` transition. |
| **`T18`** | Hostile `.git/config` `core.fsmonitor` / `diff.external` RCE in `ReviewView` | `tools/git_diff.rs` hardcodes `-c core.fsmonitor=false -c diff.external= --no-ext-diff --no-textconv` + `Redactor` pass + `256 KiB` cap. |
| **Plugin Isolation** | Plugin-bundled `hooks.json` / `hooks/` smuggling | `hooks/user_loader.rs` and `brain/plugins.rs` ignore plugin hooks by default unless explicitly opted in via `allow_hooks` per plugin in `config.json`. |

---

## 7. Global Identity & Memory Write-Path Hardening

| Control | Threat / Surface | Enforced Behavior |
| :--- | :--- | :--- |
| **Hard-Blocked Brain Writes (`hooks/system.rs:102–112`)** | Direct `write_to_file` / `replace_file_content` mutating `~/.crustagent/**` (`vault.enc`, `.vault.key`, `config.json`, `CRUSTAGENT.md`) | Immutable System `PreToolUse` hook unconditionally denies workspace write tools targeting `~/.crustagent/`. |
| **Enum-Restricted `brain_core_file` (`tools/core_file_tools.rs`)** | Path traversal or arbitrary global file writes during `/interview` | Accepts only `IDENTITY.md`, `SOUL.md`, `USER.md`, or `TOOLS.md`; rejects symlinks via `symlink_metadata`, writes with strict `0600` perms, enforces fixed per-file char caps (`USER.md ≤ 4,000`), and allows only `read` while `ReconstructionLocked` or `PlanLocked`. |
| **Turn-Level Web-Taint Guard (`tools/memory_tools.rs`, `tools/mod.rs`)** | Indirect prompt injection from fetched web pages poisoning persistent global identity or long-term habits | `is_current_turn_web_tainted()` checks whether `web_fetch` or `web_search` succeeded since the latest `user` message; if tainted, both `brain_core_file(action="write")` and `brain_promote` force an explicit user confirmation gate (`GateReason::ProtectedCustomization`). |
| **Silent-Node Isolation (`memory/store.rs`, `tools/memory_tools.rs`)** | Dissolved/forgotten traces leaking back into active prompt context | `memory_search` and `render_memory_index` strictly exclude `retrieval_state = 'silent'` nodes and never inject raw node bodies into `messages[0]`. |


