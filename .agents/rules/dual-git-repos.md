---
trigger: always_on
description: Distinguishes the outer CrustAgent code repo from the nested private .agents/brain git repo.
---

# Dual Git Repos (Context Note)

This workspace contains two separate, independent Git repositories:

- **Main project repo (`.`):** Tracks CrustAgent source code, docs, and `.agents/` plugin/rule config. `.agents/brain/` is gitignored here so pushing this repo to GitHub never includes brain history.
- **Brain repo (`.agents/brain/`):** Standalone private local Git repo (`git -C .agents/brain ...`) tracking `.agents/brain/` registers, `conversations/`, and `ideas/` independently from code branches.
