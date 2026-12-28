# Rust rebuild status (branch `rust-rebuild`)

Done:
- `crates/core`: offline planner and beta backup format (`state::import`).
- `crates/web`: first Leptos screen (capture, breakdown, one step at a time, focus timer, routines, brain dump, room reset without AI). Saves to IndexedDB; service worker for offline use; checked by `e2e/test.mjs` in CI. Installable (manifest and icons). Includes backup import and step editing.

GitHub Actions runs the tests and the wasm build. Run locally with `trunk serve` in `crates/web`.

Deliberate change: "lots of help" no longer splices ". First," into step text.

The original beta (root files, `main`) is unchanged. No releases.
