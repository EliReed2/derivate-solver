# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (none yet; the brief holds commits until the person allows them)

## Where the build is

Stage 7, 2026-12-23. The first version is built: all 21 decisions in `PLAN.md`. The person has used it and asked for two changes (2026-12-24): the word list is gone and a supplement explains eight rules (T1), each in a box that opens (T2). `HANDOFF.md` says how to open it, what passed and what is theirs to decide.

Code: `crates/core/src` (rules, algebra, layout, graph, `api.rs` as the door), `web/`, `animations/solution.py`, three videos in `deck/media/`. The supplement: `notes` in `data/strings.json`, solved by `crates/core/src/notes.rs`. Tests: `crates/core/tests/{derive,stage,graph,door,notes}.rs`, `tests/browser/interactions.py`, `tests/manim/`, `tests/breaks.json`.

## Decisions in force

- No commit and nothing published, the journal included, until the person says so (DE-7, R1.4).
- No subagents. The only kit is manim. No new crate.
- Linear equation is read, never changed; this project builds without its folder (DE-6).
- The algebra is exact; approximate numbers serve the graph and the slope check only (DE-1).
- Run Builder's tools with `BUILDER_HOME=~/builder-setting` (R1.1).
- After a change to a rule, a string, `data/stage.json` or `layout.rs`: `cargo run -p export`, then render the videos (README, "The videos"). A test fails until the scenes match.

## What is next

The person reads the supplement, and says whether to commit (R1.4). Each request becomes a row in `TRIAGE.md`, then this file is rewritten.

## Lines to reopen

- `PLAN.md:7` decisions; `PLAN.md:73` answer table.
- `SECOND-ORDER.md:11`, rows R1.1 to R1.27; the strings are listed at its foot.
- `crates/core/src/simplify.rs:42`, the order of the algebra moves (R1.14, R1.15).
- `crates/core/src/graph.rs`, `middle_values`, how a graph gets its height (R1.19).

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:spec.D2`, `card:spec.D3`
