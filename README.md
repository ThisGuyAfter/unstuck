# Unstuck Beta 0.3

A mobile-first, installable, local-first executive-function companion. Static HTML/CSS/JS; no backend, account, API key, or build step required.

## Run locally

Open `index.html` for basic use. For installability and offline caching, serve the folder over HTTPS or localhost:

```bash
python -m http.server 8000
```

Then visit `http://localhost:8000`.

## Deploy to GitHub Pages

1. Create a public repository named `unstuck-executive-function` (or use your preferred repository).
2. Upload the contents of this folder to the repository root.
3. In Settings → Pages, choose Deploy from a branch, `main`, `/ (root)`.
4. Open the published HTTPS URL on iPhone Safari and use Share → Add to Home Screen.

## What works in this beta

- Local task inbox, completion, delete, JSON backup/restore.
- Three genuinely different support levels: lots of help produces more granular actions; some structure gives a practical sequence; just a nudge groups actions into broader steps.
- Task-specific breakdown templates for closets, photo libraries, living rooms, kitchens, laundry, desks, paperwork, packing, bathrooms, and email.
- One-step-at-a-time focus mode with adjustable timer and no forced completion.
- Room reset with photo capture/upload, room-specific checklist, before/after comparison, and optional on-device image captioning using Transformers.js + `Xenova/vit-gpt2-image-captioning`. A loaded local text model can further tailor a checklist from the caption. First model downloads require an internet connection; inference runs in the browser.
- Brain dump and repeatable routine builder.
- Responsive desktop/mobile layout and service-worker shell cache.

## AI transparency

The deterministic task planner is bundled and works offline. Optional local language inference uses `HuggingFaceTB/SmolLM2-360M-Instruct` (Q4) through Transformers.js; optional image captioning uses `Xenova/vit-gpt2-image-captioning`. Both models download to the device after the user chooses to load them. First-time downloads require internet and may be large. Text output is checked for task relevance and falls back to bundled templates if it is off-topic or unavailable. Photo captions are uncertain suggestions, not verified object detection. No API keys or remote inference endpoints are used.

## Privacy and storage

Tasks and routines are stored in browser localStorage. Room photos are kept in memory for the active session in this beta and are not uploaded to an app server. Export your data before clearing browser storage. Local browser storage is not encrypted and is specific to the browser/device.

## Known limitations

- No cross-device sync or accounts.
- No native push notifications, calendar integration, or OS-level app blocking.
- Image captioning is optional, model-dependent, and may be inaccurate. Always review its description; it is not a precise object detector or safety inspection.
- Task-specific templates are the reliable offline fallback. Optional local model runtime, licensing, performance and iOS Safari memory use still need device testing before a production claim.
- Room photo persistence across sessions is not yet implemented.

## Inspiration and product research

Unstuck borrows interaction patterns, not proprietary assets or code: Goblin Tools' adjustable task decomposition; Tiimo's visual task planning and per-step timing; Structured's inbox-first planning; Routinery's guided routine progression; and Finch's non-punitive pause philosophy. See `PRODUCT-RESEARCH.md`.

## License
MIT. See `LICENSE`.

## Developer smoke test

```bash
node tests/planner-smoke.mjs
```

The smoke test checks that photo-library tasks remain photo-specific, unrelated room chores are not inserted, support settings change plan granularity, and every generated step has an estimate.
