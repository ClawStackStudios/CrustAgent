# Cold-Zero Quickstart

Get **CrustAgent** built, running, and pair-programming on your machine in minutes—no prior knowledge of the harness required.

```mermaid
flowchart LR
  S1["1. Build & Launch<br/>npm run tauri dev"] --> S2["2. Connect OpenRouter<br/>OS Keyring or Vault"]
  S2 --> S3["3. Add Workspace<br/>Repo or Git Worktree"]
  S3 --> S4["4. Optional /interview<br/>FirstRunCard + Test Model"]
  S4 --> S5["5. Pair Program<br/>Gated Strokes &amp; Brain"]
```

---

## 1. Prerequisites

| Dependency | Requirement | Notes |
| :--- | :--- | :--- |
| **Rust Toolchain** | `rustc` + `cargo` (stable) | Install via [rustup.rs](https://rustup.rs) |
| **Node.js** | Node `20+` & `npm` | Builds the React 19 / Vite WebView frontend |
| **OpenRouter API Key** | `sk-or-v1-...` | Create at [openrouter.ai/keys](https://openrouter.ai/keys) |

### OS Native Dependencies (Tauri 2.0)

::: code-group
```bash [Linux (Debian / Ubuntu)]
sudo apt-get update && sudo apt-get install -y \
  build-essential \
  pkg-config \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

```bash [macOS]
xcode-select --install
```

```text [Windows]
Install Microsoft C++ Build Tools (Visual Studio Installer)
and ensure WebView2 is present (pre-installed on Windows 11).
```
:::

*(CrustAgent uses pure-Rust `rustls`, bundled SQLite, and pure-Rust D-Bus Secret Service `keyring`, so `libssl-dev` and `libsecret-1-dev` C headers are not required.)*

---

## 2. Clone, Install & Run

```bash
# 1. Enter the CrustAgent repository
cd CrustAgent

# 2. Install frontend dependencies
npm install

# 3. Launch desktop dev mode (Rust backend + Vite hot-reload)
npm run tauri dev
```

To build a production desktop binary:
```bash
npm run tauri build
```

---

## 3. First-Boot Walkthrough

### Step 1 — Connect OpenRouter (OWASP Keyring or Encrypted Vault)
1. Open **Settings → OpenRouter & Models** from the Left Sidebar.
2. Paste your OpenRouter API key (`sk-or-v1-...`) and click **Save**.
   - On desktop OSes with a keyring daemon (macOS Keychain, Windows Credential Manager, Linux Secret Service), the key is stored directly in your OS keyring inside Rust and **never returned to the WebView**.
   - On headless Linux / Webtop / `proot` environments without a keyring daemon, CrustAgent automatically offers its **AES-256-GCM Encrypted Local Vault** (`~/.crustagent/vault.enc`) in either **Passphrase-Locked** or **Auto-Unlocked** mode.
3. Click **Sync Models**, pick your default chat model (check context length and `Tools` badge), and click **Test** to verify a live reply and latency.

### Step 2 — Add a Project (or Git Worktree)
1. Click **+ Add Project** in the Left Sidebar and select any local folder—standard Git repo, **Git worktree**, or plain folder.
2. *(Optional)* Open **Project Settings** on that workspace to:
   - Override **Default** vs. **Turbo** permission mode just for this project.
   - Add **Allowed External Directories** if the agent needs scoped access to a sibling directory.

### Step 3 — Optional First Meeting (`/interview`)
Start a **New Chat**. If you haven't created any global identity files in `~/.crustagent/` yet, you'll see the **Optional First Meeting** card (`FirstRunCard`):
- **Test Model** — quick live OpenRouter latency check right from the empty chat.
- **Run `/interview`** — starts a natural 1–2 question/turn conversation covering your coding style, stack, redlines, and which local tools you actually want the agent to use. All 4 drafts (`IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md`) are previewed in chat before saving.
- **Manual Setup** — jumps straight to **Settings → Identity & Profile**.
- **Start coding now** — dismisses the card cleanly; `myStory.md` and `story.md` remain your memory backbone.

### Step 4 — Your First Gated Stroke
Ask CrustAgent to inspect a module or make a small edit. In **Default** mode:
- Reading workspace files and creating artifacts auto-run smoothly.
- Editing a workspace file or running a novel terminal command opens an inline **Permission Gate** card right in chat where you can **Allow Once**, **Always Allow Prefix**, allow for the session, or steer with **Option 4 (*"Or something else?"*)**.

---

## 4. Verification Commands for Contributors

```bash
# Frontend type-check & production bundle
npm run build

# Full Rust workspace tests
cargo test --workspace

# Fast headless core-engine tests (no GTK/WebKit link needed)
cargo test -p crustagent-core

# Build & preview this documentation site
npm run docs:dev
npm run docs:build
```
