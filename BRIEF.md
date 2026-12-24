# Brief

Stage 1. Draft for the person to edit. Claude wrote it from a conversation with the person on 2026-12-23, except the quoted lines, which are the person's own words. The person accepted Claude's marked choices on 2026-12-23 (DE-Q1), so the marks are gone.

## The description, word for word

### The project in full

*Written by Claude at the person's request, for the person to edit and approve. The words it came from are quoted below it.*

This project is a browser tool that teaches calculus by solving problems in front of the student. The student types a function and sees it drawn as a graph. They press Solve, and the solution unfolds one step at a time: each symbol glides to its new place, each step says what happened, and the graph shows what the answer means. The finished project will cover derivatives, integrals and differential equations. The first version covers derivatives.

**Why it exists.** Students in higher-level calculus courses are often shown solutions that skip steps, name rules without explaining them, and assume that everything from earlier courses stuck. A student who missed one idea can copy the answer and still not know where it came from. This tool leaves nothing out. It takes on the advanced problems those students are assigned, and explains them as if the student had never seen calculus before. By the end, the student should be able to say what was done at each step, why it was allowed, and what the answer means.

**What using it is like.** Take `(3x + 1)^2`. Its curve appears as soon as it is typed. After Solve, the tool points out that one function sits inside another and picks the rule that fits. It works on the outside, then the inside, and brings the pieces together into 6(3x + 1). A short caption explains each step. A student who wants more can open "Why?" for the reason behind the rule, or "Show me the smaller steps" for the algebra. On the graph, they slide a point along the curve. A tangent line tilts as it goes, and its slope traces out the derivative below. The symbols and the picture tell the same story.

**How it should look and move.** The style is that of a 3Blue1Brown video that the student controls: white math on a black stage, a few bright colours that each have one meaning, and smooth, unhurried motion. Movement is there to explain. A symbol that stays the same stays visible, a symbol that changes is seen changing, and nothing jumps. The page around the stage is plain and quiet, so attention stays on the math.

**How it should sound.** Like a patient tutor sitting beside the student: short sentences, everyday words, and every calculus term explained when it appears. It never calls a step "easy" or "obvious", and it never makes a student feel behind for opening another explanation. When it can't solve something, it says so plainly and says why.

**What matters most, in order:**

1. **Correct.** Every step is exact, and a wrong answer is worse than no answer.
2. **Understandable.** No step is skipped, and no rule is used without a reason.
3. **Connected.** The algebra and the graph always show the same idea.
4. **Beautiful.** The motion and design make the math easier to follow.

### The person's own words

> could we use the dame things we do for the linear equation tool to make a differential (integral and derative) solver, that plots the equations and then solves the problem step by step. SO, baically the linear equation solver but with differntial equations and an added graphing feature

> Students who are in higher level deriative courses but still want every step explaned to them, assume they have no prior knowledge.

## The tool

This section turns the description above into exact behaviour.

**Who uses it.** Students in higher-level calculus courses who want every step explained, with no prior knowledge assumed. They use laptops, Chromebooks and phones.

### Versions

1. **Derivatives** (this brief): all the main rules, layered explanations and the tangent graph.
2. **Integrals** (later): a set list of methods, with a graph of the area under the curve.
3. **Differential equations** (later): simple types first, such as dy/dx = 2y, with a field of slope arrows.

Versions 2 and 3 are not built now. The plan should say how version 1 leaves room for them. Each gets its own brief or an update to this one.

### What version 1 accepts

- Functions of one variable, x. The student types only the function, such as `x^2 sin(x)`, and the tool finds its derivative.
- Whole numbers and fractions, positive or negative. No decimals.
- Adding, subtracting, multiplying, dividing, and nested parentheses.
- Powers with a constant whole-number or fraction exponent, and `sqrt`.
- `sin`, `cos`, `tan`, `e^(...)` and `ln`, with x measured in radians.
- Flexible typing: spaces are optional, and `2x` means 2 times x.
- A length limit, set in the plan, so that problems stay readable on a phone.

Anything else gets a short, friendly message. It must say which of these is true:

- The tool can't read what was typed, with a hint about where the problem is.
- The tool doesn't support this kind of problem yet, such as `x^x` or a second variable.

