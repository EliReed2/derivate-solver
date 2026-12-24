"""The solver's frames as a Manim scene: one file draws all three videos.

The scene file is written by crates/export from the core's own frames, so what
is on the stage, where it sits, what it comes out of and what it goes into are
the core's. This file owns the look of the motion between two frames, matched to
web/style.css. The stage is black in both themes, as on the page.
Adapted from Linear equation's animations/solution.py.
"""
import numpy as np
import svgelements
from manim import Line, ManimColor, RoundedRectangle, Text, UpdateFromAlphaFunc, VGroup, interpolate_color
from manim.mobject.svg.svg_mobject import VMobjectFromSVGPath

import geometry
from stepscene import EM, SET_AT, StepScene

EASE = geometry.cubic_bezier(0.45, 0.05, 0.15, 1)
LEVEL = {"text": 0, "small": 1, "tiny": 2}  # the three sizes of lettering
LINES = (Line, RoundedRectangle, VMobjectFromSVGPath)  # drawn as strokes, not filled


def ramp(a, start, length):
    """0 before `start`, 1 from `start + length`, straight between."""
    return min(1.0, max(0.0, (a - start) / length))


class Animation(StepScene):
    def tone(self, name):
        return ManimColor(self.theme_data["dark"]["stage_" + name])

    def at(self, x, y):
        return np.array([x - self.scene_data["width"] / 2, self.scene_data["height"] / 2 - y, 0.0])

    def shape(self, g):
        """The symbol, centred on the origin."""
        if g["kind"] == "bar":
            return Line([-g["w"] / 2, 0, 0], [g["w"] / 2, 0, 0], stroke_width=g["h"] * 100)
        if g["kind"] == "box":
            return RoundedRectangle(width=g["w"], height=g["h"], corner_radius=8, stroke_width=300)
        lines = dict(self.scene_data["shapes"])
        if g["kind"] in lines:
            mob = VMobjectFromSVGPath(svgelements.Path(lines[g["kind"]]))
            # SVG runs down, Manim up; the box is one by one around the origin
            mob.apply_function(lambda p: np.array([p[0] * g["w"], -p[1] * g["h"], 0]))
            return mob.set_stroke(width=300)
        cell = self.scene_data["sizes"][LEVEL[g["kind"]]]
        em = cell / 0.6  # JetBrains Mono is 0.6 em wide
        # a 0 set in front gives every symbol the same middle line
        font = self.theme_data["fonts"]["mono"]["family"]
        both = Text("0" + g["text"], font=font, font_size=SET_AT, disable_ligatures=True).scale(em * EM / SET_AT)
        both.shift(np.array([-(len(g["text"]) + 1) * cell / 2, 0, 0]) - both[0].get_center())
        return VGroup(*both[1:])

    def construct(self):
        self.camera.background_color = self.tone("bg")
        shown = {}  # id -> (its shape at the origin, its glyph)
        for data in self.scene_data["steps"]:
            before, now = shown, {}
            moves = []
            for g in data["glyphs"]:
                old = before.get(g["id"])
                same = old and (old[1]["kind"], old[1]["w"], old[1]["h"]) == (g["kind"], g["w"], g["h"])
                # one that changes size starts at its old size and grows or shrinks
                grow = (old[1]["w"] / g["w"], old[1]["h"] / g["h"]) if old and not same else (1, 1)
                if g["kind"] in LEVEL:
                    grow = (grow[0], grow[0])
                base = old[0] if same else self.shape(g)
                start = (old[1]["x"], old[1]["y"]) if old else data["enter"].get(g["id"], (g["x"], g["y"]))
                moves.append({"base": base, "from": self.at(*start), "to": self.at(g["x"], g["y"]),
                              "was": self.tone(old[1]["tone"] if old else g["tone"]), "is": self.tone(g["tone"]),
                              "how": "stay" if old else ("draw" if g["kind"] == "box" else "arrive"),
                              "grow": grow, "late": g.get("late", False)})
                now[g["id"]] = (base, g)
            for e in data["leave"]:
                base, g = before[e["id"]]
                moves.append({"base": base, "from": self.at(g["x"], g["y"]), "to": self.at(e["x"], e["y"]),
                              "was": self.tone(g["tone"]), "is": self.tone("cancel" if e["how"] == "cancel" else g["tone"]),
                              "how": e["how"], "grow": (1, 1), "late": False})
            # Manim lists what it draws once, as a move starts: the same objects must
            # change in place, or their first pose stays on the stage (R1.15)
            stage = VGroup(*[self.pose(m, 0) for m in moves])

            def frame(group, a, moves=moves):
                for mob, m in zip(group, moves):
                    mob.become(self.pose(m, a))

            self.clear()
            with self.step() as step:
                self.play(UpdateFromAlphaFunc(stage, frame, rate_func=lambda t: t), run_time=step["move_ms"] / 1000)
            shown = now

    def pose(self, m, a):
        """One symbol, `a` of the way through the move."""
        how, size, seen, go = m["how"], 1.0, 1.0, EASE(a)
        if how == "arrive":
            seen = ramp(a, 0.3, 0.55)
        elif how == "merge":
            seen = 1 - ramp(a, 0.45, 0.4)
        elif how == "cancel":
            go = EASE(ramp(a, 0.4, 0.6))
            size, seen = 1 - 0.7 * go, 1 - ramp(a, 0.65, 0.3)
        elif how == "fade":
            seen = 1 - ramp(a, 0, 0.3)
        # the inside lights up after the outside, the second factor after the first
        colour = interpolate_color(m["was"], m["is"], ramp(a, 0.6 if m["late"] else 0, 0.35))
        mob = m["base"].copy().scale(size)
        for axis, first in enumerate(m["grow"]):
            if first != 1:
                mob.stretch(first + (1 - first) * go, axis, about_point=np.zeros(3))
        mob.shift(m["from"] + (m["to"] - m["from"]) * go)
        if how == "draw" and a < 1:
            mob.pointwise_become_partial(mob.copy(), 0, max(go, 0.001))
        if isinstance(m["base"], LINES):
            return mob.set_stroke(colour, opacity=seen).set_fill(opacity=0)
        return mob.set_fill(colour, opacity=seen).set_stroke(opacity=0)
