# Derivatives, one step at a time

Try it: https://elireed2.github.io/derivate-solver/

Type a function of x and step through its derivative. Each step moves the symbols to their new places and says what happened. "Why?" gives the reason, and "Show me the smaller steps" gives the algebra. Beside the steps, two graphs show what the answer means: drag a point along the curve, and the tilt of the line that touches it is the height of the point below. Three short videos show the same steps for three worked examples.

It is made for students in higher-level calculus courses, and it explains each term it uses. It runs in the browser, with no account, no server and no tracking.

## What it reads

x, whole numbers up to 999, +, −, `*`, `/`, parentheses, powers with a constant exponent (`x^2`, `x^(1/2)`), `sqrt`, `sin`, `cos`, `tan`, `ln` and `e^(...)`, in up to 40 characters. Typing that could mean two things, such as `1/2x`, gets a message that shows both. Anything else gets a message with the reason.

Each answer is compared with the slope measured on the curve. If they disagree, no answer is shown.

## Build, test and serve

```bash
./scripts/setup.sh              # once: Playwright and three browsers
cargo test --workspace          # the rules, in seconds
./scripts/build.sh              # the site, into dist/
python3 scripts/serve.py        # http://127.0.0.1:8000/
./scripts/check.sh              # everything, before publishing
python3 scripts/break_tests.py  # each row of tests/breaks.json must make its test fail
```

Needs Rust (pinned in `rust-toolchain.toml`), `wasm-bindgen-cli` 0.2.127 and Python 3. To print one solution in the terminal: `cargo run -q -p tool_core --example show -- "x^2"`.

## The videos

They are rendered from the core's own frames, so render again after changing a rule, a string or `data/stage.json`:

```bash
./scripts/setup-manim.sh                             # once; needs Homebrew pango, cairo and ffmpeg
cargo run -p export                                  # the core's frames, into deck/scenes/
.venv-manim/bin/python tools/manim/build.py          # the clips, into deck/media/
.venv-manim/bin/python tests/manim/ink_check.py      # each final frame against the core
```

## Layout

| Path | Holds |
| --- | --- |
| `crates/core` | every rule: reading a function, the derivative, the algebra, the check, the places of the symbols, the curves, the words |
| `crates/shim` | the two functions the page calls |
| `crates/export` | writes the core's frames for the videos |
| `web/` | the page: it draws what the core returns and moves the symbols |
| `animations/solution.py` | the one Manim scene that draws all three videos |
| `data/` | the text, the stage's sizes and times, the colours |
| `deck/` | the videos, their player and the fonts |
| `tests/` | the browser check, the video checks and one deliberate break per test |

Sources and licences of the fonts and tools are in `LICENSES.md`.

## Credit

Built with [Builder](https://github.com/sgilson7/builder-setting).
