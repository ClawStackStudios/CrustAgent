# Context Shaping & Metabolic Memory

Long-running coding sessions usually fail at one of two extremes: either the harness **wakes up with amnesia** in every new chat, or it **stuffs 80+ KB of raw history** into `messages[0]` and busts KV prompt caching on every tool call.

CrustAgent solves both with a **4-layer wire architecture** backed by **zero-embedding SQLite FTS5 + plain Markdown**.

---

## 1. On-Disk Anatomy (`~/.crustagent/`)

All harness runtime state lives cleanly outside your Git repositories under strict `0700` directory and `0600` file permissions:

```text
~/.crustagent/
├── vault.enc                                   # Optional AES-256-GCM fallback vault (0600)
├── CRUSTAGENT.md                               # Global user instructions (seeded on boot)
├── AGENTS.md                                   # Optional global cross-harness agent rules
├── IDENTITY.md · SOUL.md · USER.md · TOOLS.md  # Optional global operating quartet (never auto-created!)
├── config.json                                 # Plugin enable/disable & allow_hooks opt-in
├── history.jsonl                               # Reverse-chronological workspace session index
├── agent/
│   ├── rules/                                  # Global modular rules (*.md)
│   ├── skills/                                 # Global skills (interview, story, session-open, session-close)
│   ├── plugins/                                # Global local plugins (<name>/plugin.json)
│   ├── workflows/                              # Global explicit runbooks (*.md)
│   ├── hooks/                                  # Global user lifecycle hooks (*.json)
│   └── plugin-data/                            # Isolated per-plugin data dirs (<name>/)
└── brain/
    ├── crustagent.db                           # SQLite WAL (chats, rules, automations, dreams, memory_nodes/edges/fts)
    ├── user_profile.json                       # Synced global user name & preferred address
    ├── global/
    │   └── promoted.md                         # Durable cross-project habits & invariants (pr_...)
    ├── projects/
    │   └── <workspace-id>/
    │       └── myStory.md                      # Per-project active working story (st_...)
    └── conversations/
        └── <conversation-id>/
            ├── story.md                        # Per-session User / Goal / Trajectory / Open Threads
            ├── user_profile.json               # Session user profile snapshot
            ├── transcript_full.jsonl           # Verbatim JSONL audit trail
            ├── transcript_compact.jsonl        # Compact step index for fast backward walks
            ├── agent_edits.json                # Latest-only per-conversation file diff tracking
            └── artifacts/                      # Saved Markdown artifacts + .metadata.json sidecars
```

::: info Two Complementary Memory Layers: Built-In Engine vs. Bundled `proactive-dev-ksd` Plugin
- **Built-in Rust Brain (`~/.crustagent/brain/`):** Ships natively inside every CrustAgent binary—powering `story.md`, `myStory.md`, `global/promoted.md`, the SQLite FTS5 memory graph (`memory_search` / `memory_get`), the anatomical **Brain Inspector & Memory River**, and the `/dream` **Global Cross-Conversation Dreamer**.
- **Repo-Bundled `proactive-dev-ksd` Plugin (`.agents/plugins/proactive-dev-ksd/`):** A portable customization plugin in CrustAgent's own repository that dogfoods CrustAgent's `SKILL.md` and hook system to maintain repo-tracked engineering registers (`.agents/brain/{myStory,decisionsMade,activeContext,long-term/*}.md`) via `/story`, `/dreaming`, `/waking-up`, and `/forgetting`.
:::

---

## 2. The 4-Layer Wire Context Pipeline

```mermaid
flowchart TB
  subgraph L1["Layer 1: Frozen Session Prefix — messages[0] (100% KV-Cache Byte-Identical)"]
    P1["CORE_SYSTEM_PROMPT + Active Rules (&lt;=64 KB)<br/>+ 4 Global Identity Files (1k / 2k / 4k fixed / 2k)<br/>+ Skills &amp; Workflows Index (names &amp; paths only)"]
    P2["Workspace Env + Capped promoted.md (&lt;=3.2k)<br/>+ Session-Start myStory.md Digest (&lt;=2.8k)<br/>+ Pinned Indexed Memory Map (&lt;=1.5k, labels only)<br/>+ Prior Sessions &amp; Compaction Checkpoint"]
    P1 --> P2
  end

  subgraph L2["Layer 2: Delta-Deduped Turn Tail — Last User Msg (&lt;ADDITIONAL_METADATA&gt;)"]
    T1["Live story.md Compact Orbit (Goal + Open Threads + last 3 beats)<br/>Emitted ONLY when SHA-256/content hash changes!"]
    T2["Live active_artifacts List<br/>Emitted ONLY when added/updated!"]
    T3["Matched glob / @rule: rules · Active /skill or /workflow<br/>Task Evidence · Due Cadence Nudges · Compass Soft-Nudges"]
  end

  subgraph L3["Layer 3: On-Demand Zero-Embedding Recall Tools"]
    R1["memory_search (SQLite FTS5 BM25) · memory_get (full node + contrast)<br/>brain_read_story · brain_read_transcript · read_artifact · brain_core_file"]
  end

  subgraph L4["Layer 4: Gated Write Path &amp; Epoch Refresh"]
    W1["Pre-Compaction Story Flush (~78% threshold)<br/>/dream Proposals · Turn-Level Web-Taint Guard"]
  end

  L1 -->|"Frozen across steps<br/>until epoch key changes"| L2 --> L3
  W1 -.->|"New checkpoint_id or file edit<br/>rolls fresh epoch"| L1
```

