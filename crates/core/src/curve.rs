//! The curve of a function inside a window, as pieces of line. Where the
//! function has no value the curve stops, and a place where one value is
//! missing is marked with an open circle. A gap is found from the range of
//! values between two points, not from how far apart the points are, so a
//! steep curve stays whole.

use crate::eval::{range, value};
use crate::expr::{Expr, Func, Node};
use crate::num::Num;

/// The part of the plane that a graph shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub x: Num,
    pub y: Num,
    pub half_x: Num,
    pub half_y: Num,
    pub width: i64,
    pub height: i64,
}

/// A place on the graph in tenths of its units, from the top left.
pub type Dot = (i64, i64);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Curve {
    pub pieces: Vec<Vec<Dot>>,
    /// Open circles: the curve comes to this place, but has no value there.
    pub holes: Vec<Dot>,
}

/// How often a step is halved in the search for the edge of a gap.
const DEEPEST: u32 = 12;
/// How often a step is halved to keep a steep curve smooth.
const SMOOTH: u32 = 6;
/// In tenths: how far apart two neighbouring points may be.
const FAR: i64 = 120;
/// In tenths: how far outside the graph a line still runs.
const OUTSIDE: i64 = 300;

impl Window {
    pub fn left(&self) -> Num {
        self.x.minus(self.half_x)
    }

    /// Tenths of a unit from the left edge.
    pub fn across(&self, x: Num) -> Option<i64> {
        self.tenths(x.minus(self.left()), self.half_x, self.width)
    }

    /// Tenths of a unit from the top edge.
    pub fn down(&self, y: Num) -> Option<i64> {
        self.tenths(self.y.plus(self.half_y).minus(y), self.half_y, self.height)
    }

    fn tenths(&self, from_edge: Num, half: Num, size: i64) -> Option<i64> {
        from_edge.times(Num::whole(size * 5)).over(half)?.round()
    }

    /// `down`, kept close to the graph however far away y is.
    pub fn down_near(&self, y: Num) -> i64 {
        let limit = self.height * 10 + OUTSIDE;
        self.down(y)
            .unwrap_or(if y.less(self.y) { limit } else { -OUTSIDE })
            .clamp(-OUTSIDE, limit)
    }
}

/// Every place in `e` that must not be zero.
fn bottoms(e: &Expr) -> Vec<Expr> {
    let mut out = Vec::new();
    for part in e.all() {
        match &part.node {
            Node::Quotient(_, b) => out.push((**b).clone()),
            Node::Power(b, n) if n.exact().is_some_and(|n| n.is_negative()) => out.push((**b).clone()),
            Node::Call(Func::Tan, a) => out.push(Expr {
                id: part.id,
                node: Node::Call(Func::Cos, a.clone()),
            }),
            _ => {}
        }
    }
    out
}

struct Tracer<'a> {
    /// The function drawn is the last; it is drawn where all have a value.
    all: &'a [&'a Expr],
    window: Window,
    out: Curve,
    line: Vec<Dot>,
}

#[derive(Clone, Copy)]
struct Place {
    x: Num,
    y: Option<Num>,
}

