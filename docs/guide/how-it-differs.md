# What CrustAgent Does Differently — and Why

Many AI coding harnesses chase feature breadth—dozens of connectors, blind auto-approval toggles, and bolted-on vector databases—while leaving the core pair-programming loop noisy, expensive, or brittle.

CrustAgent narrows its focus to **the exact loop that does the real work** and solves five recurring pain points structurally.

---

## 5 Harness Traps CrustAgent Solves

| Common Harness Trap | What Goes Wrong in Practice | How CrustAgent Solves It |
| :--- | :--- | :--- |
| **1. Binary "Ask Everything" vs. Blind "YOLO" Mode** | Either you click Approve 80 times a session, or you toggle full autonomy and pray the agent doesn't run `rm -rf`, edit `.git/hooks`, or follow prompt injection from a webpage. | **Default vs. Turbo inside a non-negotiable frame.** Turbo auto-allows in-workspace file edits, while **terminal commands still require saved whitelist prefixes**, and the **Hard Safety Floor**, `.git/**` protection, outside-boundary gates, and **Web-Taint Guard** stay active in *every* mode. |
| **2. Context Bloat & KV-Cache Thrashing** | Re-injecting 80 KB of raw notes or mutating `messages[0]` on every tool step destroys prompt caching and burns tokens exponentially on long sessions. | **Frozen KV-Cache Prefix (`prefix_cache.rs`) + Delta Tail.** `messages[0]` freezes per compaction epoch; live `story.md` orbit and active artifacts emit in the turn tail *only when their hash changes* (`0` duplicate tokens on unchanged steps). |
| **3. Dual-DB Vector / Embedding Drift** | Pairing SQLite with an external vector DB forces API keys or local GGUF daemons, breaks whenever you swap embedding models, and drifts out of sync with edited files. | **Zero embeddings, single source of truth.** Markdown + SQLite FTS5/graph (`memory_search`, `memory_get`) paired with a tiny `≤1,500`-char **labels-only map** gives the agent recognition-over-recall with zero external daemons and zero re-embed pain. |
| **4. Repo Pollution & Forced Onboarding** | Some tools drop personal preference files into every Git repo you open or force a rigid 10-step wizard before you can type a prompt. | **Global-only optional identity + `/interview`.** `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` never touch your repos, are never auto-created on boot, work immediately if copied across machines, or can be drafted naturally via `/interview` (*environment by consent*). |
| **5. Silent Thinking Loops & Amnesia** | Reasoning models silently spin for minutes on a wrong assumption, or wake up in a new chat having forgotten yesterday's decisions. | **Gephyros Two-Lane Conscience + `/session-open`.** Six deterministic instinct checks + a slow-lane Socratic conscience (grounded in your project's past scars) break loops cleanly, while `/session-open` walks backwards (`Story → Artifacts → Transcript`) before mutating files. |

---

## Why Zero Embeddings Is a Deliberate Feature

Vector search is great for fuzzy document RAG, but coding harnesses mostly fail on **write-time curation and recognition**, not cosine similarity.

1. **Deterministic recall:** Exact error strings, file paths, symbol names, and relational scar signatures (`absolute-dropdown-clipped-by-overflow-scroll`) match cleanly in SQLite FTS5 BM25 weighted by `retrieval_state` gain and `ln_1p(weight)`.
2. **Recognition over recall:** A compact `≤1,500`-char `## Indexed Memory` table of contents (labels only—never raw bodies, never `silent` dissolved entries) sits in the frozen prefix so the agent sees *what* exists and calls `memory_get(node_id)` directly instead of blind keyword fishing.
3. **Zero extra infrastructure:** No embedding API bills, no 300 MB GGUF download required on boot, and no stale vector collections when you change models.

---

## Why Local-First Desktop (Tauri 2.0 + Rust)?

- **True OS-level key isolation:** Your OpenRouter API key lives in your OS Keyring (or an AES-256-GCM encrypted `vault.enc` fallback) inside Rust and **never enters WebView JS memory, `localStorage`, or logs**.
- **Native speed & low footprint:** Rust handles SQLite WAL, PTY terminals (`portable-pty`), canonicalized path resolution, and SSE streaming while React renders a calm, responsive 3-pane UI.
- **Explicit non-goals for v1:** No cloud sync, no multi-user auth, no browser automation sprawl—everything stays inspectable in plain files under `~/.crustagent/`.
