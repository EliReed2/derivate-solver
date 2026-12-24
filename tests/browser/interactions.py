"""The project's own browser interactions, run by check.py in every engine.

check.py has already loaded the page, waited for it to report ready, and let
it idle. This drives the solver the way a student would and asserts what the
page shows. Expected values are worked out by hand from BRIEF.md (C4), never
copied from the tool's own output.
"""

import json
import pathlib

STRINGS = json.loads((pathlib.Path(__file__).resolve().parents[2] / "data" / "strings.json").read_text())
TEXT = STRINGS["text"]

SETTLED = "() => document.querySelector('#stage').getAnimations({subtree: true}).length === 0"
# Stops every running motion and sets it to one moment, then reads each symbol.
AT = """(share) => {
  const stage = document.querySelector('#stage');
  stage.getAnimations({subtree: true}).forEach(a => {
    a.pause();
    const t = a.effect.getComputedTiming();
    a.currentTime = share * 1000;
  });
  const out = {};
  stage.querySelectorAll('.glyph').forEach(n => {
    const m = new DOMMatrix(getComputedStyle(n).transform);
    out[n.dataset.id] = [m.e, m.f, parseFloat(getComputedStyle(n).opacity),
      n.classList.contains('gone') ? 'gone' : '', n.textContent];
  });
  return out;
}"""
RUN_ON = "() => document.querySelector('#stage').getAnimations({subtree: true}).forEach(a => a.finish())"


