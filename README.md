# Unstuck

A local-first executive-function companion. No account, server or API key.

This branch (`rust-rebuild`) is an early rebuild in Rust and Leptos. The original beta is on [`main`](../../tree/main).

## What works

- Break a task into steps, with three levels of help (built-in templates, no AI)
- One step at a time, with a timer you start and pause yourself
- Edit and remove steps
- Brain dump and reusable routines
- Room reset checklists with before and after photos
- Import a backup from the beta (replaces current data after asking)
- Saves in your browser; designed to work offline and be installable

## Not done yet

- Backup export
- Windows app (Tauri)
- Optional local AI
- Testing on real phones

## Run locally

Needs [Rust](https://rustup.rs).

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cd crates/web
trunk serve
```

## Test

```bash
cargo test                       # planner and backup format
(cd crates/web && trunk build)
npm install --no-save playwright@1 && npx playwright install chromium
node e2e/test.mjs                # browser test (needs python3)
```

## Privacy

Data stays in your browser. Clearing site data deletes it, and there is no export yet. Room photos are never saved or uploaded.

This is a support tool, not a diagnosis or treatment.

See `LICENSE`, `PROJECT_STATUS.md` and `BACKLOG.md`.
