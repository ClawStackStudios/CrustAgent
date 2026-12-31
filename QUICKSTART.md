# CrustAgent — QUICKSTART.md

> Get **CrustAgent** built, running, and pair-programming on your machine in minutes.  
> **Target:** `v0.0.0-alpha.1` (Tauri 2.0 + Rust + React/TypeScript, MIT Licensed).  
> **Related Docs:** [README.md](./README.md) · [PHILOSOPHY.md](./PHILOSOPHY.md) · [INTENT.md](./INTENT.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)

---

## 1. Prerequisites

| Dependency | Requirement | Notes |
| :--- | :--- | :--- |
| **Rust Toolchain** | `rustc` + `cargo` (stable) | Install via [rustup.rs](https://rustup.rs) |
| **Node.js** | Node `20+` & `npm` | Used to build the React/Vite WebView frontend |
| **OpenRouter API Key** | `sk-or-v1-...` | Create at [openrouter.ai/keys](https://openrouter.ai/keys) |

### OS System Dependencies (Tauri 2.0 + OS Keyring)

#### Linux (Debian / Ubuntu)
```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential \
  pkg-config \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```
*(Note: CrustAgent uses pure-Rust `rustls`, bundled SQLite, and pure-Rust D-Bus Secret Service `keyring`, so `libssl-dev` and `libsecret-1-dev` C headers are not required—only a running Secret Service daemon such as `gnome-keyring` or `kwallet` at runtime.)*

#### macOS
```bash
xcode-select --install
```
*(Uses macOS Keychain natively—no extra keyring packages required.)*

#### Windows
- Install **Microsoft C++ Build Tools** (Visual Studio Installer) and ensure **WebView2** is present (pre-installed on Windows 11).
- *(Uses Windows Credential Manager natively.)*

---

## 2. Run from Source

```bash
# 1. Enter the CrustAgent repository
cd CrustAgent

# 2. Install frontend dependencies
npm install

# 3. Launch in desktop development mode (Rust backend + Vite WebView hot-reload)
npm run tauri dev
```

### Build a Production Desktop Binary
```bash
npm run tauri build
```

### Run Local Verification Checks
```bash
# Frontend type-check & production bundle
npm run build

# Full Rust workspace tests (core engine + integration tests + Tauri check)
cargo test --workspace

# Fast headless core-engine-only test loop (no GTK/WebKit link needed)
cargo test -p crustagent-core
```

---

## 3. First-Boot Walkthrough

```mermaid
flowchart LR
    S1["1. Open Settings<br/>Save OpenRouter Key"] --> S2["2. Add Workspace<br/>Folder or Worktree"]
    S2 --> S3["3. Pair Program<br/>Stream + Tool Gates"]
    S3 --> S4["4. Right Panel<br/>Artifacts &amp; Brain"]
    S4 --> S5["5. Loop Hygiene<br/>Nudges &amp; Compaction"]

    style S1 fill:#0f172a,stroke:#38bdf8,color:#f8fafc
    style S2 fill:#1e1b4b,stroke:#a78bfa,color:#f8fafc
    style S3 fill:#064e3b,stroke:#34d399,color:#f8fafc
    style S4 fill:#451a03,stroke:#fbbf24,color:#f8fafc
    style S5 fill:#1e293b,stroke:#94a3b8,color:#f8fafc
```

### Step 1 — Connect OpenRouter (OWASP Keyring)
1. Open **Settings** from the bottom of the Left Sidebar.
2. Paste your OpenRouter API key (`sk-or-v1-...`) and click **Save**.
   - The key is stored directly in your OS credential store via Rust and **never returned to the UI** (you will only see a masked status like `sk-or-...a1b2`).
3. Click **Sync Models**, pick your default model (check context length and tool-use badge), and choose your default permission preset (**Default** recommended to start; **Turbo** auto-allows in-workspace file edits while still gating unwhitelisted terminal commands).
4. All requests are attributed to **CrustAgent** automatically in your OpenRouter activity panel.

### Step 2 — Add a Project (or Git Worktree)
1. Click **+ Add Project** in the Left Sidebar and select a local folder (a standard Git repo, a **Git worktree**, or any plain project folder).
2. *(Optional)* Open **Project Settings** on that workspace to:
   - Override **Default** vs. **Turbo** mode for just this project.
   - Explicitly add **Allowed External Directories** if the agent needs read/write access to a sibling folder outside the workspace root.

### Step 3 — Optional `/interview` & Starting the Core Loop
1. Click **New Chat** in the Left Sidebar. If no global identity files exist in `~/.crustagent/` yet, you will see the optional **First Meeting** card:
   - Click **Test Model** to verify live OpenRouter latency, **Run `/interview`** for a natural 1–2 question/turn introduction that drafts `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` (previewed before saving), **Manual Setup** to edit them directly in **Settings → Identity & Profile**, or **Start coding now** to skip cleanly (`myStory.md` remains the backbone).
2. In the **Center Pane**, you will see:
   - Collapsible **Thinking / Reasoning** blocks.
   - Clean tool activity cards (`toolSummary` / `toolAction`).
   - Inline **Permission Gate** cards whenever a workspace file edit runs in **Default** mode, an unwhitelisted terminal command runs (in **Default** or **Turbo**), a tool touches `.git/**` or a path outside your workspace + allowed dirs, an unmatched HTTPS site is requested, or the **Hard Safety Floor** / **Web-Taint Guard** triggers:
     - **Allow Once** — runs this single call.
     - **Always Allow Prefix** — saves a safe command prefix rule (injection-guarded against `&&`, `;`, `|`, `$(...)`, backticks).
     - **Deny** — refuses execution and returns your reason to the model so it can adapt.
3. Click **Stop** at any time to abort streaming or terminate a running terminal command cleanly.

### Step 4 — Inspect Artifacts & Your Living Brain
Open the **Right Side Panel** (`Ctrl+\` / `Cmd+\`, dockable left or right) to switch between its 5 permanent views and open artifact tabs:
- **Overview, Review (Git Diff), Files, Terminal (PTY) & Dynamic Artifact Tabs:** Inspect live session hooks/tasks, safe read-only Git diffs, workspace files, interactive PTY shells, and sanitized Markdown/Mermaid artifacts with per-line `+` review comments.
- **Brain Inspector:** Interactive lateral brain SVG opening a floating **Dream-Cloud** modal with:
  - **Hippocampus (Memory River):** Split-pane timeline for `This Session` (`story.md`), `Project Story` (`myStory.md`), and raw `Entries`.
  - **Neocortex (`global/promoted.md`):** Durable habits and invariants carried across all projects.
  - **REM · Dream:** Cross-conversation Dreamer proposals and consolidation.
- **Files & Terminal:** Read-only workspace file browser (`WorkspaceFilesView`) and interactive PTY terminal (`xterm.js` + `portable-pty`).

### Step 5 — Nudges & Compaction
- **Built-in Nudges** fire automatically on turn/step cadences to keep `myStory.md` truthful, trigger reflection, promote durable patterns, and hard-delete stale noise.
- Add your own **Custom Nudges** in **Settings → Nudges** (prompt + cadence by turns or tool calls).
- Watch the **Context Meter** in the Center Pane: compaction triggers automatically around `75%–80%` (running a Story Flush first), or click **Compact Now** at any milestone.

---

## 4. Where Your Data Lives

CrustAgent keeps all runtime state cleanly outside your repositories under `~/.crustagent/brain/`:

```text
~/.crustagent/
├── vault.enc                                # Optional AES-256-GCM fallback vault (Webtop / proot)
├── CRUSTAGENT.md                            # Global user instructions
├── IDENTITY.md · SOUL.md · USER.md · TOOLS.md  # Optional global operating identity (never auto-created on boot)
├── config.json                              # Plugin enable/disable & hook opt-in toggles
├── history.jsonl                            # Cross-session workspace history index
├── agent/
│   └── rules/ · skills/ · plugins/ · workflows/ · hooks/ · plugin-data/
└── brain/
    ├── crustagent.db                        # SQLite DB (workspaces, chats, messages, memory_nodes/fts, rules, nudges)
    ├── user_profile.json                    # Synced global user name / preferred address
    ├── global/
    │   └── promoted.md                      # Tier 2: Global promoted habits & preferences
    ├── projects/
    │   └── <project-id>/
    │       └── myStory.md                   # Tier 1: Per-project active working story
    └── conversations/
        └── <conversation-id>/
            ├── story.md · user_profile.json # Per-session story & profile
            ├── transcript_full.jsonl        # Full JSONL fragment trail
            ├── agent_edits.json             # Latest-only diff tracking
            └── artifacts/                   # Saved Markdown artifacts + .metadata.json sidecars
```

> **Security Note:** Your OpenRouter API key is **never** written to `~/.crustagent/brain/`, SQLite, logs, or frontend storage. It lives exclusively in your OS credential store (or encrypted `vault.enc` fallback).

---

## 5. Quick Troubleshooting & Power Shortcuts

- **Full Interactive Docs:** Run `npm run docs:dev` anytime to launch the local 17-page VitePress manual (`docs/`).
- **Slash Commands & Keyboard Shortcuts:** Type `/` in the composer for `/interview`, `/goal`, `/cancel-goal`, `/plan`, `/session-open`, `/compact`, `/dream`, `/distill`, `/story`, plus custom `workflows/` and `skills/`. Use `Ctrl/Cmd+B` (Left Sidebar), `Ctrl/Cmd+\` (Right Panel), `Ctrl/Cmd+,` (Settings), `Ctrl/Cmd+N` (New Chat), `Ctrl/Cmd+.` (Stop Turn), and keys `1`–`4` on inline Permission Gate cards. Click `CoreBudgetPill` to inspect global identity file budgets.
- **Orthogonal Toggles:** Use `Default / Turbo` for workspace edit permissions (terminal commands still require saved whitelist prefixes in both modes) and `Manual / Auto` (in **Settings → General / Permissions & Rules**) for Stage 2 Classifier assistance.
- **Linux: Keyring unavailable / unlock prompt fails**  
  Ensure a Secret Service daemon (`gnome-keyring-daemon` or `kwalletd`) is running, or configure the **Encrypted Fallback Vault** in **Settings → OpenRouter**.
- **Linux: Blank or flickering WebView on Wayland / NVIDIA**  
  Launch with WebKitGTK DMABUF disabled:
  ```bash
  WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev
  ```
- **Model does not invoke tools**  
  Open **Settings → OpenRouter** and verify the selected model displays the **Tool Use** capability badge.

