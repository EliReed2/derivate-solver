//! Where each symbol sits, in whole units of the stage, and where arriving
//! symbols come from and leaving ones go. Exponents are raised, quotients are
//! stacked, and a long line breaks before + or − or a raised dot (DE-Q8).
//! The arrive-and-leave idea is ported from Linear equation's `layout.rs`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::expr::{Expr, Id, Join, Node};
use crate::links::Leave;
use crate::settings::Stage;
use crate::steps::{Step, Tone};

/// The lines of the shapes that grow with what they hold, drawn in a box one
/// wide and one high around the middle. The page and the videos stretch them.
pub const SHAPES: [(&str, &str); 3] = [
    ("open", "M.3 -.47C-.4 -.25 -.4 .25 .3 .47"),
    ("close", "M-.3 -.47C.4 -.25 .4 .25 -.3 .47"),
    ("hook", "M-.45 .08L-.25 0L.02 .47L.5 -.5"),
];

/// One symbol. `x`, `y` is its centre; `w`, `h` its size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Glyph {
    pub id: String,
    /// "text", "small", "tiny", "open", "close", "hook", "bar" or "box".
    pub kind: &'static str,
    pub text: String,
    pub tone: &'static str,
    /// Lights up after the symbols beside it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub late: bool,
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
}

/// Where a leaving symbol goes: "cancel" shrinks away with its partner,
/// "merge" joins another, "fade" goes where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exit {
    pub id: String,
    pub x: i64,
    pub y: i64,
    pub how: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub glyphs: Vec<Glyph>,
    pub enter: BTreeMap<String, (i64, i64)>,
    pub leave: Vec<Exit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    pub width: i64,
    pub height: i64,
    pub frames: Vec<Placed>,
}

/// A symbol before it has its name on the stage.
#[derive(Debug, Clone)]
struct Mark {
    /// The part of the tree it belongs to, or `None` for the label.
    node: Option<Id>,
    key: String,
    /// A number, a letter or a name, not a sign, a bracket or a bar.
    content: bool,
    kind: &'static str,
    text: String,
    x: i64,
    y: i64,
    w: i64,
    h: i64,
}

/// A piece of math with its middle line at y = 0 and its left edge at x = 0.
#[derive(Debug, Clone, Default)]
struct Piece {
    w: i64,
    up: i64,
    down: i64,
    marks: Vec<Mark>,
    /// The centre of every part of the tree in it.
    centres: Vec<(Id, i64, i64)>,
}

impl Piece {
    fn shifted(mut self, dx: i64, dy: i64) -> Piece {
        for m in &mut self.marks {
            m.x += dx;
            m.y += dy;
        }
        for c in &mut self.centres {
            c.1 += dx;
            c.2 += dy;
        }
        self
    }

    /// Adds `next` on the right, `gap` along and `dy` down.
    fn push(&mut self, next: Piece, gap: i64, dy: i64) {
        let at = self.w + gap;
        let w = next.w;
        self.up = self.up.max(next.up - dy);
        self.down = self.down.max(next.down + dy);
        let next = next.shifted(at, dy);
        self.marks.extend(next.marks);
        self.centres.extend(next.centres);
        self.w = at + w;
    }
}

struct Setter<'a> {
    s: &'a Stage,
}

const LETTERING: [&str; 3] = ["text", "small", "tiny"];

