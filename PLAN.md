# Plan

Stage 2, written by the agent from `BRIEF.md`. `B2 Require step-by-step justification`.

A student types a function. The core draws its curve, finds the derivative as a list of exact steps, and turns each step into words and placed symbols. The page and the Manim videos both play those steps. Every rule below is in `crates/core`; the two exceptions I propose are questions DE-Q14 and DE-Q15. Test names are the ones I intend to write.

## Decisions, in build order

| # | Decision | Reason | Test that shows it holds |
| --- | --- | --- | --- |
| 1 | Words first: the brief's terms, plus every other calculus word a caption uses, go in `GLOSSARY.md`; captions, reasons and messages go in `data/strings.json`, drafted for you to edit. | A caption may use a term only once it is defined (rule 11). | The existing `copy.rs` tests; new `every_calculus_word_in_a_caption_has_an_entry` |
| 2 | `fraction.rs`: exact fractions on 64-bit integers, ported from Linear equation. An overflow is a refusal, never a wrapped number. | Every algebra step is exact (DE-1). | `six_over_four_is_three_over_two`, `an_overflow_is_refused` |
| 3 | `expr.rs`: a function is a tree of numbers, x, sums, products, quotients, powers, `sin`, `cos`, `tan`, `ln`, `e^(...)`, and "derivative still to do". Every node has an id. | Linear equation's row of terms cannot hold a power inside a sine. The ids are what later let a symbol glide. | `a_tree_prints_as_it_was_typed` |
| 4 | `parse.rs`: read the typed function. Spaces are optional, `2x` is a product, `-x^2` is -(x^2), and phone dashes and a capital X are accepted. Ambiguous typing follows DE-Q6. | A misread function gives a right answer to the wrong problem. | One test per form; `minus_x_squared_is_negative_at_two`; `one_over_2x_asks_for_parentheses` |
| 5 | Refusals: *can't read this*, with the place marked; *not supported yet*, naming the part (`x^x`, `y`, a decimal, `2^x`, `sin^(-1)`); and *has no value* for `1/0` or `ln(-1)`. Limits follow DE-Q8. | The brief gives the first two. The third is mine: neither of yours is true of `1/0` (R1.10). | `x_to_the_x_is_not_supported_yet`, `x_squared_plus_y_is_not_supported_yet`, `three_x_plus_star_two_cannot_be_read`, `odd_input_never_crashes` |
| 6 | `num.rs`: approximate numbers built from integers (a 62-bit value and an exponent), with `sqrt`, `exp`, `ln`, `sin` and `cos`. `eval.rs` finds a tree's value at x, or says it has none. | The core may hold no floats (D2), and a new crate needs your word. Builder's own fixed-point file is accurate to about 0.002, too coarse here (R1.9). | `known_values_match_a_printed_table` (e, ln 2, sin 1, cos 1, sqrt 2 to 12 digits); `ln_of_zero_has_no_value`; `no_step_holds_an_approximate_number` |
| 7 | `rules.rs`: look at the outermost operation, name the structure, choose the rule. In order: constant; constant multiple; sum; a number over a function (DE-Q5); quotient; product, split as first factor times the rest; power; chain; known derivative. The function is solved as typed, with only `sqrt` and `1/...` rewritten as powers first. | The same kind of problem always follows the same method. A constant multiple comes before a product, so 5x^2 does not need the product rule. | `the_rule_for_each_structure`: your table's "Main rules" column, case by case |
| 8 | `steps.rs`: each smaller derivative is its own step, outside before inside, first factor before second. The derivative of ax + b is one step, with its parts in the smaller steps. | This gives your five steps for (3x + 1)^2, where "the derivative of 3x + 1 is 3" is a single step. | `three_x_plus_one_squared_has_your_five_steps`; `x_squared_sin_x_does_the_first_factor_first` |
| 9 | `simplify.rs`: one named algebra move at a time: multiply numbers, combine like terms, cancel, factor or multiply out (DE-Q4), the trig fact (DE-Q7), and back to `sqrt` or a fraction. It never turns sqrt(x^2) into x. | "Show me the smaller steps" is this list of moves, so nothing is skipped. The last rule avoids a wrong answer for negative x (R1.11). | `the_answer_table_in_your_exact_form` (all 14 derivatives); `every_step_keeps_the_value`; `sqrt_of_x_squared_is_not_x` |
| 10 | `check.rs`: at a chosen x, compare the answer with the slope measured between two very close points on the curve. If they disagree, show no answer and say so. | A wrong answer is worse than no answer. The measured slope uses the typed function alone, so it does not repeat a mistake in the rules. | `the_check_for_three_x_plus_one_squared_is_24_at_1`; `an_answer_that_fails_the_check_is_not_shown` |
| 11 | `story.rs`: each step gets its caption, its "Why?" and its smaller steps, plus the action that opens or closes a layer. | All three layers come from the step itself, so they cannot disagree with the math. | `every_step_has_a_caption_and_a_why`; `every_step_with_algebra_has_smaller_steps`; `only_the_caption_is_open_at_the_start` |
| 12 | `frames.rs`: turn steps into symbols. Each symbol keeps its id and text; an arriving one names its source, a leaving one names what it joins or cancels with. | This is what makes the 2 and the 3 merge into the 6 while (3x + 1) stays whole. The idea is Linear equation's; the code is new (R1.8). | `the_2_and_the_3_merge_into_the_6`; `a_symbol_keeps_its_text_for_life`; `no_symbol_vanishes_without_a_place` |
| 13 | `layout.rs`: place symbols in two dimensions: raised exponents, stacked fractions, roots, parentheses that grow, and line breaks (DE-Q8). The arrive-and-leave code is ported from Linear equation. One stage size per solution. | A stage that resizes mid-solution makes everything jump. | `no_symbols_overlap_in_any_frame`; `every_frame_fits_its_stage`; `an_exponent_sits_above_its_base`; `a_long_step_breaks_before_a_sign` |
| 14 | `curve.rs`: the points of both curves for the current view, as ready-made paths. Gaps are found by working out the range of values between neighbouring points, not by looking for big jumps. The derivative is drawn only where the function exists. A single missing point is an open circle. | A steep curve and a gap can look the same from points alone. The derivative of ln(x) is 1/x, which also has values left of zero, where ln(x) has none (R1.7). | `one_over_x_has_two_pieces`; `tan_breaks_at_each_quarter_turn`; `ln_has_no_derivative_curve_left_of_zero`; `a_steep_curve_is_not_broken` |
| 15 | `graph.rs`: the point, its tangent line, the part of the derivative traced so far, zoom, pan and reset, and the graph in words. Where there is no slope, as for `sqrt(x)` at 0, it says so and draws no tangent. | The core decides where the point is; the page sends only raw pixels (DE-Q15). | `the_tangent_slope_is_the_height_of_the_lower_point` over every supported case; `sqrt_x_has_no_slope_at_zero`; `tracing_keeps_what_the_point_has_passed` |
| 16 | `api.rs`: `start` and `act`, as in the template, with actions for typing, solving, stepping, layers, the point, the view, speed and theme. While the student types, an unfinished function keeps the last good graph; messages wait for Solve. A point move returns only what moved. | One door, and no change to the shim. Dragging sends many calls, so each must be small. | `a_half_typed_function_keeps_the_last_graph`; `back_returns_the_step_before`; `play_stops_at_the_last_step`; `moving_the_point_sends_no_curve` |
| 17 | The page's algebra stage, controls, caption, layers and list of steps, following Linear equation's page and styles. | You named it as the model. Its motion code already glides, merges and cancels symbols. | Browser: `interactions.py` samples each move at ten moments and checks that no lasting symbol vanishes or jumps |
| 18 | The page's two graphs, drawn from the core's paths, with the draggable point. | It comes after the stage because it shares the theme and controls. | Browser: drag, touch and arrow keys each move the point, and the text version changes with it |
| 19 | Access: Tab order, focus rings, announced captions, touch sizes, reduced motion, light and dark, no sideways scroll at phone width. | These are Done means items. A pass over the whole page catches what each part misses. | Browser, in three engines and the iPhone profile: one whole solution by keyboard and one by touch; no running transition under reduced motion |
| 20 | Copy `kits/manim` without its samples. A small export program writes the core's frames to files, and one Manim scene plays them. Render the three videos (DE-Q12). | One source for the page and the videos. They come last, so a rendering problem delays nothing else. | `exported_scenes_match_the_core`; the kit's own tests; the final-frame check from Linear equation; each player reaches its last step in light and dark |
| 21 | Finish: a planted break for every new test, README, licences, a draft catalog entry, the full check and the handoff. Nothing is committed or deployed. | Rules 6, 9 and 10. Publishing stays yours. | `scripts/break_tests.py` catches every break; `./scripts/check.sh` passes |

