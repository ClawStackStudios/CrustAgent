# CI Offload & Branch/PR Workflow (CrustAgent)

- **Offload Rust/frontend builds and tests to GitHub CI.** Do not run local `cargo test` / `cargo check` / `tauri build` when a live `tauri dev` server or container disk limit is active.
- **Pre-push symbol read-back:** Before pushing code to async CI, read exact enum variants, module re-export visibility, and callers of every modified signature.
- **Branch + PR for code issues:** Cut a short-lived branch (`feat/issue-N-...` / `fix/issue-N-...`), open a PR referencing `Fixes #N`, and merge into `main` only after `pr-check.yml` passes green. Keep `main` green.