Later versions add a third message, for problems that have no ordinary formula at all, such as the integral of e^(-x^2).

### How it solves

The same kind of problem always follows the same method:

1. Name the structure of the function: a sum, a product, a quotient, or one function inside another.
2. Say which rule fits that structure, and why.
3. Apply the rule, showing each smaller derivative as its own step.
4. Simplify the result, showing each algebra move.
5. Check the answer against the graph. At one x value, compare the answer with the measured slope of the curve. The caption says that this supports the answer but does not prove it.

Rules covered: constant, power, constant multiple, sum and difference, product, quotient, chain, and the derivatives of sin, cos, tan, e^x and ln.

### Layered explanations

Every step has three layers. Only the first is open at the start.

1. **Caption:** what happened, in one short sentence.
2. **Why?** Why the rule is true or allowed, in plain words, with no calculus knowledge assumed.
3. **Show me the smaller steps:** the algebra inside the step, one move at a time.

Example, for (3x + 1)^2:

1. Spot the structure: one function is inside another. The outside is "something squared" and the inside is 3x + 1.
2. Outside first: the derivative of something squared is 2 times that something, giving 2(3x + 1).
3. Then the inside: the derivative of 3x + 1 is 3.
4. Multiply them: 2(3x + 1) · 3 = 6(3x + 1).
5. Why multiply? The inside changes 3 times as fast as x, so the whole function changes 3 times as fast too.

### The graph

- The typed function is drawn as soon as it can be read, before solving. Its derivative is drawn below it on the same x scale.
- The student moves a point along the curve. A tangent line follows it, and its slope is the height of the matching point on the derivative graph.
- The derivative curve is traced out as the point moves.
- The student can zoom, pan and reset the view.
- Gaps are drawn as gaps. 1/x is not joined across x = 0, and ln(x) is drawn only where x is above 0.

### The animation

Every symbol keeps its identity from one step to the next and glides to its new place. Only the parts that change fade in, fade out or morph into something else. Nothing jumps or blinks. For example, when 2(3x + 1) · 3 becomes 6(3x + 1), the 2 and the 3 glide together and merge into the 6, while (3x + 1) stays whole and moves only to stay centred.

The student controls the pace with Next, Back, Replay step and Play all, at slow or normal speed. The current caption sits below the animation, and every caption is also listed as text so the whole method can be read at once.

The Linear equation project already does this kind of motion. Use it as the model (see References).

### Manim videos

Three worked examples, made from the same core steps as the live solver: `(3x + 1)^2`, `x^2 sin(x)` and `x/(x + 1)`.

### Where the rules live

The Rust core decides every rule, step, caption, symbol position and graph point. The page only draws what the core returns. The algebra is exact and uses no decimals. Only the graph points and the slope check use decimal approximations, and those never feed back into the algebra.

## Done means

- Each hand-worked case gives this answer, written in this form. The person still works these out by hand.

| Typed | Main rules | Derivative |
|---|---|---|
| `5` | constant | 0 |
| `x^2` | power | 2x |
| `4x^3 - 2x^2 + 7x - 5` | sum, power | 12x^2 - 4x + 7 |
| `1/x` | power, exponent -1 | -1/x^2 |
| `sqrt(x)` | power, exponent 1/2 | 1/(2 sqrt(x)) |
| `(3x + 1)^2` | chain | 6(3x + 1) |
| `sin(x^2)` | chain | 2x cos(x^2) |
| `e^(3x)` | chain | 3e^(3x) |
| `ln(x^2 + 1)` | chain | 2x/(x^2 + 1) |
| `x^2 sin(x)` | product | 2x sin(x) + x^2 cos(x) |
| `x/(x + 1)` | quotient | 1/(x + 1)^2 |
| `tan(x)` | known derivative | 1/cos(x)^2 |
| `x e^(2x)` | product, chain | (2x + 1)e^(2x) |
| `sin(e^(3x))` | chain, twice | 3e^(3x) cos(e^(3x)) |
| `x^x` | none | "not supported yet" message |
| `x^2 + y` | none | "not supported yet" message |
| `3x + * 2` | none | "can't read this" message |

