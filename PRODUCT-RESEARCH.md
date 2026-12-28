# Product research and design decisions

Research checked December 28, 2026. Feature inspiration is not a claim of endorsement or affiliation.

| Product | Useful pattern | What Unstuck adopts or changes |
|---|---|---|
| Goblin Tools | Magic ToDo lets the user control how much decomposition they need; estimator offers rough duration | Support level controls granularity, estimates remain explicitly approximate, and each step stays anchored to the user's original task. |
| Tiimo | Visual planning, brain-dump capture, AI task breakdown, step timers | Quick capture, a mental inbox, visible estimates, and one-step focus. |
| Structured | A place for unscheduled tasks separate from scheduled day plans | Keep an inbox-first workflow; do not force a date/time on every task. |
| Routinery | One step at a time, optional voice/auto-next, flexible reordering | Focus mode surfaces one step and lets the user choose when to move on. |
| Finch | Pause Mode preserves progress instead of punishing missed days | No streak loss, no guilt language, and no daily maintenance requirement. |

## Product decisions

1. **Separate support from energy.** Support describes the amount of scaffolding requested, not the user's capacity or competence. Energy can be added later as a distinct optional signal.
2. **Context before generic decomposition.** Recognize task domains and preserve nouns, objects, purpose and constraints. If the task is unknown, use a transparent generic plan that repeats the user's actual task rather than unrelated household actions.
3. **Useful estimates, not false precision.** Every duration is an editable starting guess. A timer is optional and never forces a task transition.
4. **Room reset is a workflow, not a photo gimmick.** Capture before, select room, review a specific checklist, execute, capture after, compare. Image captions are suggestions, not facts; no detected item is claimed when vision is unavailable.
5. **Calm interface.** One primary action per panel, fewer nested cards, clear hierarchy, persistent compact navigation, no cluttered modal stack.
6. **Local-first honesty.** Bundled deterministic task logic works offline. Optional vision runs on-device after model download. No API keys or remote inference. Do not label templates as generative AI.
7. **No shame mechanics.** No streaks, scores, punitive reminders, or productivity grades.

## References

- Goblin Tools, Magic ToDo: https://goblin.tools/ToDo (adjustable “spiciness” controls how much breakdown is requested; includes editing, estimates and export).
- Tiimo, AI planning: https://www.tiimoapp.com/product/ai-planning (task breakdown, time estimates and flexible planning).
- Tiimo, tasks and to-dos: https://www.tiimoapp.com/faq/manage-tasks (separates scheduled tasks from an unscheduled mental inbox).
- Structured, Inbox: https://help.structured.app/en/articles/338178 (stores tasks without a specific date/time).
- Routinery, Timer Guide: https://blog.routinery.app/timer-guide (step-by-step routine timer and flexible order).
- Finch, Pause Mode: https://help.finchcare.com/hc/en-us/articles/37936144770701-Pause-Mode (preserves streak/progress while hiding most features during a pause).
- Goblin Tools Estimator: https://ios.goblin.tools/Estimator (rough time estimates; effort setting changes interpretation).
