# What CrustAgent Does Differently — and Why

Many AI coding harnesses chase feature breadth—dozens of cloud connectors, all-or-nothing `"YOLO"` auto-run flags, and heavy embedding daemons—while leaving the daily pair-programming loop noisy, token-expensive, or fragile.

CrustAgent narrows its focus to **the exact loop that does the real work** and solves six recurring architectural traps at the root.

---

## 6 Harness Traps CrustAgent Solves Structurally

| Common Harness Trap | What Goes Wrong in Real Sessions | CrustAgent's Structural Solution |
| :--- | :--- | :--- |
| **1. Binary "Ask Everything" vs. Blind "YOLO" Mode** | Either you click Approve 80 times an hour on routine file edits, or you toggle full autonomy and hope the model doesn't run destructive shell chains, touch `.git/hooks`, or follow indirect prompt injection from a fetched doc page. | **2-Mode `Default` vs. `Turbo` inside a non-negotiable frame.** `Turbo` auto-allows routine in-workspace file edits, while **terminal commands still require saved injection-guarded whitelist prefixes**, and the **Hard Safety Floor**, `.git/**` protection, outside-boundary gates, and **Web-Taint Guard** enforce in *every* mode. |
| **2. Context Bloat & KV-Cache Thrashing** | Re-injecting 80+ KB of raw notes or rebuilding `messages[0]` every time a scratchpad or artifact updates invalidates provider KV prompt caching and multiplies token spend across multi-step turns. | **Frozen Epoch Prefix (`prefix_cache.rs`) + Hash-Deduped Delta Tail.** `messages[0]` stays **100% byte-identical** throughout an epoch; live `story.md` orbit and `active_artifacts` move to `<ADDITIONAL_METADATA>` and emit *only when their hash changes* (`0` duplicate tokens on unchanged steps). |
| **3. Dual-DB Vector / Embedding Drift** | Bolting an external vector DB onto local files requires paid embedding keys or 300+ MB local GGUF daemons, breaks whenever you switch embedding models, and silently drifts from hand-edited Markdown. | **Zero embeddings, single source of truth.** Plain Markdown + bundled SQLite FTS5/graph (`memory_search`, `memory_get`) paired with a `≤1,500`-char **labels-only map** gives recognition-over-recall with zero daemons and zero re-indexing lag. |
| **4. Repo Pollution & Forced Onboarding Wizards** | Tools either litter every Git repo with personal preference files or block your first prompt behind a rigid 10-screen setup survey. | **Global-only optional identity + `/interview`.** `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` never enter your Git repos, are never auto-created on boot, load passively if copied across machines, or can be drafted naturally via `/interview` (*environment by user consent*). |
| **5. Premature "Done!" Claims & Unchecked Drift** | Agents declare victory in `/goal` runs without running tests, or drift away from your spec mid-refactor before you notice. | **SQLite `tool_runs` Evidence Gates + Pre-Stroke `Compass`.** `/goal` checks real `tool_runs` receipts (`task_evidence.rs`) before accepting completion, `/session-open` forces backward context verification before edits, and optional `Compass` (`/api/v1/decisions` → Gephyros `CallosalSignal`) checks mutating strokes against your intent. |
| **6. Unbounded Rule & Hook Sprawl** | Dropping large `AGENTS.md` files or cloning a repo with custom hooks either overflows the prompt window or silently executes untrusted shell scripts on your host. | **Priority-First `64k`-Char Budget + `hooks_trusted` Isolation.** Overflowing rules demote cleanly to 1-line pointers (`demoted_to_pointer`), plugin hooks stay disabled unless `allow_hooks: true`, and repo `"command"` hooks fail closed until you trust the workspace. |

---

## Why Zero Embeddings Is a Deliberate Engineering Choice

Vector cosine similarity excels at fuzzy semantic search over huge unstructured document lakes—but coding agents rarely fail because they couldn't match synonyms for `"authentication"`. They fail because **scars weren't structured at write time** or **the model didn't realize a relevant memory existed**.

1. **Exact lexical & structural precision:** Compiler codes (`E0382`), file paths (`gate/policy.rs`), crate names, and relational scar signatures (`controlled-escape-hatch-preserves-wall`) score cleanly in SQLite FTS5 BM25 (`unicode61` treats `_` and `-` identically) multiplied by `retrieval_state` gain (`Permastore 2.5×`, `Hot 2.0×`, `Warm 1.0×`, `Cold 0.35×`, `Silent 0.0×`) and `(1 + ln_1p(weight))`.
2. **Recognition over recall (`render_memory_index`):** A compact `≤1,500`-char `## Indexed Memory` table of contents (IDs, register tags, titles, and relational signatures—zero bodies) sits pinned in the frozen prefix. The model sees *what* it knows at a glance and fetches the exact node (`memory_get`), including **Migration `009` contrast fields** (`contrast_attempted`, `contrast_failed_why`, `contrast_resolved_with`).
3. **Zero operational drag:** Instant cold boot, zero background RAM usage, zero embedding API bills, and 100% deterministic unit tests (`cargo test -p crustagent-core`).

---

## Why Native Local-First Desktop (Tauri 2.0 + Rust)?

- **True OS-level secret isolation:** Your OpenRouter API key lives in macOS Keychain, Windows Credential Manager, Linux Secret Service, or an AES-256-GCM `vault.enc` fallback inside Rust—**never** inside WebView JavaScript memory, `localStorage`, or SQLite.
- **Native systems ergonomics:** Rust drives bundled SQLite WAL, interactive PTY terminals (`portable-pty`), canonicalized symlink/worktree boundaries, and scrubbed process groups (`setpgid`) without bundling a 250 MB Electron runtime.
- **Explicit v1 scope discipline:** No cloud sync accounts, no multi-agent token storms, no embedded browser sprawl—every byte of state is plain Markdown or SQLite under `~/.crustagent/`.
