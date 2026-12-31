## Summary
<!-- Concise description of what changed and why. -->

## Related Issues
<!-- e.g., Closes #1 -->

## Verification Checklist
- [ ] `npm run typecheck && npm run build` passes
- [ ] `cargo test -p crustagent-core` passes
- [ ] `cargo check --workspace` passes
- [ ] `npm run docs:build` passes (or N/A)
- [ ] Live `tauri dev` / desktop UI verified (or flagged explicitly as unrun)
- [ ] Modified code files remain `<300` LOC with nesting `<= 3`
