# Second-order notebook

Stage 6, kept by the agent as the work happens, not afterwards. `B3 Build in self-questioning`.

The code and tests are the work; this file is the record about the work. It is where a decision the agent made alone, an assumption that turned out wrong, or something only the person can do becomes visible to the person. With the plan approved in advance, it is the main place those decisions surface before the person uses the tool. [`docs/procedure.md`](https://github.com/sgilson7/builder-setting/blob/main/docs/procedure.md#the-second-order-notebook) says why.

One row per assumption, surprise or open item. **Kind** is *divergence* (what was assumed, what turned out to be true, what changed), *finding*, or *worklist* (the person's to do). Number rows by round (R1.1, R1.2, then R2.1 after the first triage) so a later round does not renumber an earlier one. **Rule** is the rule the row produced for later sessions, and where it now lives (`CLAUDE.md`, a test, `tests/breaks.json`), or blank. **Status** is *done*, *open*, or *person*; every *person* row is named in `HANDOFF.md`. `scripts/notebook_check.py` checks the form of each row and that the notebook is not empty once `PLAN.md` holds a decision, not what the rows say.

| # | Kind | Assumed or found | What is true | What changed | Rule | Status |
| --- | --- | --- | --- | --- | --- | --- |
| R1.1 | finding | Builder's tools run from this folder | They need `BUILDER_HOME=~/builder-setting` | Set for every run | `STATE.md` | done |
| R1.2 | finding | The kit matcher reads the whole description | It reads only lines starting with `>`; the full description is not quoted, so it proposes manim alone | Matched on a scratch copy with it quoted; all four proposals are in the Kits table. `BRIEF.md` is unchanged |  | done |
| R1.3 | finding | `check.sh` passes on an untouched copy | It stopped at step 8 because the journal did not exist. Playwright is not installed here | Ran the browser check alone with Linear equation's Python: passed in three engines. `scripts/setup.sh` has since been run here | `MEASUREMENTS.md` | done |
| R1.4 | worklist | Rule 15 commits the journal after each change | The brief says no commit until the person says so. `new_journal.py` made one commit of the empty template by itself | Later journal changes are not committed | DE-7 in the journal | person |
| R1.5 | finding | The answer table follows one habit for factoring | `x e^(2x)` is factored and `x^2 sin(x)` is not, though its terms share an x | One rule that gives both is proposed | DE-Q4 | done |
| R1.6 | finding | The example's five steps fit the method | Step 5, "Why multiply?", is also a closed layer, and the method ends with a graph check | Planned as step 5, with the check as step 6 | DE-Q2 | done |
| R1.7 | finding | The derivative's formula can be drawn as it is | 1/x has values left of zero, where ln(x) has none | The derivative is drawn only where the function exists | PLAN.md decision 14 | done |
| R1.8 | divergence | Rule 20: port code a digest names | Linear equation's `frames.rs` and `place` draw one flat row of terms; powers, roots and nested fractions do not fit | Those are written afresh. Fractions, `scene`, the page's stage, the motion and the Manim scene are ported | PLAN.md decisions 12 and 13 | done |
| R1.9 | divergence | D2 points to `fx.rs` for maths without floats | Its sine is within about 0.002 and its values stop at 32,767; a slope check needs more | A new `num.rs`, built from integers. D2 is unchanged | PLAN.md decision 6 | done |
| R1.10 | worklist | Assumed: a third message, "has no value" | The brief allows two messages, and neither is true of 1/0 or ln(-1) | Planned | PLAN.md decision 5 | done |
| R1.11 | finding | A square root undoes a square | sqrt(x^2) is -x when x is negative | The simplifier never shortens it | PLAN.md decision 9 | done |
| R1.12 | divergence | The plan: no change to the shim | The stage's sizes live in `data/stage.json`, and the core reads no files | `start` takes a third argument, the text of that file. The shim still only forwards it |  | done |
| R1.13 | divergence | The plan: `frames.rs` places the frames and `layout.rs` the symbols | One needs the other's places at each step | Both are in `layout.rs`; there is no `frames.rs` |  | done |
| R1.14 | finding | DE-Q4's factoring rule always ends in the shortest form | It leaves `(x + 1)(x + 2)^2(2(x + 2) + 3(x + 1))` as it is, and `sin(x) cos(x) e^x` ends with a sum inside parentheses. Both are correct, but longer than a textbook's answer | Nothing; the person decides whether they read well enough | `HANDOFF.md` | person |
| R1.15 | finding | Terms combine as soon as they can | In `sqrt((x + 1)/(x - 1))` the top `x − 1 − x − 1` waits several steps, because powers are rewritten first | Nothing; each step is still correct |  | open |
| R1.16 | divergence | A constant times a power is two rules | `5x^2` takes one step, as a term, with both rules in the smaller steps | `Rule::Term` | `crates/core/tests/derive.rs` | done |
| R1.17 | divergence | Solve shows the function first, then step 1 | The function is already on the stage, so a press that changed nothing would look broken | Solve goes straight to step 1 | `crates/core/tests/door.rs` | done |
| R1.18 | finding | Where a derivative's formula has no value, the curve has no slope | sqrt(x^4) is flat at 0, yet its formula has no value there | A message of its own: the formula has no value at this x | `crates/core/tests/graph.rs` | done |
| R1.19 | finding | Leaving off a twentieth of the heights at each end is enough to size a graph | The slope of `x/(x + 1)` passes 100 near −1 and flattened everything else | A sixth is left off, unless the curve stays near those heights all the way across, as sin does | `tests/breaks.json` | done |
| R1.20 | finding | A test that passes covers its behaviour | Breaking the code showed four tests that did not: the lower marker's height, a gentle tangent line, moving a zoomed view, and a start where there is a value but no slope | Each test now checks it | `tests/breaks.json` | done |
| R1.21 | divergence | Builder's `break_tests.py` edits the files here, one break at a time | A stop in the middle could leave a break in the code, and 97 breaks one by one take several minutes. It also counted code that did not compile as caught | The breaks run in private copies, several at once, and count only when the named test ran and failed | `scripts/break_tests.py` | done |
| R1.22 | divergence | Builder's scripts fit a project with videos | They copy no `deck/` folder and serve no byte ranges, which video needs | `build.sh`, `check.sh`, `quick_check.py` and `check.py` follow Linear equation's versions. The browser check also runs its engines side by side and adds the iPhone profile |  | done |
| R1.23 | worklist | The browser check covers touch | It taps through a whole solution in an iPhone profile, but the drag it makes is a mouse's | A person drags the point with a finger on a real phone, and scrolls the page past the graph | `HANDOFF.md` | person |
| R1.24 | worklist | Every string is the agent's | The list below and the entries in `GLOSSARY.md` have been read by no one else | The person reads them | `HANDOFF.md` | person |
| R1.25 | worklist | The expected answers were worked out by the agent | The brief says the person works the answer table by hand | The person checks the table at `PLAN.md:73` | `HANDOFF.md` | person |
| R1.26 | divergence | D15: the page shows glossary definitions | The person asked for the word list to go (T1), and it was the only place that showed them | `GLOSSARY.md` stays, and tests hold the captions to it | `BUILDER-SPEC.md`, table of changes; `check_glossary` in `api.rs` | done |
| R1.27 | divergence | DE-Q14: the page owns five things and no more | The browser remembers which rule boxes are open, as it does for the text under each video. No rule of the tool depends on it | A plain `details` element, with no code to open it | `note` in `web/app.js` | done |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read.

| Key | String |
| --- | --- |
| `title` | Derivatives, one step at a time |
| `intro` | Type a function of x. Its curve appears below. Press Solve to find its derivative one step at a time. |
| `text.input_label` | Function of x |
| `text.input_help` | Try x^2 sin(x), sqrt(x) or ln(x^2 + 1). Type x^2 for x to the power 2. |
| `text.solve` | Solve |
| `text.stage_label` | The solution, step by step |
| `text.controls_label` | Move through the steps |
| `text.back` | Back |
| `text.next` | Next |
| `text.replay` | Replay step |
| `text.play` | Play all |
| `text.pause` | Pause |
| `text.count_start` | Start |
| `text.count` | Step {n} of {of} |
| `text.why_layer` | Why? |
| `text.small_layer` | Show me the smaller steps |
| `text.steps_heading` | The whole solution |
| `text.speed_label` | Speed |
| `text.slow` | Slow |
| `text.normal` | Normal |
| `text.theme_label` | Colours |
| `text.theme_device` | Match device |
| `text.theme_light` | Light |
| `text.theme_dark` | Dark |
| `text.graph_heading` | What the answer means |
| `text.graph_intro` | Drag the point along the curve, or press the left and right arrow keys. The tilt of the line that touches the curve is the height of the lower point. |
| `text.graph_label` | Graph of the function, with a point to move |
| `text.lower_label` | Graph of the derivative |
| `text.function_name` | f(x) |
| `text.derivative_name` | f′(x) |
| `text.zoom_in` | Zoom in |
| `text.zoom_out` | Zoom out |
| `text.pan_left` | Move left |
| `text.pan_right` | Move right |
| `text.pan_up` | Move up |
| `text.pan_down` | Move down |
| `text.reset` | Reset view |
| `text.view_label` | Change the view |
| `text.point_left` | Point left |
| `text.point_right` | Point right |
| `text.point_words` | At x = {x}, the function is {value} and the slope is {slope}. |
| `text.point_no_slope` | At x = {x}, the function is {value}. The curve has no slope here, so there is no tangent line. |
| `text.point_no_formula` | At x = {x}, the function is {value}. The derivative’s formula has no value at this x, so no tangent line is drawn. |
| `text.point_value` | At x = {x}, the function is {value}. |
| `text.point_no_value` | At x = {x}, the function has no value, so there is no point on the curve. |
| `text.notes_heading` | Supplement: the derivative rules |
| `text.notes_intro` | These are the rules the steps use. In the formulas, f and g are functions of x, c and n are constants, and ′ means “the derivative of”. |
| `text.note_why` | Why it works: |
| `text.note_mistake` | Common mistake: |
| `text.note_example` | Example |
| `text.note_examples` | Examples |
| `text.videos_heading` | Three worked examples |
| `text.videos_intro` | Each video plays the same steps as the solver. |
| `text.video_summary` | The derivative of {function}, worked out one step at a time. |
| `text.player_play` | Play |
| `text.player_pause` | Pause |
| `text.player_back` | Back |
| `text.player_back_name` | Previous step |
| `text.player_next` | Next |
| `text.player_next_name` | Next step |
| `text.player_restart` | Restart |
| `text.player_count` | Step {n} of {of} |
| `text.player_every_step` | Every step as text |
| `text.player_failed` | This video could not load. |
| `captions.start.say` | Find the derivative of {of}. |
| `captions.start.why` | The derivative is a new function. At each x, it gives the slope of this curve, which is how steep the curve is there. |
| `captions.rewrite.say` | Write it as a power: {before} = {after}. |
| `captions.rewrite.why` | A square root is the same as the exponent 1/2. Dividing by something is the same as the exponent −1 on it. Written as a power, it fits the power rule. |
| `captions.rewrite_plain.say` | Shorten the power: {before} = {after}. |
| `captions.rewrite_plain.why` | The exponent 1 changes nothing, and the exponent 0 gives 1. |
| `captions.spot_constant.say` | {of} is a constant: there is no x in it. |
| `captions.spot_constant.why` | When x changes, a constant stays the same. Its graph is a flat line. |
| `captions.spot_line.say` | This is a straight line: {of}. |
| `captions.spot_line.why` | Each time x goes up by 1, the function changes by the same amount. |
| `captions.spot_term.say` | The number {number} multiplies {rest}. |
| `captions.spot_term.why` | The number is a constant. It stretches the curve by the same amount at each x, so it can stay in front while we work on {rest}. |
| `captions.spot_multiple.say` | The constant {number} multiplies {rest}. |
| `captions.spot_multiple.why` | A constant stretches the curve by the same amount at each x. It can stay in front while we work on {rest}. |
| `captions.spot_divided.say` | A function is divided by the constant {number}. |
| `captions.spot_divided.why` | Dividing by a constant shrinks the curve by the same amount at each x. It can stay where it is while we work on the top. |
| `captions.spot_sum.say` | This is a sum with {count} parts. |
| `captions.spot_sum.why` | Parts joined by + or − can be handled one at a time, because their changes add up. |
| `captions.spot_quotient.say` | One function is divided by another: {top} over {bottom}. |
| `captions.spot_quotient.why` | This is a quotient. The top and the bottom both change when x changes, and the quotient rule handles both. |
| `captions.spot_product.say` | Two functions are multiplied: {first} and {second}. |
| `captions.spot_product.why` | This is a product. Both factors change when x changes, and the product rule handles both. |
| `captions.spot_power.say` | This is a power of x. The exponent is {power}. |
| `captions.spot_power.why` | x is raised to a constant exponent. That is the pattern the power rule needs. |
| `captions.spot_chain.say` | One function is inside another. The outside is “{outside}” and the inside is {inside}. |
| `captions.spot_chain.why` | x goes through the inside first. Then the outside works on the result. The chain rule handles one function inside another. |
| `captions.spot_known.say` | This is {of}, one of the functions with a known derivative. |
| `captions.spot_known.why` | Its derivative has been worked out once and is always the same, so we can use it here. |
| `captions.rule_constant.say` | The derivative of {of} is 0, because a constant does not change. |
| `captions.rule_constant.why` | The derivative says how fast something changes. A constant stays the same for each x, so its slope is 0. |
| `captions.rule_line.say` | The derivative of {of} is {result}. |
| `captions.rule_line.why` | The graph of x goes up 1 for each 1 it goes right, so its slope is 1 at each point. |
| `captions.rule_term.say` | The derivative of {of} is {result}. |
| `captions.rule_term.why` | The number in front stays. The power rule does the rest: the exponent comes down to the front, and the new exponent is 1 less. |
| `captions.rule_term_line.say` | The derivative of {of} is {result}. |
| `captions.rule_term_line.why` | The graph of {of} is a straight line. For each 1 it goes right, it changes by {result}, so its slope is {result}. |
| `captions.rule_linear.say` | The derivative of {of} is {result}. |
| `captions.rule_linear.why` | The graph of {of} is a straight line. For each 1 it goes right, it changes by {result}, so its slope is {result}. |
| `captions.rule_multiple.say` | Keep {number} in front, and find the derivative of {rest}. |
| `captions.rule_multiple.why` | Multiplying a function by a constant multiplies each of its slopes by the same number. |
| `captions.rule_divided.say` | Keep dividing by {number}, and find the derivative of the top. |
| `captions.rule_divided.why` | Dividing a function by a constant divides each of its slopes by the same number. |
| `captions.rule_sum.say` | Find the derivative of each part, and keep the + and − signs. |
| `captions.rule_sum.why` | If one part goes up by 2 while another goes up by 3, their sum goes up by 5. Slopes add in the same way. |
| `captions.rule_quotient.say` | Use the quotient rule: the top’s derivative times the bottom, minus the top times the bottom’s derivative, over the bottom squared. |
| `captions.rule_quotient.why` | When the top grows, the quotient grows, so that part is added. When the bottom grows, the quotient shrinks, so that part is subtracted. Dividing by the bottom squared puts both parts over the same bottom. |
| `captions.rule_product.say` | Use the product rule: change one factor at a time and add the results. |
| `captions.rule_product.why` | Think of a rectangle with sides {first} and {second}. When both sides grow a little, the area gains a strip along each side. Each strip is one side’s change times the other side. |
| `captions.rule_power.say` | Use the power rule: the derivative of {of} is {result}. |
| `captions.rule_power.why` | The exponent comes down to the front, and the new exponent is 1 less. For x^2, think of a square with side x. When x grows a little, the square gains a strip of length x along two sides, which is 2x. |
| `captions.rule_chain.say` | Outside first: the derivative of {outside} is {outside_result}. |
| `captions.rule_chain.why` | Treat the inside, {inside}, as one block. The mark ′ after the parentheses means its derivative is still to do. |
| `captions.rule_known_sin.say` | The derivative of {of} is {result}. |
| `captions.rule_known_sin.why` | At each x, the slope of the sin curve is the height of the cos curve. At x = 0, sin climbs with slope 1, and cos(0) is 1. |
| `captions.rule_known_cos.say` | The derivative of {of} is {result}. |
| `captions.rule_known_cos.why` | At x = 0 the cos curve is at its top, where the slope is 0. Then it goes down while sin goes up, so its slope is −sin(x). |
| `captions.rule_known_tan.say` | The derivative of {of} is {result}. |
| `captions.rule_known_tan.why` | tan(x) is sin(x)/cos(x). The quotient rule and the fact sin(x)^2 + cos(x)^2 = 1 give 1/cos(x)^2. |
| `captions.rule_known_ln.say` | The derivative of {of} is {result}. |
| `captions.rule_known_ln.why` | ln(x) is the power of e that gives x. Its curve gets flatter as x grows: the slope is 1/2 at x = 2 and 1/10 at x = 10. |
| `captions.rule_known_exp.say` | The derivative of {of} is {result}, the same function. |
| `captions.rule_known_exp.why` | The number e is chosen so that this works: at each x, the slope of e^x is the same as its height. |
| `captions.then_inside.say` | Then the inside: the derivative of {of} is {result}. |
| `captions.algebra_shared.say` | Take out the factor that each part shares: {before} = {after}. |
| `captions.algebra_shared.many` | Take out the factor that each part shares. |
| `captions.algebra_shared.why` | 3 · 5 + 4 · 5 is seven 5s, or (3 + 4) · 5. A shared factor can be written once, outside the parentheses. |
| `captions.algebra_cancel.say` | Cancel what the top and the bottom share: {before} = {after}. |
| `captions.algebra_cancel.many` | Cancel what the top and the bottom share. |
| `captions.algebra_cancel.why` | Something divided by itself is 1. A factor that is on the top and on the bottom can leave both. |
| `captions.algebra_multiply_out.say` | Multiply out the top. |
| `captions.algebra_multiply_out.many` | Multiply out the top. |
| `captions.algebra_multiply_out.why` | Each part in one pair of parentheses multiplies each part in the other. With the parentheses gone, parts that match can be combined. |
| `captions.algebra_tidy.say` | Tidy up the zeros, ones and minus signs: {before} = {after}. |
| `captions.algebra_tidy.many` | Tidy up the zeros, ones and minus signs. |
| `captions.algebra_tidy.why` | Adding 0 or multiplying by 1 changes nothing. Two minus signs multiplied together make a plus. |
| `captions.algebra_multiply.say` | Multiply them: {before} = {after}. |
| `captions.algebra_multiply.many` | Multiply the numbers in each part. |
| `captions.algebra_multiply.why` | Factors can be multiplied in any order. So the numbers can be brought together and written first. |
| `captions.algebra_powers.say` | Combine the powers: {before} = {after}. |
| `captions.algebra_powers.many` | Combine the powers. |
| `captions.algebra_powers.why` | x^2 · x^3 is x · x times x · x · x, which is five x’s, or x^5. When the base is the same, the exponents add. |
| `captions.algebra_trig.say` | Use the fact that {before} = {after}. |
| `captions.algebra_trig.many` | Use the fact that sin(x)^2 + cos(x)^2 = 1. |
| `captions.algebra_trig.why` | sin and cos are the two short sides of a right triangle whose long side is 1. By the theorem of Pythagoras, their squares add up to 1 squared, which is 1. |
| `captions.algebra_as_root.say` | Write the power another way: {before} = {after}. |
| `captions.algebra_as_root.many` | Write the powers another way. |
| `captions.algebra_as_root.why` | A minus sign in an exponent means 1 divided by that power. The exponent 1/2 means a square root. |
| `captions.algebra_one_fraction.say` | Write it as one fraction: {before} = {after}. |
| `captions.algebra_one_fraction.many` | Write it as one fraction. |
| `captions.algebra_one_fraction.why` | To multiply fractions, multiply the tops together and multiply the bottoms together. Something with no bottom goes with the tops. |
| `captions.algebra_like_terms.say` | Combine like terms: {before} = {after}. |
| `captions.algebra_like_terms.many` | Combine like terms. |
| `captions.algebra_like_terms.why` | 3x + 2x is three x’s and two more x’s, which makes 5x. Parts can be combined when they differ by their number alone. |
| `captions.terms_cancel.say` | {first} and {second} cancel, which leaves {after}. |
| `captions.terms_cancel.many` | Parts that are opposites cancel. |
| `captions.terms_cancel.why` | Adding something and then taking the same thing away leaves nothing. |
| `captions.why_multiply.say` | Why multiply? The inside, {inside}, changes {rate} times as fast as x, so the whole function changes {rate} times as fast too. |
| `captions.why_multiply.why` | Think of two gears. If the first gear turns the second one 3 times as fast, each push on the first moves the second 3 times as far. The rates multiply. |
| `captions.check_exact.say` | At x = {x} the answer gives {slope}, and the curve’s measured slope is about {measured}. This supports the answer but does not prove it. |
| `captions.check_exact.why` | The slope is measured on the curve itself, between two points very close together. None of the rules above are used, so a mistake in them would show here. |
| `captions.check_about.say` | At x = {x} the answer gives about {slope}, and the curve’s measured slope is about {measured}. This supports the answer but does not prove it. |
| `captions.check_about.why` | The slope is measured on the curve itself, between two points very close together. None of the rules above are used, so a mistake in them would show here. |
| `outside.outside_squared.1` | something squared |
| `outside.outside_squared.2` | 2 times that something |
| `outside.outside_cubed.1` | something cubed |
| `outside.outside_cubed.2` | 3 times that something squared |
| `outside.outside_power.1` | something to the power {power} |
| `outside.outside_power.2` | {power} times that something to the power {less} |
| `outside.outside_exp.1` | e to the power of something |
| `outside.outside_exp.2` | e to the power of that same something |
| `outside.outside_sin.1` | sin of something |
| `outside.outside_sin.2` | cos of that something |
| `outside.outside_cos.1` | cos of something |
| `outside.outside_cos.2` | −sin of that something |
| `outside.outside_tan.1` | tan of something |
| `outside.outside_tan.2` | 1 divided by the square of cos of that something |
| `outside.outside_ln.1` | ln of something |
| `outside.outside_ln.2` | 1 divided by that something |
| `small.rewrite` | Write it as a power |
| `small.power_down` | Bring the exponent down to the front, and take 1 from it |
| `small.exponent_less` | Work out the new exponent |
| `small.constant_stays` | The number in front stays |
| `small.line` | The derivative of x is 1 |
| `small.times_one` | Multiplying by 1 changes nothing |
| `small.each_part` | Take one part at a time |
| `small.each_known` | Find each part’s derivative |
| `small.add_up` | Add them up |
| `small.shared` | Take out what is shared |
| `small.cancel` | Cancel top and bottom |
| `small.multiply_out` | Multiply out the parentheses |
| `small.tidy` | Tidy up |
| `small.multiply` | Multiply the numbers |
| `small.powers` | Combine the powers |
| `small.trig` | Squares of sin and cos add up to 1 |
| `small.as_root` | Write the power another way |
| `small.one_fraction` | Write one fraction |
| `small.like_terms` | Combine like terms |
| `messages.empty` | Type a function of x first, such as {example}. |
| `messages.unexpected` | This can’t be read. Look at the marked place: something is missing before it, or it does not belong there. |
| `messages.unfinished` | This can’t be read yet. Something is missing at the end. |
| `messages.needs_brackets` | This can’t be read. Put parentheses after {name}, like this: {name}(x). |
| `messages.never_closed` | This can’t be read. The marked parenthesis is never closed. |
| `messages.never_opened` | This can’t be read. The marked parenthesis closes one that was never opened. |
| `messages.equals` | Type the function alone, with no equals sign. For y = x^2, type x^2. |
| `messages.not_yet` | The tool doesn’t support {part} yet. It works with x, whole numbers, powers with a constant exponent, sqrt, sin, cos, tan, ln and e^(...). |
| `messages.decimal` | The tool doesn’t support decimals yet. Type a fraction instead, such as (1/2)x for 0.5x. |
| `messages.two_readings` | This can mean two things. Type {first} or {second}. |
| `messages.too_many_characters` | This is too long to show clearly. Use {limit} characters or fewer. |
| `messages.number_too_large` | The marked number is too large. Use whole numbers up to {limit}. |
| `messages.power_out_of_range` | The marked exponent is out of range. Use exponents from −{limit} to {limit}, with a bottom number up to {root}. |
| `messages.no_value` | The marked part has no value, for example because it divides by zero. So the function has no derivative. |
| `messages.no_place` | No x was found where this function has both a value and a slope, so there is no derivative to show. |
| `messages.too_long` | The steps for this function grow too long to show clearly. Try a shorter one. |
| `messages.disagrees` | The tool’s answer did not match the slope of the curve, so it is not shown. Please try another function. |
| `notes.chain.name` | Chain rule |
| `notes.chain.formula` | (f(g(x)))′ = f′(g(x)) · g′(x) |
| `notes.chain.says` | Use it when one function is inside another, as in sin(x^2). Take the derivative of the outside and leave the inside as it is. Then multiply by the derivative of the inside. |
| `notes.chain.why` | x changes the inside, and the inside changes the outside. Say the inside changes 3 times as fast as x, and the outside changes 2 times as fast as the inside. Then the whole function changes 2 · 3 = 6 times as fast as x. The rates multiply. |
| `notes.chain.mistake` | Stopping after the outside. For sin(x^2), cos(x^2) is half of the work: it still has to be multiplied by the inside’s derivative, 2x. |
| `notes.constant.name` | Constant rule |
| `notes.constant.formula` | (c)′ = 0 |
| `notes.constant.says` | The derivative of a number with no x in it is 0. |
| `notes.constant.why` | The derivative says how fast something changes. A constant stays the same at each x, so its graph is a flat line with slope 0. |
| `notes.power.name` | Power rule |
| `notes.power.formula` | (x^n)′ = n · x^(n − 1) |
| `notes.power.says` | Use it when x is raised to a constant exponent, as in x^3. Bring the exponent down to the front, and make the new exponent 1 less. It also works for roots, because sqrt(x) is x^(1/2). |
| `notes.power.why` | For x^2, think of a square with side x. When x grows a little, the square gains a strip of length x along two sides, which is 2x. For x^3, a cube gains a thin layer on three faces. Each face has area x^2, which makes 3x^2. |
| `notes.power.mistake` | Using it on e^x. There the x is in the exponent and the base is a constant, so the power rule does not fit. |
| `notes.multiple.name` | Constant multiple rule |
| `notes.multiple.formula` | (c · f)′ = c · f′ |
| `notes.multiple.says` | Use it when a constant multiplies a function. Keep the constant in front, and find the derivative of the rest. |
| `notes.multiple.why` | Multiplying a function by 4 makes each height of its curve 4 times as large. The curve then rises and falls 4 times as much, so each slope is 4 times as large too. |
| `notes.sum.name` | Sum rule |
| `notes.sum.formula` | (f + g)′ = f′ + g′ |
| `notes.sum.says` | Use it when parts are joined by + or −. Find the derivative of each part on its own, and keep the signs between them. |
| `notes.sum.why` | If one part goes up by 2 while another goes up by 3, their sum goes up by 5. Slopes add in the same way. |
| `notes.product.name` | Product rule |
| `notes.product.formula` | (f · g)′ = f′ · g + f · g′ |
| `notes.product.says` | Use it when two functions of x are multiplied. Take the first’s derivative times the second. Then add the first times the second’s derivative. |
| `notes.product.why` | Think of a rectangle with sides f and g, so its area is f · g. When both sides grow a little, the area gains a strip along each side. Each strip is one side’s change times the other side. |
| `notes.product.mistake` | Multiplying the two derivatives. For x · x that would give 1 · 1 = 1, but x · x is x^2, and its derivative is 2x. |
| `notes.quotient.name` | Quotient rule |
| `notes.quotient.formula` | (f/g)′ = (f′ · g − f · g′)/g^2 |
| `notes.quotient.says` | Use it when one function of x is divided by another. Take the top’s derivative times the bottom, minus the top times the bottom’s derivative. Then divide by the bottom squared. |
| `notes.quotient.why` | When the top grows, the quotient grows, so that part is added. When the bottom grows, the quotient shrinks, so that part is subtracted. |
| `notes.quotient.mistake` | Swapping the two parts on the top. The part with the top’s derivative comes first. The other order gives the wrong sign. |
| `notes.known.name` | Known derivatives |
| `notes.known.says` | These functions have derivatives that were worked out once and can be used as they are. When something other than x is inside one of them, use the chain rule as well. |
