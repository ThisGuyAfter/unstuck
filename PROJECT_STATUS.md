# Rust rebuild status (branch `rust-rebuild`)

Done: `crates/core`, the offline planner ported from `index.html`. Check with `cargo test`.

Deliberate change: "lots of help" no longer splices ". First," into step text, which garbled sentences.

Blocked in the current cloud session: no crates.io access and no `wasm32-unknown-unknown` target, so Leptos and Tauri cannot be built there.

The original beta (root files, `main`) is unchanged.
