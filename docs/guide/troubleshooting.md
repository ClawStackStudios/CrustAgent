# Cold-Zero Troubleshooting & Platform Guide

Common setup, platform, and workflow questions when running or developing CrustAgent from scratch.

---

## 1. Keyring & Encrypted Fallback Vault (`vault.enc`)

### "OS Keyring unavailable" on Linux / WSL2 / Docker / Webtop
Desktop Linux distributions typically run `gnome-keyring-daemon` or `kwalletd` over D-Bus Secret Service. Minimal window managers, WSL2, SSH sessions, `proot`, and container desktops often don't run a Secret Service daemon.

**How CrustAgent handles it:**
- CrustAgent automatically detects when the OS keyring is unreachable and surfaces the **Encrypted Local Vault** (`~/.crustagent/vault.enc`, AES-256-GCM, strict `0600` permissions) in **Settings → OpenRouter & Models**.
- Choose between two modes depending on your threat model:
  1. **Passphrase-Locked:** Derives the decryption key from your passphrase; you unlock the vault once per app launch, and the key stays exclusively in `zeroize`-protected Rust memory.
  2. **Auto-Unlocked:** Uses a local `0600` machine keyfile (`.vault.key`—hard-blocked from all agent file tools and rule includes) for frictionless startup on single-user dev containers.

---

## 2. OpenRouter Models & Streaming

### The model replies in plain text but never calls tools
Agentic pair-programming requires a model that supports OpenAI-compatible **function/tool calling**.
1. Open **Settings → OpenRouter & Models**.
2. Click **Sync Models** and filter or look for the **`Tools`** capability badge next to the model name.
3. Click **Test** next to your chosen chat model (or Decision model) to verify live connectivity and inspect any redacted HTTP error details immediately.

### Compass / Decision Model is enabled, why didn't it fire on a turn?
By design (`compass_hook.rs:99`), **Compass** costs `$0` on read-only exploration and artifact drafting—it fires **only** on mutating workspace strokes (`write_to_file`, `replace_file_content`, `multi_replace_file_content`, and `run_command`). In **Turbo** mode, Compass downgrades file-edit alerts to non-blocking tail soft-nudges while still gating hard conflicts on `run_command`.

---

## 3. Linux WebKitGTK Display & Rendering

### Blank window, flicker, or black artifacts on Wayland / NVIDIA / containers
Tauri 2.0 on Linux uses native `WebKitGTK` (`webkit2gtk-4.1`), whose DMABUF hardware compositor can conflict with certain NVIDIA drivers, Wayland compositors, or virtualized GPUs.

Launch with DMABUF compositing disabled:
```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev
```
*(You can export `WEBKIT_DISABLE_DMABUF_RENDERER=1` in your shell profile if needed on that machine.)*

---

## 4. Permission Gates, Mode Locks & Hooks

### The agent says write tools or `run_command` are unavailable
Check the top of the Center Pane for an active mode-lock banner:
- **`/plan` or `/distill` (`PlanMode::Locked`):** Workspace mutations and `run_command` are stripped until `PLAN.md` / `DISTILL_PLAN.md` is written and you click **Proceed** on the inline artifact card (or start a new chat).
- **`/session-open` (`ReconstructionLocked`):** Mutations stay locked until the agent finishes its backward walk (`Story → Artifacts → Transcript`) and outputs its `## Context Reconstruction` section.

### Why did a workspace hook prompt `hook_untrusted:<name>`?
For clone safety (`T13`), shell `"command"` hooks inside `<workspace>/.crustagent/hooks/*.json` **never** execute automatically in an untrusted repository. Review the hook scripts in **Settings → Customizations → Hooks**, then toggle **Trust Workspace Hooks** on for that project if you trust them. *(Pure-Rust `"type": "rule"` hooks do not execute shell commands and work immediately.)*

### Why isn't my modular rule in `rules/*.md` loading?
Check two parser rules (`customizations.rs:306–312`):
1. Modular files in `rules/*.md` **must** include YAML frontmatter with an explicit `trigger:` (`always_on`, `glob`, `model_decision`, or `manual`). Standalone `CRUSTAGENT.md` and `AGENTS.md` files do not need frontmatter.
2. Write `globs:` as a comma-separated string (`globs: src/**/*.tsx, src/**/*.css`), **not** YAML square brackets (`[...]`).
3. Open **Settings → Customizations → Rules** and click **Refresh** to confirm your rule appears in the discovered list.

### How do I undo a temporary *"Allow for Session"* approval?
Open **Settings → Permissions & Rules** and click **Clear Session Whitelist** (or restart CrustAgent). Persistent prefix and URL rules can be deleted individually right below on the same tab.

---

## 5. Building & Testing CrustAgent Locally

### `cargo test` or `cargo check` hangs on `"Blocking waiting for file lock on build directory"`
If you have **`npm run tauri dev`** running in another terminal, Cargo's watcher holds a lock on `target/`. Either:
- Stop `npm run tauri dev` momentarily while running `cargo test --workspace`, **or**
- Point Cargo at a separate target directory for parallel CLI checks:
  ```bash
  CARGO_TARGET_DIR=target-test cargo test -p crustagent-core
  ```

### `/tmp` fills up during large Rust test suites (`No space left on device`, `os error 28`)
On container systems with a small `tmpfs`-backed `/tmp`, point `TMPDIR` to a disk-backed directory when running full workspace tests:
```bash
mkdir -p .tmp-test && TMPDIR="$PWD/.tmp-test" cargo test -p crustagent-core && rm -rf .tmp-test
```
