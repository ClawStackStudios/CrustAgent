# OWASP Key Hygiene, Network Rules & Write-Path Security

CrustAgent treats your OpenRouter API credentials, local filesystem, outbound network requests, WebView renderer, and persistent cross-project memory as **first-class security boundaries**.

---

## 1. OpenRouter API Key Lifecycle (OWASP Hygiene)

| Lifecycle Stage | Control Enforced in Rust (`security/keyring.rs`, `vault.rs`, `redactor.rs`) |
| :--- | :--- |
| **Entry (One-Way IPC)** | Pasting your key in **Settings → OpenRouter & Models** validates strict `sk-or-v1-...` syntax (rejecting CR/LF header-injection characters) and sends it one-way to Rust. No IPC command ever returns the raw key to the WebView—only a masked receipt (`sk-or-...a1b2`). |
| **Storage at Rest** | Stored natively in your **OS Keyring** (macOS Keychain, Windows Credential Manager, Linux D-Bus Secret Service). On headless Linux / WSL2 / Webtop / `proot` without a keyring daemon, CrustAgent falls back to an **AES-256-GCM encrypted local vault** (`~/.crustagent/vault.enc`, `0600` perms) supporting **Passphrase-Locked** (Argon2id/key-derived) or **Auto-Unlocked** modes. |
| **In Memory** | Held inside `Zeroizing<String>` buffers (`zeroize`) so secret bytes are scrubbed on drop. |
| **In Transit** | Pure-Rust `rustls` TLS 1.2/1.3 HTTPS exclusively to `https://openrouter.ai/api/v1/*` with hardcoded app attribution (`X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`). |
| **Global Redaction & Subprocess Scrubbing** | Installed at earliest process boot into both `tracing_subscriber` and `std::panic::set_hook`, `Redactor` scrubs the exact active key (raw + URL-encoded), `sk-or-v1-*` / `sk-or-*` tokens, `Authorization: Bearer ...`, and `OPENROUTER_API_KEY=...` across logs, SQLite rows, errors, and terminal output. Child processes spawn with sensitive environment variables stripped. |

---

## 2. Outbound Network & Anti-SSRF Hardening (`web_fetch` / `web_search`)

When the agent calls `web_fetch` or zero-key `web_search` (`tools/web_fetch.rs`):

1. **Strict `https://` Only:** Rejects `http://`, `file://`, `ftp://`, `data:`, and URLs carrying embedded `user:pass@` credentials.
2. **DNS-Pinned SSRF Protection:** Resolves hostnames via `tokio::net::lookup_host`, blocks loopback (`127.0.0.0/8`, `::1`), RFC-1918 private networks (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), link-local / cloud metadata (`169.254.0.0/16`), CGNAT (`100.64.0.0/10`), IPv6 ULA (`fc00::/7`), and IPv4-mapped IPv6 addresses, and **pins the validated `SocketAddr`s** into `reqwest` (`resolve_to_addrs`) to defeat DNS-rebinding attacks.
3. **Hop-by-Hop Redirect Re-Validation:** Automatic redirects are disabled (`redirect::Policy::none()`); every redirect hop (max `5`) re-runs SSRF and URL Allow/Deny checks so an allowed domain cannot bounce into `169.254.169.254` or a denied domain.
4. **Canonical URL Allow/Deny Rules (`Settings → Permissions & Rules`):**
   - Supports exact hosts (`docs.rs`), safe subdomain wildcards (`*.github.com` — minimum 2 base labels; rejects `*` or `*.com`), and host + path prefixes (`github.com/rust-lang/`).
   - **Deny always beats Allow**, and unlisted hosts prompt cleanly before connecting.
5. **Isolated Client & Untrusted Data Framing:** Uses a dedicated cookie-free, credential-free HTTP client with a `2 MiB` streaming download ceiling, text MIME allowlist, `24,000`-char clean Markdown/text extraction, `Redactor` scrubbing, and explicit untrusted-data framing.

---

## 3. Global Identity & Persistent Memory Write-Path Hardening

Because `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` and `~/.crustagent/brain/global/promoted.md` shape future conversations across *every* workspace, CrustAgent protects their write path with four independent layers:

1. **Immutable Direct-Write Block (`hooks/system.rs`):** General file tools (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) are **unconditionally hard-denied** from writing anywhere inside `~/.crustagent/**` (and `vault.enc` / `.vault.key` are hard-denied from both reads and rule `@[...](...)` includes).
2. **Enum-Restricted `brain_core_file` Tool (`tools/core_file_tools.rs`):**
   - Accepts **only** the four exact enum values `IDENTITY.md`, `SOUL.md`, `USER.md`, or `TOOLS.md`—arbitrary filenames or `../` segments are rejected before touching the filesystem.
   - Verifies targets are not symlinks (`symlink_metadata`), enforces per-file character caps (`USER.md ≤ 4,000`), writes atomically with `0600` permissions, and restricts itself to `read`-only while `/plan` or `/session-open` locks are active.
3. **Turn-Level Web-Taint Guard (`tools/memory_tools.rs` & `tools/mod.rs`):**
   - If `web_fetch` or `web_search` succeeded anywhere in the current turn (since the latest user message), the turn is flagged **web-tainted**.
   - Any attempt to call `brain_core_file(action="write")` or `brain_promote` during a web-tainted turn **forces an interactive user approval gate** in both Default and Turbo modes—preventing indirect prompt injection on a webpage from silently rewriting your `SOUL.md`, `TOOLS.md`, or `promoted.md`.
4. **Silent-Engram & Hard-Delete Isolation:** `retrieval_state = 'silent'` nodes never enter `messages[0]` or `memory_search`, while `brain_forget` permanently zeroes deleted SQLite rows via `PRAGMA secure_delete = ON`.

---

## 4. WebView CSP, XSS Sanitization & Safe Git Diffs

- **Least-Privilege Tauri 2.0 Capabilities & CSP:** `capabilities/default.json` grants zero direct FS/shell/HTTP plugins to the WebView; `tauri.conf.json` enforces a strict `default-src 'self'` CSP with locally bundled `@fontsource/inter` and `@fontsource/jetbrains-mono` fonts.
- **Markdown & Mermaid XSS Defense:** Raw HTML in Markdown is disabled (no `rehype-raw`), `javascript:` / `data:` links are neutralized, syntax highlighting uses pure-JS `rehype-highlight`, and Mermaid diagrams render under `securityLevel: 'strict'`, `htmlLabels: false`, and `DOMPurify` SVG sanitization forbidding `<foreignObject>`.
- **Hook-Safe Git Diffs & 2-Phase Attribution (`git_diff.rs` & `git_attribution.rs`):**
  - The Review tab runs Git with `-c core.fsmonitor=false -c diff.external= --no-ext-diff --no-textconv` (`256 KiB` cap + `Redactor`) so inspecting an untrusted repository's diff can never trigger malicious `.git/config` binaries.
  - Optional **2-Phase Git Attribution** (**Settings → General**) injects sanitized, control-char-scrubbed `User-Intention:` and `Co-Authored-By:` trailers via scoped `GIT_CONFIG_*` environment variables without mutating your repository's `.git/hooks/` directory.
