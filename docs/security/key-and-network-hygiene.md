# OWASP Key Hygiene, Network Rules & Write-Path Security

CrustAgent treats your OpenRouter API key, local filesystem, network boundary, and persistent agent memory as **first-class security surfaces**.

---

## 1. OpenRouter API Key Lifecycle (OWASP Hygiene)

| Stage | Control Enforced |
| :--- | :--- |
| **Entry (One-Way IPC)** | Pasting your key in **Settings → OpenRouter & Models** sends it one-way to Rust. IPC **never** returns the raw key to the WebView—only a masked status (`sk-or-...a1b2`). |
| **Storage at Rest** | Stored natively in your **OS Keyring** (macOS Keychain, Windows Credential Manager, Linux Secret Service). On headless Linux / Webtop / `proot` without a keyring daemon, CrustAgent falls back to an **AES-256-GCM encrypted local vault** (`~/.crustagent/vault.enc`, `0600` perms) supporting **Passphrase-Locked** or **Auto-Unlocked** modes. |
| **In Memory** | Wrapped in `zeroize` buffers so key bytes are wiped on drop. |
| **In Transit** | Pure-Rust `rustls` HTTPS only to OpenRouter, with hardcoded attribution headers (`X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`). |
| **Redaction & Process Isolation** | A global `Redactor` strips secret tokens from tracing logs, panics, error messages, terminal output, and tool JSON before persistence. Child terminal processes run with scrubbed environments. |

---

## 2. Network Access & SSRF Protection (`web_fetch` / `web_search`)

- **HTTPS-only:** Plain `http://`, `file://`, and non-HTTPS schemes are rejected.
- **SSRF / Private-IP Hard Block:** Loopback (`127.0.0.0/8`, `::1`), RFC-1918 private subnets (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), link-local / cloud metadata (`169.254.169.254`), and internal hostnames are hard-denied.
- **Explicit URL Allow/Deny Rules:** Manage allowed and denied domains in **Settings → Permissions & Rules → Network Access Rules**. Unmatched public HTTPS hosts always prompt before fetching.
- **Untrusted Data Separation:** Fetched web content is strictly treated as untrusted external data—never executable instructions.

---

## 3. Global Identity & Memory Write-Path Hardening

Because persistent memory (`~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` and `global/promoted.md`) shapes future sessions across all projects, CrustAgent guards the write path structurally:

1. **Hard-Blocked Direct Brain Writes (`hooks/system.rs`):** Workspace write tools (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) are **unconditionally denied** from writing anywhere inside `~/.crustagent/**`.
2. **Enum-Restricted `brain_core_file` Tool (`tools/core_file_tools.rs`):**
   - Accepts **only** the 4 exact filenames: `IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md` (path traversal like `../vault.enc` is rejected before touching disk).
   - Rejects symlinks (`symlink_metadata`), writes with strict `0600` permissions, enforces per-file character caps (`USER.md ≤ 4,000`), and allows only `read` while `/session-open` or `/plan` locks are active.
3. **Turn-Level Web-Taint Guard (`tools/memory_tools.rs` + `tools/mod.rs`):**
   - If `web_fetch` or `web_search` succeeded since the latest user message in the conversation, the current turn is marked **web-tainted**.
   - Any attempt to call `brain_core_file(action="write")` or `brain_promote` during a web-tainted turn **forces an explicit user confirmation gate**—blocking indirect prompt injection from webpages from silently poisoning your persistent identity or global habits.
4. **Silent-Node Isolation:** Dissolved/forgotten entries (`retrieval_state = 'silent'`) are excluded from `memory_search` and `## Indexed Memory` so retired traces never leak back into active prompts.

---

## 4. Safe Git Diff & 2-Phase Git Attribution

- **Read-Only Diff Hardening (`tools/git_diff.rs`):** Invokes Git with `-c core.fsmonitor=false -c diff.external= --no-ext-diff --no-textconv` + `Redactor` + `256 KiB` cap so opening an untrusted repo's Review tab can never execute malicious `.git/config` hooks.
- **Deterministic 2-Phase Git Attribution:** When enabled in **Settings → General**, CrustAgent automatically attaches clean `Co-Authored-By:` and `User-Intention:` trailers to agent commits via scoped `GIT_CONFIG_*` hooks without relying on the model to remember trailer syntax.