impl Setter<'_> {
    fn text(&self, node: Id, part: &str, text: &str, content: bool, level: usize) -> Piece {
        let w = text.chars().count() as i64 * self.s.char_w[level];
        self.symbol(
            node,
            part,
            LETTERING[level],
            text,
            content,
            w,
            self.s.text_h[level],
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn symbol(
        &self,
        node: Id,
        part: &str,
        kind: &'static str,
        text: &str,
        content: bool,
        w: i64,
        h: i64,
    ) -> Piece {
        Piece {
            w,
            up: h / 2,
            down: h - h / 2,
            marks: vec![Mark {
                node: Some(node),
                key: format!("{node}{part}"),
                content,
                kind,
                text: text.into(),
                x: w / 2,
                y: 0,
                w,
                h,
            }],
            centres: Vec::new(),
        }
    }

    /// `inner` in brackets as tall as it is, which belong to `node`.
    fn bracketed(&self, node: Id, inner: Piece, level: usize) -> Piece {
        let h = inner.up.max(inner.down) * 2;
        let w = self.s.bracket_w[level];
        let mut out = self.symbol(node, "(", "open", "(", false, w, h);
        out.push(inner, 0, 0);
        out.push(self.symbol(node, ")", "close", ")", false, w, h), 0, 0);
        out
    }

    fn maybe(&self, e: &Expr, wrap: bool, level: usize) -> Piece {
        let inner = self.set(e, level);
        if wrap {
            self.bracketed(e.id, inner, level)
        } else {
            inner
        }
    }

    fn raised(&self, mut base: Piece, exponent: &Expr, level: usize) -> Piece {
        let up = self.set(exponent, (level + 1).min(2));
        let dy = self.s.raise_in[level] - base.up - up.down;
        base.push(up, self.s.touch_w[level], dy);
        base
    }

    fn stacked(&self, node: Id, top: Piece, bottom: Piece) -> Piece {
        let s = self.s;
        let w = top.w.max(bottom.w) + s.bar_pad * 2;
        let mut out = self.symbol(node, "bar", "bar", "", false, w, s.bar_h);
        let (a, b) = (top.down + s.bar_gap, bottom.up + s.bar_gap);
        let (x, y) = ((w - top.w) / 2, (w - bottom.w) / 2);
        out.up = top.up + a;
        out.down = bottom.down + b;
        for p in [top.shifted(x, -a), bottom.shifted(y, b)] {
            out.marks.extend(p.marks);
            out.centres.extend(p.centres);
        }
        out
    }

    fn set(&self, e: &Expr, level: usize) -> Piece {
        let mut out = self.draw(e, level);
        out.centres.push((e.id, out.w / 2, (out.down - out.up) / 2));
        out
    }

    fn draw(&self, e: &Expr, level: usize) -> Piece {
        let s = self.s;
        match &e.node {
            Node::Num(f) if f.is_whole() || level > 0 => self.text(e.id, "", &f.text(), true, level),
            Node::Num(f) => {
                let n = |part: &str, n: i64| self.text(e.id, part, &n.to_string(), true, 1);
                self.stacked(e.id, n("n", f.num()), n("d", f.den()))
            }
            Node::X => self.text(e.id, "", "x", true, level),
            Node::E => self.text(e.id, "", "e", true, level),
            Node::Exp(a) => self.raised(self.text(e.id, "", "e", true, level), a, level),
            Node::Power(b, n) => self.raised(self.maybe(b, b.wrapped_as_base(), level), n, level),
            Node::Call(f, a) => {
                let mut out = self.text(e.id, "", f.name(), true, level);
                let inner = self.bracketed(e.id, self.set(a, level), level);
                out.push(inner, s.touch_w[level], 0);
                out
            }
            Node::Sqrt(a) => {
                let inner = self.set(a, level);
                let (pad, w) = (s.bar_pad, s.hook_w[level]);
                let (up, down) = (inner.up + pad, inner.down);
                let mut out = Piece {
                    up,
                    down,
                    ..Piece::default()
                };
                let hook = self.symbol(e.id, "", "hook", "√", true, w, up + down);
                out.push(hook, 0, 0);
                out.marks[0].y = (down - up) / 2;
                out.up = up + s.bar_h;
                out.down = down;
                let bar = self.symbol(e.id, "over", "bar", "", false, inner.w + pad, s.bar_h);
                out.push(bar, 0, -up);
                out.w = w;
                out.push(inner, pad / 2, 0);
                out.w += pad - pad / 2;
                out
            }
            Node::Prime(a) => {
                let mut out = self.bracketed(e.id, self.set(a, level), level);
                let mark = self.text(e.id, "′", "′", false, level);
                let dy = mark.up - out.up;
                out.push(mark, 0, dy.min(0));
                out
            }
            Node::Neg(a) => {
                let mut out = self.text(e.id, "−", "−", false, level);
                out.push(self.maybe(a, a.wrapped_as_term(), level), s.touch_w[level], 0);
                out
            }
            Node::Quotient(a, b) => {
                // a fraction inside a fraction is set smaller
                let inner = |p: &Expr| {
                    let deep = p
                        .all()
                        .iter()
                        .any(|q| matches!(q.node, Node::Quotient(..)) && q.id != p.id);
                    self.set(p, if deep && level == 0 { 1 } else { level })
                };
                let plain = |p: &Expr| matches!(p.node, Node::Num(_));
                if level == 0 && plain(a) && plain(b) {
                    return self.stacked(e.id, self.set(a, 1), self.set(b, 1));
                }
                self.stacked(e.id, inner(a), inner(b))
            }
            Node::Sum(_) | Node::Product(_) => {
                let mut out = Piece::default();
                for (gap, p) in self.parts(e, level) {
                    out.push(p, gap, 0);
                }
                out
            }
        }
    }

    /// The parts of a sum or a product in a row, each with the gap before it.
    /// A sign or a dot is part of what follows it.
    fn parts(&self, e: &Expr, level: usize) -> Vec<(i64, Piece)> {
        let s = self.s;
        let mut out = Vec::new();
        match &e.node {
            Node::Sum(v) => {
                for (i, t) in v.iter().enumerate() {
                    if i == 0 {
                        out.push((0, self.maybe(t, matches!(t.node, Node::Sum(_)), level)));
                        continue;
                    }
                    let gap = s.sign_gap[level];
                    let piece = match &t.node {
                        Node::Neg(a) => {
                            let mut p = self.text(t.id, "−", "−", false, level);
                            p.push(self.maybe(a, a.wrapped_as_term(), level), gap, 0);
                            p.centres.push((t.id, p.w / 2, 0));
                            p
                        }
                        _ => {
                            let mut p = self.text(t.id, "+", "+", false, level);
                            p.push(self.maybe(t, t.wrapped_as_term(), level), gap, 0);
                            p
                        }
                    };
                    out.push((gap, piece));
                }
            }
            Node::Product(v) => {
                for (i, f) in v.iter().enumerate() {
                    let piece = self.maybe(f, f.wrapped_as_factor(i), level);
                    if i == 0 {
                        out.push((0, piece));
                        continue;
                    }
                    let gap = s.space_w[level];
                    match v[i - 1].join(f, i) {
                        Join::Touching => out.push((s.touch_w[level], piece)),
                        Join::Space => out.push((gap, piece)),
                        Join::Dot => {
                            let mut p = self.text(f.id, "·", "·", false, level);
                            p.w = p.w / 2 + 1;
                            p.marks[0].x = p.w / 2;
                            p.marks[0].w = p.w;
                            p.push(piece, gap / 2, 0);
                            out.push((gap / 2, p));
                        }
                    }
                }
            }
            _ => out.push((0, self.set(e, level))),
        }
        out
    }

    /// The whole tree as pieces a line may break between.
    fn breakable(&self, e: &Expr, width: i64) -> Vec<(i64, Piece)> {
        let mut out: Vec<(i64, Piece)> = Vec::new();
        let sign = |t: &Expr| match &t.node {
            Node::Neg(a) => (Some("−"), a.as_ref().clone()),
            _ => (None, t.clone()),
        };
        match &e.node {
            Node::Sum(v) => {
                for ((gap, piece), t) in self.parts(e, 0).into_iter().zip(v) {
                    let (minus, body) = sign(t);
                    // a term wider than the line breaks at its own dots
                    if piece.w <= width || !matches!(body.node, Node::Product(_)) {
                        out.push((gap, piece));
                        continue;
                    }
                    let first = out.is_empty();
                    for (k, (g, mut p)) in self.at_dots(&body).into_iter().enumerate() {
                        if k == 0 {
                            let text = minus.unwrap_or("+");
                            if minus.is_some() || !first {
                                let mut q = self.text(t.id, text, text, false, 0);
                                q.push(p, if first { self.s.touch_w[0] } else { gap }, 0);
                                p = q;
                            }
                            p.centres.push((t.id, p.w / 2, 0));
                            out.push((gap, p));
                        } else {
                            out.push((g, p));
                        }
                    }
                }
            }
            Node::Product(_) => out = self.at_dots(e),
            Node::Neg(a) if matches!(a.node, Node::Product(_)) => {
                out = self.at_dots(a);
                if let Some((_, first)) = out.first_mut() {
                    let mut p = self.text(e.id, "−", "−", false, 0);
                    p.push(std::mem::take(first), self.s.touch_w[0], 0);
                    p.centres.push((e.id, p.w / 2, 0));
                    *first = p;
                }
            }
            _ => out.push((0, self.set(e, 0))),
        }
        out
    }

    /// A product as pieces that each begin with a dot, except the first.
    fn at_dots(&self, e: &Expr) -> Vec<(i64, Piece)> {
        let mut out: Vec<(i64, Piece)> = Vec::new();
        for (gap, p) in self.parts(e, 0) {
            let dot = p.marks.first().is_some_and(|m| m.text == "·");
            match out.last_mut() {
                Some((_, last)) if !dot => last.push(p, gap, 0),
                _ => out.push((gap, p)),
            }
        }
        if let Some((_, p)) = out.first_mut() {
            p.centres.push((e.id, p.w / 2, 0));
        }
        out
    }

    /// The whole tree on as few lines as fit, centred on x = 0, from y = 0
    /// down. `None` when it needs more lines than are allowed.
    fn lines(&self, e: &Expr, width: i64) -> Option<Piece> {
        let mut rows: Vec<Piece> = vec![Piece::default()];
        for (gap, p) in self.breakable(e, width) {
            if p.w > width {
                return None;
            }
            let fits = rows.last().is_some_and(|r| r.w + gap + p.w <= width);
            if fits || rows.last().is_some_and(|r| r.marks.is_empty()) {
                if let Some(r) = rows.last_mut() {
                    let gap = if r.marks.is_empty() { 0 } else { gap };
                    r.push(p, gap, 0);
                }
            } else {
                rows.push(p);
            }
        }
        if rows.len() > self.s.most_lines {
            return None;
        }
        let mut out = Piece::default();
        let mut y = 0;
        for r in rows {
            let (w, up, down) = (r.w, r.up, r.down);
            let r = r.shifted(-w / 2, y + up);
            out.marks.extend(r.marks);
            out.centres.extend(r.centres);
            out.w = out.w.max(w);
            y += up + down + self.s.line_gap;
        }
        out.down = y - self.s.line_gap;
        out.centres.push((e.id, 0, out.down / 2));
        Some(out)
    }

    /// "f(x) =" or "f′(x) =", above the math.
    fn label(&self, derived: bool) -> Vec<Mark> {
        let (w, h) = (self.s.char_w[1], self.s.text_h[1]);
        let mut parts = vec![("f", "f"), ("rest", "(x) =")];
        if derived {
            parts.insert(1, ("prime", "′"));
        }
        let all: i64 = parts.iter().map(|(_, t)| t.chars().count() as i64 * w).sum();
        let mut x = -all / 2;
        let mut out = Vec::new();
        for (key, text) in parts {
            let own = text.chars().count() as i64 * w;
            out.push(Mark {
                node: None,
                key: key.into(),
                content: false,
                kind: "small",
                text: text.into(),
                x: x + own / 2,
                y: 0,
                w: own,
                h,
            });
            x += own;
        }
        out
    }
}

/// One frame: its symbols and the centre of every part of its tree.
struct Sheet {
    marks: Vec<Mark>,
    centres: BTreeMap<Id, (i64, i64)>,
    names: Vec<String>,
}

fn tone_name(t: Tone) -> (&'static str, bool) {
    match t {
        Tone::Plain => ("plain", false),
        Tone::Op => ("op", false),
        Tone::OpNext => ("op", true),
        Tone::Value => ("value", false),
        Tone::Answer => ("answer", false),
    }
}

/// Names a frame's symbols after the frame before. A symbol of a part that
/// lasts keeps its name. A sign, bracket or bar whose part changed takes over
/// the name of the nearest one of its kind that would otherwise vanish.
fn name(marks: &[Mark], before: Option<(&Sheet, &Step)>, next: &mut u32) -> Vec<String> {
    let mut fresh = || {
        *next += 1;
        format!("s{next}")
    };
    let Some((old, step)) = before else {
        return marks.iter().map(|_| fresh()).collect();
    };
    let mut names: Vec<Option<String>> = vec![None; marks.len()];
    let mut taken = vec![false; old.marks.len()];
    for (i, m) in marks.iter().enumerate() {
        let same = |o: &Mark| o.key == m.key && o.node == m.node && o.text == m.text;
        if let Some(j) = old.marks.iter().position(same) {
            names[i] = Some(old.names[j].clone());
            taken[j] = true;
        }
    }
    let cancels = |m: &Mark| {
        m.node
            .is_some_and(|n| matches!(step.links.leave.get(&n), Some(Leave::Cancel(_))))
    };
    for (i, m) in marks.iter().enumerate() {
        if names[i].is_some() || m.content {
            continue;
        }
        let near = old
            .marks
            .iter()
            .enumerate()
            .filter(|(j, o)| !taken[*j] && !o.content && !cancels(o) && o.kind == m.kind && o.text == m.text)
            .min_by_key(|(_, o)| (o.x - m.x).abs() + (o.y - m.y).abs());
        if let Some((j, _)) = near {
            names[i] = Some(old.names[j].clone());
            taken[j] = true;
        }
    }
    names.into_iter().map(|n| n.unwrap_or_else(&mut fresh)).collect()
}

fn mean(points: &[(i64, i64)]) -> Option<(i64, i64)> {
    let n = points.len() as i64;
    if n == 0 {
        return None;
    }
    let sum = points.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    Some((sum.0 / n, sum.1 / n))
}

fn boxed(glyphs: &[Glyph], pad: i64) -> Glyph {
    let edge = |f: fn(&Glyph) -> i64| glyphs.iter().map(f);
    let left = edge(|g| g.x - g.w / 2).min().unwrap_or(0);
    let right = edge(|g| g.x + g.w / 2).max().unwrap_or(0);
    let top = edge(|g| g.y - g.h / 2).min().unwrap_or(0);
    let bottom = edge(|g| g.y + g.h / 2).max().unwrap_or(0);
    Glyph {
        id: "box".into(),
        kind: "box",
        text: String::new(),
        tone: "answer",
        late: false,
        x: (left + right) / 2,
        y: (top + bottom) / 2,
        w: right - left + pad * 2,
        h: bottom - top + pad * 2,
    }
}

/// Every step placed, with one stage size for the whole solution so that
/// nothing changes size on the way. `None` when a step is too long to show.
pub fn scene(steps: &[Step], s: &Stage) -> Option<Scene> {
    let setter = Setter { s };
    let all =
        |width: i64| -> Option<Vec<Piece>> { steps.iter().map(|p| setter.lines(&p.tree, width)).collect() };
    let pieces = all(s.line_width).or_else(|| all(s.widest))?;
    let widest = pieces.iter().map(|p| p.w).max().unwrap_or(0);
    let tallest = pieces.iter().map(|p| p.down).max().unwrap_or(0);
    let width = (widest + s.margin * 2).max(s.min_width);
    let height = (tallest + s.label_h + s.margin * 2).max(s.min_height);
    let middle = s.label_h + (height - s.label_h) / 2;

    let mut sheets: Vec<Sheet> = Vec::new();
    let mut next = 0;
    for (i, (piece, step)) in pieces.into_iter().zip(steps).enumerate() {
        let down = middle - piece.down / 2;
        let piece = piece.shifted(width / 2, down);
        let mut marks = setter.label(step.derived);
        for m in &mut marks {
            m.x += width / 2;
            m.y += s.label_h / 2 + s.box_pad / 2;
        }
        marks.extend(piece.marks);
        let before = i.checked_sub(1).map(|j| (&sheets[j], step));
        let names = name(&marks, before, &mut next);
        let centres = piece.centres.into_iter().map(|(id, x, y)| (id, (x, y))).collect();
        sheets.push(Sheet {
            marks,
            centres,
            names,
        });
    }

    let mut frames = Vec::new();
    for (i, (sheet, step)) in sheets.iter().zip(steps).enumerate() {
        let mut glyphs: Vec<Glyph> = Vec::new();
        for (m, id) in sheet.marks.iter().zip(&sheet.names) {
            let own = m.node.and_then(|n| step.tones.get(&n)).copied();
            let (tone, late) = match m.node {
                Some(_) if step.boxed => ("answer", false),
                _ => tone_name(own.unwrap_or(Tone::Plain)),
            };
            glyphs.push(Glyph {
                id: id.clone(),
                kind: m.kind,
                text: m.text.clone(),
                tone,
                late,
                x: m.x,
                y: m.y,
                w: m.w,
                h: m.h,
            });
        }
        if step.boxed {
            let math: Vec<Glyph> = glyphs
                .iter()
                .zip(&sheet.marks)
                .filter(|(_, m)| m.node.is_some())
                .map(|(g, _)| g.clone())
                .collect();
            glyphs.push(boxed(&math, s.box_pad));
        }
        let (mut enter, mut leave) = (BTreeMap::new(), Vec::new());
        if i > 0 {
            let old = &sheets[i - 1];
            for (m, id) in sheet.marks.iter().zip(&sheet.names) {
                if old.names.contains(id) {
                    continue;
                }
                // a part that lasts but is drawn another way, such as 1/2 as an
                // exponent and then in front, comes from its own old place
                let from = m.node.and_then(|n| {
                    let link = step.links.enter.get(&n).unwrap_or(&n);
                    old.centres.get(link)
                });
                enter.insert(id.clone(), from.copied().unwrap_or((m.x, m.y)));
            }
            for (m, id) in old.marks.iter().zip(&old.names) {
                if sheet.names.contains(id) {
                    continue;
                }
                let (to, how) = match m.node.and_then(|n| step.links.leave.get(&n)) {
                    Some(Leave::Into(t)) => (sheet.centres.get(t).copied(), "merge"),
                    Some(Leave::Cancel(ids)) => {
                        let shown = |o: &&Mark| o.node.is_some_and(|n| ids.contains(&n));
                        let points: Vec<(i64, i64)> =
                            old.marks.iter().filter(shown).map(|o| (o.x, o.y)).collect();
                        (mean(&points), "cancel")
                    }
                    None => (m.node.and_then(|n| sheet.centres.get(&n)).copied(), "merge"),
                };
                let (x, y) = to.unwrap_or((m.x, m.y));
                leave.push(Exit {
                    id: id.clone(),
                    x,
                    y,
                    how: if to.is_some() { how } else { "fade" },
                });
            }
            if step.boxed && !steps[i - 1].boxed {
                if let Some(b) = glyphs.last() {
                    enter.insert(b.id.clone(), (b.x, b.y));
                }
            }
        }
        frames.push(Placed { glyphs, enter, leave });
    }
    Some(Scene {
        width,
        height,
        frames,
    })
}