Decisions 1 to 11 give correct steps in words, which I can test before anything moves. 12 to 19 make the page. 20 adds the videos.

## The steps of the three worked examples

Captions are drafts for you to edit. ′ means "derivative still to do" (DE-Q3).

**(3x + 1)^2**

| Step | On the stage | Caption |
| --- | --- | --- |
| start | f(x) = (3x + 1)^2 | Find the derivative of (3x + 1)^2. |
| 1 | the outside turns yellow, then the inside | One function is inside another. The outside is "something squared" and the inside is 3x + 1. |
| 2 | 2(3x + 1) · (3x + 1)′ | Outside first: the derivative of something squared is 2 times that something. |
| 3 | 2(3x + 1) · 3 | Then the inside: the derivative of 3x + 1 is 3. |
| 4 | 6(3x + 1), in a green box; the 2 and 3 merge | Multiply them: 2(3x + 1) · 3 = 6(3x + 1). |
| 5 | the answer stays; the graph shows both rates | Why multiply? The inside changes 3 times as fast as x, so the whole function changes 3 times as fast too. (DE-Q2) |
| 6 | the point sits at x = 1 | At x = 1 the answer gives 24, and the curve's measured slope is about 24. This supports the answer but does not prove it. |

**x^2 sin(x)**

| Step | On the stage | Caption |
| --- | --- | --- |
| 1 | x^2 and sin(x) turn yellow in turn | Two functions are multiplied: x^2 and sin(x). |
| 2 | (x^2)′ sin(x) + x^2 (sin(x))′ | Use the product rule: change one factor at a time and add the results. |
| 3 | 2x sin(x) + x^2 (sin(x))′ | The derivative of x^2 is 2x. |
| 4 | 2x sin(x) + x^2 cos(x), boxed | The derivative of sin(x) is cos(x). |
| 5 | the point sits at x = 1 | At x = 1 the answer gives about 2.223, and so does the measured slope. |