def run(page, check, engine):
    count = lambda: page.inner_text("#count")
    line = lambda: page.get_attribute("#stage", "aria-label")
    words = lambda: page.inner_text("#point-words")
    settle = lambda: page.wait_for_function(SETTLED)
    button = lambda name, value="": page.locator(f"[data-action='{name}'][data-value='{value}']")

    # it opens with the example typed in, drawn and unsolved
    check(page.inner_text("#title") == STRINGS["title"], "the title from data/strings.json is drawn")
    check(page.input_value("#function") == "(3x + 1)^2", "the example is typed in")
    check(line() == "f(x) = (3x + 1)^2" and count() == "", "the stage shows the function, not yet solved")
    check(page.get_attribute("#upper .curve", "d").startswith("M"), "its curve is drawn before Solve")
    check(page.inner_text("#message") == "", "no error message is shown")
    check(words() == "At x = 1, the function is 16 and the slope is 24.", f"the graph says it in words: {words()}")

    # a whole solution by keyboard
    page.focus("#function")
    page.keyboard.press("Enter")
    check(count() == "Step 1 of 6", "Enter solves and shows step 1 of 6")
    check(page.evaluate("() => document.activeElement.id") == "stage-box", "focus moves to the stage")
    for n in (2, 3):
        settle()
        page.keyboard.press("ArrowRight")
    settle()
    check(line() == "f′(x) = 2(3x + 1) · 3", f"outside, then inside: {line()}")
    # each move is looked at in ten places: what lasts is never dim, never jumps
    lasting = _ids(page)
    page.keyboard.press("ArrowRight")
    _smooth(page, check, lasting, "2(3x + 1) · 3 to 6(3x + 1)")
    page.evaluate(RUN_ON)
    settle()
    check(line() == "f′(x) = 6(3x + 1)", f"the 2 and the 3 make 6: {line()}")
    check(page.locator("#stage .box").count() == 1, "the answer is boxed")
    page.keyboard.press("ArrowRight")
    check(page.inner_text("#caption").startswith("Why multiply?"), "step 5 says why the rates multiply")
    page.keyboard.press("ArrowRight")
    settle()
    check(count() == "Step 6 of 6", "the check is the last step")
    check("24" in page.inner_text("#caption") and "does not prove it" in page.inner_text("#caption"), "the check gives 24 and says what it does not show")
    check(button("step.next").get_attribute("aria-disabled") == "true", "Next is off at the last step")
    check(page.locator("#rows li").count() == 7, "the start and all six steps are listed as text")

    # the layers: closed at first, opened by a button, and kept open
    check(page.locator("#layer-why-body").is_hidden(), "only the caption is open at the start")
    for _ in range(2):
        button("step.back").click()
    settle()
    button("layer.toggle", "why").click()
    check("any order" in page.inner_text("#layer-why-body"), "Why? gives the reason")
    button("layer.toggle", "small").click()
    check("2 · 3 = 6" in page.inner_text("#layer-small-body"), f"the smaller steps multiply: {page.inner_text('#layer-small-body')!r}")
    check(button("layer.toggle", "why").get_attribute("aria-expanded") == "true", "the button says that it is open")
    button("step.back").click()
    check(page.locator("#layer-why-body").is_visible(), "a layer stays open from step to step")
    button("layer.toggle", "why").click()

    # Play all moves by itself, and Pause stops it
    button("play.toggle").click()
    page.wait_for_function("() => document.querySelector('#count').textContent === 'Step 5 of 6'", timeout=12000)
    button("play.toggle").click()
    check(button("play.toggle").inner_text() == TEXT["play"], "Play all runs, then Pause stops it")

    # arrow keys: the text cursor, the graph point and the step each have a place
    here = count()
    page.focus("#function")
    page.keyboard.press("ArrowRight")
    check(count() == here, "an arrow key in the text box does not step")
    page.focus("#graph")
    before = words()
    page.keyboard.press("ArrowRight")
    # one press is a tenth: (3 · 1.1 + 1)^2 = 18.49 and 6 · 4.3 = 25.8
    check(words() == "At x = 1.1, the function is 18.49 and the slope is 25.8.", f"an arrow key moves the point: {words()}")
    check(count() == here and before != words(), "and does not change the step")
    check(page.get_attribute("#graph", "aria-valuetext") == words(), "a screen reader hears the same words")

    # typing redraws; a half-typed function keeps the last graph
    page.fill("#function", "x^2")
    check(line() == "f(x) = x^2" and count() == "", "a new function clears the old solution")
    drawn = page.get_attribute("#upper .curve", "d")
    page.fill("#function", "x^2 + si")
    check(page.get_attribute("#upper .curve", "d") == drawn and page.inner_text("#message") == "", "a half-typed function changes nothing")

    # drag the point: three quarters of the way across is x = 2
    page.fill("#function", "x^2")
    page.locator("#upper").scroll_into_view_if_needed()
    _drag(page, "#upper .point .dot", "#upper", 0.75)
    check(words() == "At x = 2, the function is 4 and the slope is 4.", f"dragging moves the point: {words()}")
    traced = page.evaluate("() => +document.querySelector('#lower clipPath rect').getAttribute('width')")
    # from x = 1 to x = 2 is one eighth of the width, 4800 tenths
    check(abs(traced - 600) <= 30, f"the part passed is traced on the lower graph ({traced})")

    # the background moves the view, the buttons zoom it, and reset undoes both
    first = page.get_attribute("#upper .curve", "d")
    box = page.locator("#upper").bounding_box()
    page.mouse.move(box["x"] + 30, box["y"] + 30)
    page.mouse.down()
    page.mouse.move(box["x"] + 90, box["y"] + 30, steps=4)
    page.mouse.up()
    check(page.get_attribute("#upper .curve", "d") != first, "dragging the background moves the view")
    check(words().startswith("At x = 2,"), "and leaves the point at its x")
    button("view.zoom", "in").click()
    button("view.reset").click()
    page.wait_for_function("(d) => document.querySelector('#upper .curve').getAttribute('d') === d", arg=first)
    check(True, "Reset view brings the first view back")

    # gaps are gaps
    page.fill("#function", "1/x")
    check(page.get_attribute("#upper .curve", "d").count("M") == 2, "1/x is two pieces")
    page.fill("#function", "sqrt(x)")
    page.focus("#graph")
    for _ in range(10):
        page.keyboard.press("ArrowLeft")
    check("no slope here" in words() and page.locator("#upper .tangent.absent").count() == 1, f"sqrt(x) has no tangent line at 0: {words()}")

    # refusals: said plainly, marked where the trouble is, and typed text kept
    page.fill("#function", "3x + * 2")
    page.click("#solve")
    check(page.inner_text("#message").startswith("This can’t be read."), "3x + * 2 cannot be read")
    check(page.inner_text("#mark mark") == "*", "the place is marked")
    check(page.input_value("#function") == "3x + * 2", "what was typed stays")
    page.fill("#function", "x^x")
    page.click("#solve")
    check("doesn’t support" in page.inner_text("#message"), "x^x is not supported yet")

    # x and −x leave in red
    page.fill("#function", "x/(x + 1)")
    page.click("#solve")
    for _ in range(5):
        settle()
        button("step.next").click()
    check(page.locator("#stage .gone.cancel").count() >= 3, "x and −x leave as a cancelling pair")
    settle()
    check(line() == "f′(x) = 1/(x + 1)^2", f"which leaves {line()}")

    # colours: the page has two modes, the stage stays black in both
    colour = lambda s: page.evaluate(f"() => getComputedStyle(document.querySelector('{s}')).backgroundColor")
    for mode in ("dark", "light"):
        button("theme.set", mode).click()
        check(colour("#stage-box") == "rgb(0, 0, 0)", f"the stage is black in {mode} mode")
        light = colour("body") == "rgb(251, 252, 252)"
        check(light == (mode == "light"), f"the page around it is {mode}")
    button("theme.set", "device").click()

    # every control can be reached with Tab, in order, and shows where it is
    page.focus("#function")
    seen = []
    for _ in range(40):
        page.keyboard.press("Alt+Tab" if engine.startswith("webkit") else "Tab")
        now = page.evaluate(
            "() => { const e = document.activeElement; return [e.id || e.dataset.action + ' ' + e.dataset.value,"
            " getComputedStyle(e).outlineStyle, !!e.closest('#videos')]; }"
        )
        if now[2] or now[0] == "undefined undefined":
            break
        seen.append(now)
    wanted = ["solve", "stage-box", "step.back ", "step.next ", "layer.toggle why", "graph", "point.step left", "view.reset "]
    order = [s[0] for s in seen]
    places = [order.index(w) if w in order else -1 for w in wanted]
    check(-1 not in places and places == sorted(places), f"Tab reaches each control in order {order}")
    check(all(s[1] != "none" for s in seen), f"each shows a focus ring {[s for s in seen if s[1] == 'none']}")

    # a phone: nothing sideways, every control big enough, the longest example fits
    size = page.viewport_size
    page.set_viewport_size({"width": 360, "height": 740})
    small = page.evaluate(
        "() => [...document.querySelectorAll('button:not(.mp-jump), input')].filter(b => b.offsetParent)"
        ".map(b => [b.textContent, b.offsetWidth, b.offsetHeight]).filter(b => b[1] < 44 || b[2] < 44)"
    )
    check(not small, f"every control is at least 44 px each way {small}")
    page.fill("#function", "x^2 sin(x)")
    page.click("#solve")
    wide = page.evaluate("() => document.documentElement.scrollWidth")
    check(wide <= 360, f"nothing is wider than a 360 px phone ({wide})")
    touch = page.locator("#upper .point .touch").bounding_box()
    check(touch["width"] >= 36, f"the point can be caught with a finger ({touch['width']:.0f} px)")
    page.set_viewport_size(size)

    # a whole solution by touch: the quotient has 7 steps
    if engine.endswith("iphone"):
        page.locator("#function").tap()
        page.fill("#function", "x/(x + 1)")
        page.locator("#solve").tap()
        for n in range(2, 8):
            settle()
            button("step.next").tap()
            check(count() == f"Step {n} of 7", f"a tap on Next shows step {n} ({count()})")
        settle()
        check("1/4" in page.inner_text("#caption"), "the check, reached by touch, gives 1/4 at x = 1")
        was = words()
        button("point.step", "right").tap()
        check(words() != was, "a tap moves the point")

    # less motion: the steps change with nothing moving
    page.emulate_media(reduced_motion="reduce")
    page.click("#solve")
    button("step.next").click()
    still = page.evaluate("() => document.querySelector('#stage').getAnimations({subtree: true}).length")
    check(still == 0 and count().startswith("Step 2"), "with reduced motion a step changes and nothing moves")
    page.emulate_media(reduced_motion="no-preference")

    # the supplement: a note for each rule, and no list of words
    names = page.locator("#notes h3").all_inner_texts()
    check(len(names) == 8 and names[0] == "Chain rule", f"each rule has a note: {names}")
    chain = page.locator("#notes details").first
    check(page.locator("#notes details[open]").count() == 0, "each note starts closed")
    check(not chain.locator(".formula").is_visible(), "a closed note shows its name alone")
    short = page.evaluate("() => [...document.querySelectorAll('#notes summary')].filter(s => s.getBoundingClientRect().height < 44).length")
    check(short == 0, "each note's name is large enough to tap")
    chain.locator("summary").click()
    check(chain.locator(".formula").is_visible(), "a press opens a note")
    check(page.locator("#notes details[open]").count() == 1, "and leaves the others closed")
    wide = page.evaluate("() => document.documentElement.scrollWidth - document.documentElement.clientWidth")
    check(wide <= 0, "an open note fits the screen")
    chain.locator("summary").focus()
    page.keyboard.press("Enter")
    check(not chain.locator(".formula").is_visible(), "Enter closes it again")
    page.keyboard.press("Space")
    check(chain.locator(".formula").is_visible(), "and Space opens it")
    check(chain.locator("ol").first.locator(".line").last.inner_text() == "f′(x) = 2x cos(x^2)", "the chain rule's example ends in 2x cos(x^2)")
    check(page.locator("#hints, dl").count() == 0, "the list of words is gone")

    # the three videos are there, and one plays a clip to its end
    page.wait_for_selector("[data-manim][data-steps]", state="attached")
    steps = page.evaluate("() => [...document.querySelectorAll('[data-manim]')].map(p => p.dataset.steps)")
    # the start and 6, 5 and 7 steps
    check(steps == ["7", "6", "8"], f"the videos have 7, 6 and 8 pictures {steps}")
    first = page.locator("[data-manim]").first
    first.scroll_into_view_if_needed()
    page.evaluate(
        "() => { window.__ended = 0; document.querySelector('[data-manim] video')"
        ".addEventListener('ended', () => { window.__ended += 1; }); }"
    )
    first.locator(".mp-btn").nth(2).click()
    check("One function is inside another." in first.locator(".mp-now").inner_text(), "the video uses the solver's words")
    try:
        page.wait_for_function("() => window.__ended === 1", timeout=8000)
        played = True
    except Exception:
        played = False
    check(played, "a video clip plays to its end")