impl Tracer<'_> {
    fn at(&self, x: Num) -> Place {
        let mut y = None;
        for e in self.all {
            y = value(e, x);
            if y.is_none() {
                break;
            }
        }
        Place { x, y }
    }

    fn dot(&self, x: Num, y: Num) -> Dot {
        (self.window.across(x).unwrap_or(0), self.window.down_near(y))
    }

    fn put(&mut self, p: Place) {
        if let Some(y) = p.y {
            let dot = self.dot(p.x, y);
            if self.line.last() != Some(&dot) {
                self.line.push(dot);
            }
        }
    }

    fn stop(&mut self) {
        let line = std::mem::take(&mut self.line);
        if line.len() > 1 {
            self.out.pieces.push(line);
        }
    }

    fn whole(&self, a: Num, b: Num) -> bool {
        self.all.iter().all(|e| range(e, a, b).is_some())
    }

    /// Whether some value is truly missing between two very close places.
    fn missing(&self, a: Num, b: Num) -> bool {
        let crosses = |e: &Expr| {
            bottoms(e).iter().any(|c| match (value(c, a), value(c, b)) {
                (Some(p), Some(q)) => p.is_zero() || q.is_zero() || p.is_negative() != q.is_negative(),
                _ => true,
            })
        };
        // a gap at a simple number, such as 1 or 1/3, can be asked directly
        let simple = [1000, 720].iter().any(|n| {
            let near = a.plus(b).half().times(Num::whole(*n)).round();
            near.is_some_and(|k| {
                let x = Num::ratio(k, *n);
                !x.less(a) && !b.less(x) && self.at(x).y.is_none()
            })
        });
        simple || self.all.iter().any(|e| crosses(e))
    }

    /// Draws from `a`, which is already on the line, to `b`.
    fn go(&mut self, a: Place, b: Place, depth: u32) {
        let (ya, yb) = match (a.y, b.y) {
            (None, None) => return,
            (Some(p), Some(q)) => (p, q),
            _ if depth == DEEPEST => {
                self.stop();
                self.put(b);
                return;
            }
            _ => return self.halve(a, b, depth),
        };
        let (from, to) = (self.dot(a.x, ya), self.dot(b.x, yb));
        if self.whole(a.x, b.x) {
            if (from.1 - to.1).abs() > FAR && depth < SMOOTH {
                self.halve(a, b, depth);
            } else {
                self.put(b);
            }
        } else if depth < DEEPEST {
            self.halve(a, b, depth);
        } else {
            let seen = |d: Dot| d.1 >= 0 && d.1 <= self.window.height * 10;
            let meet = (from.1 - to.1).abs() <= 10 && seen(from) && seen(to);
            if !meet {
                self.stop();
            } else if self.missing(a.x, b.x) {
                self.stop();
                self.out.holes.push(from);
            }
            self.put(b);
        }
    }

    fn halve(&mut self, a: Place, b: Place, depth: u32) {
        let middle = self.at(a.x.plus(b.x).half());
        // one missing value right at the middle: go round it
        if a.y.is_some() && middle.y.is_none() && b.y.is_some() {
            let nudge = b.x.minus(a.x).times(Num::two_to(-10));
            let (l, r) = (self.at(middle.x.minus(nudge)), self.at(middle.x.plus(nudge)));
            if l.y.is_some() && r.y.is_some() && depth < DEEPEST {
                self.go(a, l, depth + 1);
                self.go(l, r, DEEPEST);
                self.go(r, b, depth + 1);
                return;
            }
        }
        self.go(a, middle, depth + 1);
        self.go(middle, b, depth + 1);
    }
}

/// The curve of the last function in `all`, drawn where every one of them has
/// a value: a derivative is drawn only where its function exists.
pub fn trace(all: &[&Expr], window: Window, samples: i64) -> Curve {
    let mut t = Tracer {
        all,
        window,
        out: Curve::default(),
        line: Vec::new(),
    };
    // the places fall between simple numbers, so that a gap at one of them
    // lies inside a step
    let place = |i: i64| {
        let along = Num::ratio(i * 2, samples).times(window.half_x);
        let shift = window.half_x.times(Num::ratio(1, samples * 7));
        window.left().minus(shift).plus(along)
    };
    let mut a = t.at(place(0));
    t.put(a);
    for i in 1..=samples + 1 {
        let b = t.at(place(i));
        t.go(a, b, 0);
        a = b;
    }
    t.stop();
    t.out
}

/// The curve as an SVG path, in tenths.
pub fn path(curve: &Curve) -> String {
    let mut out = String::new();
    for piece in &curve.pieces {
        for (i, (x, y)) in piece.iter().enumerate() {
            out.push(if i == 0 { 'M' } else { 'L' });
            out.push_str(&format!("{x} {y}"));
        }
    }
    out
}