**x/(x + 1)**

| Step | On the stage | Caption |
| --- | --- | --- |
| 1 | the top turns yellow, then the bottom | One function is divided by another. |
| 2 | ((x)′(x + 1) - x(x + 1)′)/(x + 1)^2 | Use the quotient rule. |
| 3 | the first mark becomes 1 | The derivative of x is 1. |
| 4 | the second mark becomes 1 | The derivative of x + 1 is 1. |
| 5 | (x + 1 - x)/(x + 1)^2 | Multiply out the top. |
| 6 | 1/(x + 1)^2, boxed; x and -x turn red and leave | x and -x cancel, which leaves 1. |
| 7 | the point sits at x = 1 | At x = 1 the answer gives 1/4, and the measured slope is about 0.25. |

## Your answer table, worked by hand

I worked each row by hand, then compared it with a measured slope at four x values. All 14 hold. Please still work them yourself: these become the tests.

| Typed | Before simplifying | Derivative |
| --- | --- | --- |
| `5` | a flat line has slope 0 | 0 |
| `x^2` | 2 · x^(2-1) | 2x |
| `4x^3 - 2x^2 + 7x - 5` | 4·3x^2 - 2·2x + 7 - 0 | 12x^2 - 4x + 7 |
| `1/x` | x^(-1) → -1 · x^(-2) | -1/x^2 |
| `sqrt(x)` | x^(1/2) → (1/2) · x^(-1/2) | 1/(2 sqrt(x)) |
| `(3x + 1)^2` | 2(3x + 1) · 3 | 6(3x + 1) |
| `sin(x^2)` | cos(x^2) · 2x | 2x cos(x^2) |
| `e^(3x)` | e^(3x) · 3 | 3e^(3x) |
| `ln(x^2 + 1)` | 1/(x^2 + 1) · 2x | 2x/(x^2 + 1) |
| `x^2 sin(x)` | (2x) sin(x) + x^2 (cos(x)) | 2x sin(x) + x^2 cos(x) |
| `x/(x + 1)` | (1·(x + 1) - x·1)/(x + 1)^2 | 1/(x + 1)^2 |
| `tan(x)` | (cos(x)^2 + sin(x)^2)/cos(x)^2 | 1/cos(x)^2 |
| `x e^(2x)` | 1·e^(2x) + x·2e^(2x) | (2x + 1)e^(2x) |
| `sin(e^(3x))` | cos(e^(3x)) · e^(3x) · 3 | 3e^(3x) cos(e^(3x)) |