def _ids(page):
    return set(page.evaluate("() => [...document.querySelectorAll('#stage .glyph:not(.gone)')].map(n => n.dataset.id)"))


def _smooth(page, check, before, name):
    """Looks at ten moments of the move that has just begun."""
    seen = [page.evaluate(AT, n / 10) for n in range(11)]
    lasting = [i for i in before if i in seen[0] and not seen[0][i][3]]
    dim = {seen[0][i][4] for i in lasting for s in seen if s[i][2] < 0.99}
    check(len(lasting) >= 6 and not dim, f"{name}: what lasts is never dim {dim}")
    jumps = []
    for i in lasting:
        whole = max(abs(seen[-1][i][k] - seen[0][i][k]) for k in (0, 1))
        for a, b in zip(seen, seen[1:]):
            if max(abs(a[i][k] - b[i][k]) for k in (0, 1)) > max(2, whole * 0.45):
                jumps.append(seen[0][i][4])
    check(not jumps, f"{name}: nothing jumps {jumps}")


def _drag(page, start, plot, share):
    dot = page.locator(start).bounding_box()
    box = page.locator(plot).bounding_box()
    x, y = dot["x"] + dot["width"] / 2, dot["y"] + dot["height"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(box["x"] + box["width"] * share, y - 5, steps=6)
    page.mouse.up()
