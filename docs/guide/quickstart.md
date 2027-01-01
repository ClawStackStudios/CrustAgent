# Cold-Zero Quickstart

Get **CrustAgent** running and pair-programming on your machine in minutes—either from a prebuilt release binary or by building from source.

```mermaid
flowchart LR
  S1["1. Launch CrustAgent<br/>Release Binary or tauri dev"] --> S2["2. Connect OpenRouter<br/>OS Keyring or Vault"]
  S2 --> S3["3. Add Workspace<br/>Repo or Git Worktree"]
  S3 --> S4["4. Optional /interview<br/>FirstRunCard + Test Model"]
  S4 --> S5["5. Pair Program<br/>Gated Strokes &amp; Brain"]
```

---

## Option A — Install Prebuilt Release (`0.0.0.1` — No Rust or Node Needed)

If you just want to run **CrustAgent** without compiling anything, grab the latest release (`v0.0.0.1` / `v0.0.0-alpha.1`) from [GitHub Releases](https://github.com/ClawStackStudios/CrustAgent/releases):

::: code-group
```bash [Linux (AppImage)]
chmod +x CrustAgent_*.AppImage
./CrustAgent_*.AppImage
```

```bash [Linux (Debian / Ubuntu .deb)]
sudo dpkg -i CrustAgent_*.deb
# If apt reports missing runtime libs:
sudo apt-get install -f
```
:::

- **Zero toolchain setup:** No Rust, Cargo, Node.js, or `-dev` headers required.
- **Linux baseline:** Prebuilt `.AppImage` and `.deb` bundles are compiled on `ubuntu-22.04` (`glibc 2.35+`) for broad desktop compatibility.
- **Only external requirement:** An OpenRouter API key (`sk-or-v1-...` from [openrouter.ai/keys](https://openrouter.ai/keys)), entered directly inside the app in **Step 1** below.
- *(On Linux Wayland/NVIDIA or container desktops, if WebKitGTK flickers or renders blank, launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./CrustAgent_*.AppImage`.)*

---

## Option B — Build From Source (Contributors & Developers)

### 1. Prerequisites

| Dependency | Requirement | Notes |
| :--- | :--- | :--- |
| **Rust Toolchain** | `rustc` + `cargo` (stable) | Install via [rustup.rs](https://rustup.rs) |
| **Node.js** | Node `20+` & `npm` | Builds the React 19 / Vite WebView frontend & VitePress docs |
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

*(CrustAgent uses pure-Rust `rustls`, bundled `rusqlite` with FTS5, and pure-Rust D-Bus Secret Service `keyring`, so `libssl-dev` and `libsecret-1-dev` C headers are not required.)*

---

### 2. Clone, Install & Launch

```bash
# 1. Enter the CrustAgent repository
cd CrustAgent

# 2. Install frontend dependencies
npm install

# 3. Launch desktop dev mode (Rust backend + Vite hot-reload)
npm run tauri dev
```

*(On Linux Wayland/NVIDIA or container desktops, if the WebKitGTK window flickers or renders blank, prefix with `WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev`—see [Troubleshooting](/guide/troubleshooting).)*

To build an optimized desktop release bundle:
```bash
npm run tauri build
```

---

## 3. First-Boot Walkthrough

### Step 1 — Connect OpenRouter (`Ctrl+,` → OpenRouter & Models)
1. Open **Settings → OpenRouter & Models**.
2. Paste your OpenRouter API key (`sk-or-v1-...`) and click **Save**.
   - **Desktop Keyring:** Stored directly in macOS Keychain, Windows Credential Manager, or Linux Secret Service inside Rust—**never** sent back to the WebView (only a masked status like `sk-or-...a1b2` is shown).
   - **Headless / Container Fallback:** If no OS keyring daemon is running, CrustAgent automatically offers its **AES-256-GCM Encrypted Local Vault** (`~/.crustagent/vault.enc`) in either **Passphrase-Locked** or **Auto-Unlocked** mode.
3. Click **Sync Models**, select a model that displays the **`Tools`** capability badge, and click **Test** to verify a live round-trip and latency.

### Step 2 — Register a Workspace (or Git Worktree)
1. Click **+ Add Project** in the Left Sidebar and pick any local folder—standard Git repo, **Git worktree**, or plain folder.
2. *(Optional)* Click the gear icon on the project to open **Project Settings**:
   - Override **Default** vs. **Turbo** permission mode just for this project.
   - Add **Allowed External Directories** if the agent needs scoped access to a sibling folder outside the repo root.

### Step 3 — Optional First Meeting (`/interview`)
Click **New Chat** (`Ctrl+N` / `Cmd+N`). When no global identity files exist in `~/.crustagent/` yet, the skippable **Optional First Meeting** card (`FirstRunCard`) appears:
- **Test Model** — quick live OpenRouter latency probe right from the empty thread.
- **Run `/interview`** — starts a natural 1–2 question/turn conversation covering your stack, coding style, redlines, and which local CLI tools you consent for the agent to use, previewing all 4 drafts (`IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md`) before saving.
- **Manual Setup** — opens **Settings → Identity & Profile** to author files directly.
- **Start coding now** — skips cleanly; `story.md` and `myStory.md` carry session continuity automatically.

### Step 4 — Run Your First Gated Stroke
Ask CrustAgent to inspect a file and make a small change. In **Default** mode:
- Workspace reads (`view_file`, `grep_search`, `find_files`, `list_dir`) and artifacts (`write_artifact`) run automatically.
- Workspace file edits and unwhitelisted terminal commands pause at an inline **Permission Gate** card right inside chat—press **`1`** (Allow Once), **`2`** (Deny), **`3`** (Save Whitelist Prefix / Session Allow), or **`4`** (*"Or something else?"* to steer).
- Switch a trusted repo to **Turbo** mode anytime when you want file edits to auto-run while keeping terminal command whitelists, `.git/**` protection, and the Hard Safety Floor locked.

---

## 4. Essential Contributor & Verification Commands

```bash
# Type-check & build production frontend bundle
npm run typecheck && npm run build

# Fast headless Rust core tests (no GUI/WebKit link needed)
cargo test -p crustagent-core

# Full Rust workspace check & test suite (close tauri dev first to release target/ lock)
cargo check --workspace && cargo test --workspace

# Preview or build this VitePress documentation site locally
npm run docs:dev
npm run docs:build
```
