# Measurements

Stage 4, recorded by the agent before building and again at handoff. `B2 Require step-by-step justification`.

The state measured rather than recalled, so later changes can be compared with it. A probe prints numbers and asserts loose bounds at most; record its output here with the command that produced it.

| What | Command | Result | When |
| --- | --- | --- | --- |
| Toolchain | `rustc --version; wasm-bindgen --version` | rustc 1.99.0; wasm-bindgen 0.2.127 | 2026-12-23, before building |
| Core tests | `./scripts/count-tests.sh` | 40 passed, 0 failed, 0 ignored | 2026-12-23, before building |
| Full check | `./scripts/check.sh` | steps 1 to 7 passed; stopped at 8, the journal not yet started (R1.3) | 2026-12-23, before building |
| Browser check alone | `tests/browser/check.py`, one engine per process, with Linear equation's Python | passed in Chromium, Firefox and WebKit | 2026-12-23, before building |
| WebAssembly size | printed by `./scripts/build.sh` | 783 KB | 2026-12-23, first version |
| Breaks caught | `python3 scripts/break_tests.py` | 97 of 97, in 76 s | 2026-12-23, first version |
| Core tests, first version | `./scripts/count-tests.sh` | 127 passed, 0 failed, 0 ignored | 2026-12-23 |
| Tests and breaks after T1 | `./scripts/count-tests.sh`; `python3 scripts/break_tests.py` | 134 passed, 0 failed, 0 ignored; 104 of 104 | 2026-12-24 |
| One arrow-key move of the point, page and core together | a timed key press in Chromium on this Mac | 0.86 ms | 2026-12-23 |
| One zoom | the same | 3.25 ms | 2026-12-23 |
| Rendering the three videos | `tools/manim/build.py` | 52 s | 2026-12-23 |
| Full check | `./scripts/check.sh` | BUILDER CHECK PASSED, in 39 s | 2026-12-23 |
| Browser check, four engines side by side | `tests/browser/check.py` | 37 s, passed | 2026-12-23 |

## Not measured

A real phone, tablet or Chromebook; a finger's drag; a screen reader; a projector. The times above are from one fast laptop.
