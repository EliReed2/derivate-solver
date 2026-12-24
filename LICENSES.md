# Licences

Every file in this repository that is not code written for it: its source, its author, its terms. The code is under the repository's licence.

## Assets

| Path | Source | Terms |
| --- | --- | --- |
| `deck/fonts/PublicSans-wght.ttf` | Public Sans, variable weight, from google/fonts `ofl/publicsans/PublicSans[wght].ttf`; see `deck/fonts/SHA256SUMS` | Copyright 2015 The Public Sans Project Authors. SIL Open Font License 1.1, `deck/fonts/PublicSans-OFL.txt` |
| `deck/fonts/JetBrainsMono-wght.ttf` | JetBrains Mono, variable weight, from google/fonts `ofl/jetbrainsmono/JetBrainsMono[wght].ttf`; see `deck/fonts/SHA256SUMS` | Copyright 2020 The JetBrains Mono Project Authors. SIL Open Font License 1.1, `deck/fonts/JetBrainsMono-OFL.txt` |
| `deck/media/` | rendered by Manim Community 0.22.1 from `deck/scenes/` and `animations/solution.py` | this repository's licence; the lettering is JetBrains Mono, under the OFL |

## Vendored code

| Path | Project and version | Author | Licence | Checksum |
| --- | --- | --- | --- | --- |

## Code taken from other repositories

| From | What | Licence |
| --- | --- | --- |
| Linear equation (the sister project, same author) | `animations/solution.py`, `crates/export/`, `tests/manim/ink_check.py`, the video tests' settings, and parts of `web/app.js` | this repository's licence |
| Builder's Manim kit (`kits/manim`, github.com/sgilson7/builder-setting) | `tools/manim/`, `deck/manim/`, `data/manim/`, `tests/manim/test_manim.py`, `tests/manim/sample-flow.json`, `scripts/setup-manim.sh`, `requirements-manim.txt` | Builder's licence |

A file with no licence, a likeness, a recording or any third-party picture is a worklist row in `SECOND-ORDER.md` for the person to decide, and stays out of git until they do.

Tools used to make the videos and not shipped: Manim Community (MIT), ManimPango (MIT), pycairo (LGPL-2.1-only or MPL-1.1), PyAV (BSD-3-Clause), FFmpeg (LGPL/GPL).