### How Each Layer Protects Both Recall and Token Spend

1. **Frozen Epoch Prefix (`loop_engine/prefix_cache.rs`):**
   - `ConversationContextCache` caches `messages[0]` keyed by `(conversation_id, checkpoint_id, model_id, permission_mode, session_mode, plan_locked, core_files_fingerprint)`.
   - Appending a `story.md` beat (`story_append` / `story_update_sections`) or creating a `PLAN.md` artifact mid-session **never** mutates `messages[0]`, keeping provider KV prompt caching warm across 20+ tool steps.
2. **Delta-Deduped Dynamic Tail (`loop_engine/context.rs`):**
   - Mutable session awareness (`story.md` Compact Orbit: `Goal`, `Open Threads`, and the latest `3` trajectory beats, plus `active_artifacts`) is tracked by hash inside `ConversationContextCache`.
   - When unchanged between turns, CrustAgent emits **0 duplicate tokens**; the moment a beat or artifact updates, the fresh delta injects once into `<ADDITIONAL_METADATA>`.
3. **Deterministic UTF-8 Head/Tail Budgets (`brain/bootstrap_budget.rs`):**
   - Every bootstrap file is trimmed `75% head / 25% tail` on clean UTF-8 `char_indices()` boundaries:
     - `IDENTITY.md ≤ 1,000` · `SOUL.md ≤ 2,000` · **`USER.md ≤ 4,000` (fixed)** · `TOOLS.md ≤ 2,000`
     - `global/promoted.md ≤ 3,200` · `myStory.md` session-start digest `≤ 2,800` · `## Indexed Memory` `≤ 1,500`
   - If any global file exceeds its cap, a deduped `CoreBudget` warning fires once per epoch in the tail rather than silently dropping content.

---

## 3. SQLite FTS5 Memory Graph & Contrast Schema (Migrations `008`–`009`)

Instead of an external vector database, `crustagent.db` maintains `memory_nodes`, bi-temporal `memory_edges`, and an FTS5 virtual index (`memory_fts` with `unicode61` tokenization):

- **Shared Labels-Only Map (`render_memory_index`):** Injects a `≤1,500`-char table of contents (`node_id`, `[register]`, `title`, and `(relational_signature)`) into `messages[0]`—excluding all `silent` nodes and omitting raw bodies so the agent uses recognition over blind keyword guessing.
- **Hybrid Rust Ranking (`memory/store.rs`):** `memory_search(query, limit)` ranks FTS5 BM25 hits in Rust without requiring non-standard SQLite math extensions:
  ```text
  score = (-bm25) * state_gain * (1.0 + ln_1p(weight))
  ```
  where `state_gain` weights `Permastore (2.5×) > Hot (2.0×) > Warm (1.0×) > Cold (0.35×)` and strictly excludes `Silent (0.0×)`.
- **Transfer & Contrast Fields (`Migration 009`):** `memory_get(node_id)` returns not just *what* held, but *what failed along the way*: `relational_signature`, `contrast_attempted`, `contrast_failed_why`, `contrast_resolved_with`, and `mapping_note`.
- **Two Clean Ways to Retire Memory:**
  - **`brain_forget(entry_id, tier)`:** Permanently hard-deletes accidental typos or ephemeral noise from `myStory.md` / `promoted.md` and SQLite (`PRAGMA secure_delete = ON`).
  - **`Silent` retrieval state:** Retires aged or superseded FTS5 memory nodes out of `messages[0]` and `memory_search` **by correspondence** without erasing historical provenance.

---

## 4. Compaction & Backward-Walking Cold Boot (`/session-open`)

- **Token-Aware Compaction (`~78%` auto or `/compact [focus]`):** Runs a **Pre-Compaction Story Flush** first so active threads land safely in `story.md`, summarizes older messages into a `CompactionCheckpointRecord`, and bumps `checkpoint_id` to start a clean KV-cache epoch.
- **Backward Reconstruction (`/session-open`):** Enters `ReconstructionLocked` mode while the agent walks backwards from fastest summary to ground truth (`story.md` → `list_artifacts`/`read_artifact` → `brain_read_transcript` tail), spot-checks claims against live workspace files with `view_file`/`grep_search`, and outputs a structured `## Context Reconstruction` report before unlocking mutations.