- `(3x + 1)^2` gives the five steps shown under Layered explanations.
- Every step has a caption and a "Why?". Every step that contains algebra also has smaller steps.
- Every calculus word in a caption has a glossary entry that a student new to calculus can follow.
- On every supported case, the slope of the tangent line matches the height of the derivative graph.
- `1/x`, `ln(x)` and `tan(x)` are drawn with their gaps, with no false joining lines.
- No symbol jumps or blinks between steps.
- All controls work by mouse, touch and keyboard, including moving the point on the graph.
- With reduced motion on, each step shows its final state with no movement.
- The tool works on a phone-width screen without sideways scrolling.
- The three videos play in light and dark mode, and their steps match the live solver's.
- `./scripts/check.sh` passes.
- The person has tried at least one problem they worked out by hand.

## Decisions that stay with the person

- The order of steps, and which rule is used when more than one would work.
- How answers are written, such as 6(3x + 1) instead of 18x + 6.
- The wording of every caption, "Why?", message and glossary definition.
- What each colour means.
- Which examples become videos.
- Any change to what the tool accepts, and when to start integrals or differential equations.
- The name students see. "Differential equation" describes version 3, not version 1.
- Publishing: whether, where and under what name.

## Accessibility

- Colour never carries meaning alone. The two curves also differ in line pattern and have text labels.
- The graph has a text version: the point's x, the function's value and the slope, updated as the point moves.
- Captions are announced to screen readers when the step changes.
- Every control can be reached with Tab and shows a visible focus ring. Arrow keys move the graph point when the graph has focus.
- Buttons and the graph point are large enough to use by touch.
- Text and curves stay readable in light and dark modes.

## Style

Manim's look on the animation stage and the graph: a black background in both light and dark modes, white math, and Manim's colours for highlights. The page around them is plain and has light and dark modes.

What each highlight colour means:

- **Yellow:** the rule or operation being applied now.
- **Red:** parts that are cancelling.
- **Blue:** a value that was just worked out.
- **Green:** the final answer, which also gets a box.

Follow the Linear equation project for the general design: page layout, fonts, buttons, spacing and colours. The graph and the layered explanations are new, so design them to match.

## References

- **Linear equation** (../linear-equation): the model for general design and animation. This brief decides what the tool does; that project shows how it should look and move.

Where to look in it:

| For | Open |
|---|---|
| Page layout, buttons and spacing | `web/index.html`, `web/style.css` |
| Colours and fonts | `data/manim/theme.json` (stage colours are the `stage_` keys) |
| Animation speeds and symbol sizes | `data/stage.json` |
| How symbols keep their identity between steps | `crates/core/src/frames.rs` |
| How symbols are placed | `crates/core/src/layout.rs` |
| How the page glides and fades symbols | `web/app.js` |
| How the videos are made from the core's steps | `animations/solution.py`, `crates/core/src/video.rs` |
| Why the design is the way it is | `../linear-equation-journal/index.html` |

Its code may be adapted for this project. Do not change any file in it, and do not make this project depend on its folder to build or run. Its equation-solving rules, step order and input limits do not apply here.

## Words

- **function:** a rule that takes a number x and gives back one number.
- **slope:** how steep a line is: how much it goes up or down for each 1 it moves right.
- **tangent line:** the straight line that touches a curve at a point and has the same steepness as the curve there.
- **derivative:** a new function that gives the slope of the original function at each x where that slope exists.
- **constant:** a number that does not change when x changes, such as 5.
- **exponent:** the small raised number that says which power is used, such as the 2 in x^2.
- **sum:** things added together. **product:** things multiplied together. **quotient:** one thing divided by another.
- **inside and outside function:** in sin(x^2), x^2 is the inside and sin is the outside.
- **chain rule:** the rule for one function inside another: take the outside's derivative, then multiply by the inside's derivative.
- **simplify:** rewrite something in a shorter form without changing its value.

## Autonomy

Show the person `PLAN.md` and wait for an answer before building. Make no commit and publish nothing until the person says so. Never add a server, an account, analytics or any off-origin request. Never loosen a Builder requirement or a boundary test.

- Deploys: `on my word`
- Subagents: `none`
- Kits: `ask`
- Plan: `read first`

## Kits

`manim`

Ask before using any other kit.

## Journal

`default`

## Allowed core dependencies

`serde`, `serde_json` (reference default). Ask before adding a math library.