`x^x` and `x^2 + y` give "not supported yet". `3x + * 2` gives "can't read this".

## Decided where the brief is silent

Say so if any of these is wrong.

- The page opens with (3x + 1)^2 typed in and drawn, not yet solved.
- `sin`, `cos`, `tan`, `ln` and `sqrt` need parentheses. `sin x` gets a hint that shows `sin(x)`.
- An odd root of a negative number is real, so x^(1/3) is drawn left of zero.
- Exact constants such as ln(2) and e^2 stay as written. `pi` is not supported yet.
- Zoom, pan and reset are buttons, and dragging the background pans. There is no pinch or scroll-wheel zoom, because it would fight with scrolling the page.
- The stage is black in light mode too, for the page and the videos.
- Lettering is JetBrains Mono, as in Linear equation.

## Room for versions 2 and 3

Nothing is built for them now. Integrals can reuse the tree, parser, simplifier, layout, stage and curves, and need their own `rules.rs` and `steps.rs`, a shaded area, and the "no ordinary formula" message. Differential equations also need a second variable in the parser and in `eval.rs`, and a field of arrows. For that reason the rules for derivatives sit in their own two files, and nothing else names a derivative rule.

## Rules that may belong in the page or the shim

You asked for these as questions. For the page there are two: DE-Q14 (motion, the timer, key focus, the video player's step) and DE-Q15 (following a drag). Each needs something only a browser has. I found none for the shim.

## Open questions for the person

The same fifteen are answer chips in the journal: open `../differential-equation-journal/index.html`, choose, press "Copy answers" and paste the line here. "Go with the defaults" is also an answer.

1. **DE-Q1. Are the brief's [check] lines settled?** BRIEF.md marks 13 lines as Claude's choices that you have not confirmed. Three of them have their own question here: colours (DE-Q11), the videos (DE-Q12) and the name (DE-Q13).
   - A (default): Yes, as written. I build on them and remove the marks. You still work the answer table by hand.
   - B: No. You edit BRIEF.md first, and I update the plan to match.
   - Waits on this: the parser, the check step, the layers and the graph controls.

2. **DE-Q2. Is "Why multiply?" its own step for (3x + 1)^2?** The example lists it as step 5, and Done means asks for those five steps. The brief also makes "Why?" a closed layer, and makes the graph check the last step.
   - A (default): Yes. It is step 5, shown on the graph, and the graph check follows as step 6. Other chain rule problems get the same step.
   - B: No. It is the "Why?" under step 4, and the graph check is step 5.
   - Waits on this: the step list and the first video.

3. **DE-Q3. How is a derivative that is not worked out yet written on the stage?** After "outside first", the stage has to show that the inside is still to do. 2(3x + 1) alone would be a wrong line.
   - A (default): With a prime mark: 2(3x + 1) · (3x + 1)′. It is short, so it fits a phone. The glossary explains the mark.
   - B: With d/dx: 2(3x + 1) · d/dx(3x + 1). Many courses write it this way, but it is wider and looks like a fraction.
   - Waits on this: the layout and the captions.

4. **DE-Q4. When does the tool factor an answer or multiply it out?** Your table factors (2x + 1)e^(2x) but leaves 2x sin(x) + x^2 cos(x), which shares an x. One rule has to give both.
   - A (default): Take out a shared e^(...) or a shared bracket, never a lone x or number. Multiply out only the top of a quotient, and only when it holds just powers of x. This gives every form in your table.
   - B: Take out everything shared. The x^2 sin(x) row becomes x(2 sin(x) + x cos(x)).
   - C: Never factor. The x e^(2x) row becomes e^(2x) + 2x e^(2x).
   - Waits on this: the simplifying moves.

5. **DE-Q5. Which rule is used for a number over a function, such as 1/(x^2 + 1)?** Both the quotient rule and the chain rule work. Your table uses the power rule for 1/x.
   - A (default): Rewrite it as a power, (x^2 + 1)^(-1), then use the chain rule. This matches 1/x.
   - B: Use the quotient rule, except for a number over a plain power of x.
   - Waits on this: the choice of rule.

6. **DE-Q6. What happens to typing that can mean two things, such as 1/2x or e^3x?** Read strictly, e^3x is e^3 times x. Most students mean e^(3x). A wrong guess gives a right answer to the wrong problem.
   - A (default): Ask for parentheses and show both readings: (1/2)x or 1/(2x). This adds a message to your list.
   - B: Read it strictly, and rely on the typeset function on the stage to show the reading.
   - Waits on this: the parser and its messages.

7. **DE-Q7. May the tool use sin^2 + cos^2 = 1?** Typing sin(x)/cos(x) gives (cos(x)^2 + sin(x)^2)/cos(x)^2. Without this fact the answer does not look like the one for tan(x).
   - A (default): Yes, as its own step with its own "Why?". It is the only trig identity the tool uses.
   - B: No. The longer form is the answer.
   - Waits on this: one simplifying move.

8. **DE-Q8. What are the limits?** Higher-level problems get long, and a phone is narrow. A step can be much longer than what was typed.
   - A (default): Up to 40 characters, numbers to 999, powers from -20 to 20, roots up to the 9th. A long step breaks before +, − or · onto at most three lines. Anything longer is refused by name.
   - B: The same, with one line only. The lettering is larger and the motion plainer, but many course problems are refused.
   - Waits on this: the parser, the layout and the phone check.

9. **DE-Q9. What does the lower graph show before the point has moved?** The brief says the derivative is drawn below the function, and also that moving the point traces it out.
   - A (default): The whole derivative, faint, from the start. The part the point has passed over turns bright.
   - B: Only empty axes. The curve appears where the point has been.
   - Waits on this: the graph page.

10. **DE-Q10. Where do the smaller steps appear?** "Show me the smaller steps" could be a list to read, or extra moves on the stage.
   - A (default): As a list of lines under the caption. The stage makes one move for the step.
   - B: On the stage. Opening them makes Next play each one, which adds many more moves to animate and test.
   - Waits on this: the layers and the frame list.

11. **DE-Q11. What do the graph's colours mean?** Each stage colour has one meaning, and the graph needs colours too.
   - A (default): The brief's four meanings, extended to the graph. Function: white, solid. Derivative: green, dashed, because it is the final answer. Tangent line and slope: blue, a value just worked out.
   - B: Two new colours for the curves, outside the four meanings.
   - Waits on this: the graph page and the theme.

12. **DE-Q12. What do the three videos show?** The brief says they are made from the solver's steps and does not mention the graph.
   - A (default): The algebra stage for (3x + 1)^2, x^2 sin(x) and x/(x + 1).
   - B: The algebra with the moving tangent line below it. This needs a second Manim scene.
   - Waits on this: the videos only; the solver does not wait.

13. **DE-Q13. What name do students see?** "Differential equation" describes version 3. The folder name can stay as it is.
   - A (default): Derivatives, one step at a time.
   - B: A name you write in the note.
   - Waits on this: the page title and the README.

14. **DE-Q14. May the page own the same four things it owns in Linear equation?** Proposed for the page: (1) the easing and in-between motion, and noticing reduced motion; (2) waiting out Play all's timer; (3) whether an arrow key moves the text cursor, the step or the graph point; (4) the video player's step number. Only a browser can draw in-between frames, wait, or know which box has focus, and the player is the kit's own. The core still sets every place, duration and result.
   - A (default): Yes, all four, as you accepted for Linear equation.
   - B: No. Say which in the note. Without (2) there is no Play all.
   - Waits on this: how the page moves, plays and uses the keyboard.

15. **DE-Q15. May the page own the start and end of a drag on the graph?** Proposed for the page: following one finger or mouse until it lifts, and sending at most one position per screen refresh. Only the browser sees the pointer. The page sends raw pixels and the graph's size; the core turns them into x.
   - A (default): Yes.
   - B: No dragging. The point moves by buttons and arrow keys, which departs from the brief.
   - Waits on this: moving the point and panning.

## Status

- [x] Answered by the person on: 2026-12-23. DE-Q1 to DE-Q15 all A, the defaults. 
