# Handoff

Stage 7, written by the agent. A fresh session starts from `STATE.md` and this file, not from memory.

Commit: 144a989

## What this is

A browser page for calculus students. They type a function of x and step through its derivative, with a reason for each step. Two graphs show what the answer means, three videos show worked examples, and a supplement explains each rule. It is live at https://elireed2.github.io/derivate-solver/, and its source is at https://github.com/EliReed2/derivate-solver.

## Rules that hold it up

| Rule | Held by |
| --- | --- |
| DE-1, DE-2: the algebra is exact and each step keeps the value | `every_step_keeps_the_value` |
| DE-3: an answer that disagrees with the measured slope is not shown | `an_answer_that_fails_the_check_is_not_shown` |
| DE-4: a symbol keeps its id and text for life | `no_id_is_used_twice_and_each_symbol_says_where_it_goes`, `a_symbol_keeps_its_text_for_life` |
| DE-5: the derivative is drawn only where the function exists | `ln_has_no_derivative_curve_left_of_zero` |
| The videos show the core's own steps | `exported_scenes_match_the_core`, `tests/manim/` |

## Shape of the code

`README.md` has the table. Inside the core: `parse` reads, `rules` and `simplify` change the tree, `steps` puts the changes in order, `check` compares with the curve, `story` words them, `layout` places the symbols, `curve` and `graph` draw, and `api` is the door.

## Commands

| Command | Prints when it passes |
| --- | --- |
| `./scripts/build.sh`, then `python3 scripts/serve.py` | the page at http://127.0.0.1:8000/ |
| `BUILDER_HOME=~/builder-setting ./scripts/check.sh` | `BUILDER CHECK PASSED` |
| `python3 scripts/break_tests.py` | `104 of 104 breaks caught` |

## What will bite within the hour

- A changed string, size or rule makes the videos stale, and a test fails until they are rendered again. The README gives the commands.
- The core may not hold a decimal number, even in its own unit tests. Tests that need one go in `crates/core/tests/`.
- Without `BUILDER_HOME`, some of Builder's tools do not run (R1.1).

## The journal

`../differential-equation-journal/index.html`, not published. Its newest entry is "The solver is public on GitHub Pages".

## Open for the person

- **R1.4:** say when to commit in the journal. The project itself is committed (T3).
- **R1.14:** decide whether the longer answers, such as `(x + 1)(x + 2)^2(2(x + 2) + 3(x + 1))`, read well enough.
- **R1.23:** drag the point with a finger on a real phone, and scroll the page past the graph.
- **R1.24:** read the strings at the foot of `SECOND-ORDER.md` and the entries in `GLOSSARY.md`.
- **R1.25:** work the answer table at `PLAN.md:73` by hand and compare.

## Catalog entry, pending

Not submitted: the person has not said whether it may be listed. Draft: "Derivatives, one step at a time. Finds the derivative of a typed function, one explained step at a time, with a graph of what the answer means. Built from the Builder template; sister project of Linear equation. Status: live. Link: https://elireed2.github.io/derivate-solver/." The person supplies the name to credit.

## Mistakes so far

- Four tests checked less than their names said (R1.20). Each has a break now.
- A graph was flattened by a spike in the curve (R1.19).

## What passed

2026-12-23, nothing committed: `./scripts/check.sh` printed `BUILDER CHECK PASSED`, with the browser check in Chromium, Firefox, WebKit and WebKit as an iPhone. `./scripts/count-tests.sh` printed 127 passed, 0 failed, 0 ignored. `python3 scripts/break_tests.py` printed 97 of 97 breaks caught.

2026-12-24, after T1, nothing committed: the same check passed in the same four browsers; 134 tests passed, 0 failed, 0 ignored; 104 of 104 breaks caught.

2026-12-24, commit 144a989: `./scripts/check.sh` passed before publishing, and the browser check passed on the live address in the same four browsers.

## Cost

From `tools/tokens.py`, 2026-12-23: 68 calls, 3 compactions, peak context 267k tokens, mean 171k, 10.7M tokens re-read.

## The next action

The person opens the live page and tries it.
