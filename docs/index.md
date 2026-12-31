---
layout: home

hero:
  name: CrustAgent
  text: Two minds. One artifact.
  tagline: A lean, local-first desktop AI pair-programming harness built around security before the cut, metabolic memory, KV-cache-frozen context, and collaborative friction.
  actions:
    - theme: brand
      text: Start From Zero
      link: /guide/quickstart
    - theme: alt
      text: Why CrustAgent?
      link: /guide/philosophy
    - theme: alt
      text: How It Ticks
      link: /architecture/overview

features:
  - title: Security Before the Cut
    details: Features live inside non-negotiable walls—canonicalized WorkspaceBoundary, Default vs. Turbo presets, injection-guarded terminal whitelists, Hard Safety Floor, and turn-level web-taint guards.
  - title: Memory as a Metabolism
    details: Single-source-of-truth Markdown + SQLite FTS5 graph (zero embeddings, zero vector-DB drift). Write, Reflect, Promote, Dream, and cleanly Forget—explored visually in the anatomical Brain & Memory River.
  - title: KV-Cache-Frozen Context
    details: messages[0] freezes per compaction epoch while live story.md orbit and artifacts emit as hash-deduped deltas in the turn tail—cutting token waste without losing awareness.
  - title: Global Identity by Consent (/interview)
    details: Optional global ~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md files—never auto-created on boot, never polluting your Git repos, passively read if copied across machines, or drafted naturally via /interview.
  - title: Compass & Gephyros Conscience
    details: Optional pre-stroke Decisions sidecar (Compass -> Gephyros CallosalSignal) checks mutating strokes against your session intent—gating hard conflicts in Default mode and soft-nudging in Turbo.
  - title: Native 3-Pane Desktop Workbench
    details: Built with Tauri 2.0, Rust, and React. First-class Git worktrees, TipTap live-markdown composer, Active/Archived chats, conversation forking, recurring Automations, read-only diff/file browser, and interactive PTY terminal.
---

## The Core Loop at a Glance

```mermaid
flowchart LR
  H["Human Mind<br/>Vision · Oracle · Delete Key"] -->|"Intent & Friction"| W["3-Pane Desktop Workbench<br/>Tauri 2.0 · React · Rust Core"]
  W -->|"Frozen Prefix + Delta Tail"| L["OpenRouter LLM<br/>+ Optional Compass Sidecar"]
  L -->|"32 Built-In Tools"| G["5-Stage Security Gate<br/>Default / Turbo · Safety Floor · Taint"]
  G -->|"Verified Strokes"| R["Workspace / Git Worktree"]
  G -->|"Metabolic Memory"| B["~/.crustagent/brain/<br/>story.md · myStory.md · SQLite FTS5"]
  B -.->|"Cold-Boot Truth & Labels Map"| W
```

::: tip Built for the delete key — not feature sprawl
CrustAgent is **MIT Licensed** (`v0.0.0-alpha.1`), runs 100% locally on your machine with OS Keyring (or AES-256-GCM `vault.enc`) key isolation, and needs **zero** cloud accounts, **zero** embedding APIs, and **zero** external daemons.
:::
