# Unstuck architecture

## Beta 0.3 shape

- **Presentation:** responsive static PWA, single-page navigation, accessible native controls, mobile bottom navigation and desktop top navigation.
- **Application state:** one versioned state object in browser `localStorage`; JSON import/export for portability.
- **Task planning:** deterministic domain templates are bundled in the app and work offline. They are the safe fallback and the source of truth for common household/digital tasks.
- **Optional local text inference:** Transformers.js + `HuggingFaceTB/SmolLM2-360M-Instruct`, quantized Q4, loaded only after the user chooses to install it. Output is constrained to task-specific actions and rejected if it fails a basic relevance check; the deterministic planner remains the fallback.
- **Optional local vision:** Transformers.js + `Xenova/vit-gpt2-image-captioning` for a local image caption. A caption is treated as uncertain evidence, not a verified inventory. The app only says an item was detected if the caption names it; room actions are phrased as checks.
- **Offline:** service worker caches the app shell. Transformers.js model files are a separate, optional first-run download and must be cached by the model runtime. The core planner never depends on them.
- **Backend:** none. No account, server, API key, telemetry, or hosted inference endpoint.

## State schema

`unstuck.beta3.state`:

- `tasks[]`: `id`, `title`, `created`, `done`, `source`, optional `estimate`, `note`, `parent`, `completedAt`.
- `support`: `lots | some | little`.
- `rooms[]`: metadata only; image blobs are not written to localStorage in this beta.
- `routines[]`: `id`, `name`, `steps[]`.
- `completed`: reserved for future aggregate stats.

## Guardrails

1. Keep support level separate from energy/capacity.
2. Do not invent unrelated actions to fill a checklist.
3. Always show the original task above generated steps.
4. Let users edit or remove steps before saving.
5. Estimates are suggestions, never deadlines.
6. Never force automatic progression or completion.
7. Keep room-photo interpretation reviewable and non-judgmental.
8. If local model inference fails, fall back to bundled templates without breaking the workflow.

## Next engineering milestones

- IndexedDB-backed encrypted/exportable photo history and room sessions.
- Browser/device compatibility matrix and model memory profiling, especially iOS Safari.
- Stronger task-intent parser with a clarification path for ambiguous inputs.
- A compact, instruction-tuned model benchmarked against a curated set of real executive-function tasks before selecting a default model.
- Calendar/reminder integration through explicit user permissions.
- Optional local backup sync, only after a clear privacy model exists.
