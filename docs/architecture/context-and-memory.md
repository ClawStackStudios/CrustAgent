# Context Shaping & Metabolic Memory

Long-running coding sessions fail in two opposite ways: either the harness **forgets everything** across sessions, or it **stuffs 80+ KB of raw history** into every prompt and destroys KV prompt caching.

CrustAgent solves both with a **4-layer wire architecture** backed by **zero-embedding SQLite FTS5 + Markdown**.

---

## 1. On-Disk Anatomy (`~/.crustagent/`)

All harness state lives outside your project repositories under strict `0700`/`0600` permissions:

```text
~/.crustagent/
├── vault.enc                                   # Optional AES-256-GCM fallback vault
├── CRUSTAGENT.md                               # Global user instructions (seeded on boot)
├── AGENTS.md                                   # Optional global agent rules
├── IDENTITY.md · SOUL.md · USER.md · TOOLS.md  # Optional global operating identity (never auto-created!)
├── config.json                                 # Plugin enable/disable & allow_hooks opt-in
├── history.jsonl                               # Cross-session workspace history index
├── agent/
│   ├── rules/                                  # Global modular rules (*.md)
│   ├── skills/                                 # Global skills (interview, story, session-open, session-close)
│   ├── plugins/                                # Global local plugins
│   ├── workflows/                              # Global explicit runbooks (*.md)
│   ├── hooks/                                  # Global user lifecycle hooks
│   └── plugin-data/                            # Isolated per-plugin data dirs
└── brain/
    ├── crustagent.db                           # SQLite WAL (chats, rules, nudges, memory_nodes/edges/fts)
    ├── user_profile.json                       # Synced global user name / preferred address
    ├── global/
    │   └── promoted.md                         # Durable cross-project habits & invariants
    ├── projects/
    │   └── <workspace-id>/
    │       └── myStory.md                      # Per-project active working story
    └── conversations/
        └── <conversation-id>/
            ├── story.md                        # Per-session User / Goal / Trajectory / Open Threads
            ├── user_profile.json               # Session user profile
            ├── transcript_full.jsonl           # Verbatim JSONL audit trail
            ├── agent_edits.json                # Latest-only diff tracking
            └── artifacts/                      # Saved Markdown artifacts + .metadata.json sidecars
```

---

## 2. The 4-Layer Context Pipeline

```mermaid
flowchart TB
  subgraph L1["Layer 1: Frozen Session Prefix — messages[0] (100% KV-Cache Byte-Identical)"]
    P1["CORE_SYSTEM_PROMPT + Active Rules (&lt;=64 KB)<br/>+ 4 Global Identity Files (1k / 2k / 4k fixed / 2k)<br/>+ Skills &amp; Workflows Index (names &amp; paths only)"]
    P2["Workspace Env + Capped promoted.md (&lt;=3.2k)<br/>+ Session-Start myStory.md Digest (&lt;=2.8k)<br/>+ Pinned Indexed Memory Map (&lt;=1.5k, labels only)<br/>+ Prior Sessions &amp; Compaction Checkpoint"]
    P1 --> P2
  end

  subgraph L2["Layer 2: Delta-Deduped Turn Tail — Last User Msg (&lt;ADDITIONAL_METADATA&gt;)"]
    T1["Live story.md Compact Orbit (Goal + Open Threads + last 3 beats)<br/>Emitted ONLY when hash changes!"]
    T2["Live active_artifacts List<br/>Emitted ONLY when added/updated!"]
    T3["Matched glob / @rule: rules · Active /skill or /workflow<br/>Task Evidence · Gephyros Socratic Nudges"]
  end

  subgraph L3["Layer 3: On-Demand Zero-Embedding Recall Tools"]
    R1["memory_search (SQLite FTS5 BM25) · memory_get (full node)<br/>brain_read_story · brain_read_transcript · read_artifact · brain_core_file"]
  end

  subgraph L4["Layer 4: Gated Write Path &amp; Compaction"]
    W1["Pre-Compaction Story Flush (~78% threshold)<br/>/dream Consolidation · Turn-Level Web-Taint Guard"]
  end

  L1 -->|"Frozen until /compact<br/>or mode/file change"| L2 --> L3
  W1 -.->|"Refreshes epoch"| L1
```

### Why This Cuts Token Waste Dramatically

1. **Frozen Epoch Prefix (`prefix_cache.rs`):** `ConversationContextCache` pins `messages[0]` per `(conversation_id, checkpoint_id, model_id, permission_mode, session_mode, plan_locked, core_files_fingerprint)` epoch. Writing a new `story.md` beat or creating an artifact mid-session **never** mutates `messages[0]`—preserving KV prompt caching across the entire conversation.
2. **Delta-Deduped Live Tail (`context.rs`):** Live `story.md` Compact Orbit and `active_artifacts` live in `<ADDITIONAL_METADATA>` on the latest user message, gated by content hashes. Unchanged turns emit **0 duplicate tokens**; as soon as a beat or artifact changes, the fresh delta emits once.
3. **Deterministic UTF-8 Caps (`bootstrap_budget.rs`):** Every global file is trimmed `75% head / 25% tail` using `char_indices()` (multi-byte emoji safe) with fixed caps:
   - `IDENTITY.md ≤ 1,000` · `SOUL.md ≤ 2,000` · `USER.md ≤ 4,000` (fixed) · `TOOLS.md ≤ 2,000`
   - `promoted.md ≤ 3,200` · `myStory.md` digest `≤ 2,800` · `## Indexed Memory` `≤ 1,500`
   - A deduped `CoreBudget` tail nudge fires once per epoch only if a file is actually clipped.
4. **Zero-Embedding FTS5 Recall (`memory_tools.rs`):**
   - `## Indexed Memory` gives the agent a tiny labels-only table of contents (`id`, `[register]`, `title`, `(relational_signature)`—zero bodies, zero `silent` dissolved nodes).
   - The agent calls `memory_get(node_id)` directly for known scars or `memory_search(query)` for FTS5 BM25 lexical search weighted by `retrieval_state` gain (`Permastore 2.5×`, `Hot 2.0×`, `Warm 1.0×`, `Cold 0.35×`, `Silent 0.0× excluded`) × `(1 + ln_1p(weight))`.

---

## 3. Compaction & Cold-Boot Reconstruction

- **Automatic (~78%) & Manual (`/compact`) Compaction:** Before summarizing older messages into a `CompactionCheckpointRecord`, CrustAgent runs a **Pre-Compaction Story Flush** so active decisions and open threads are preserved on disk. The new `checkpoint_id` cleanly starts a fresh frozen-prefix epoch.
- **Backward Walking (`/session-open`):** Locks workspace mutations (`ReconstructionLocked`) while the agent walks backwards through `Story → Artifacts → Transcript tail`, prints a verbatim `## Context Reconstruction` report comparing trail claims against live files, and waits for your confirmation before touching code.
