//! The two graphs: what part of the plane they show, the point the student
//! moves, its tangent line, and the same in words. The page sends raw
//! pixels; this file turns them into x (DE-Q15).

use serde::{Deserialize, Serialize};

use crate::curve::{path, trace, Curve, Window};
use crate::eval::value;
use crate::expr::Expr;
use crate::num::Num;
use crate::settings::{fill, GraphSizes, Strings};

/// x is kept as a whole number of these parts of 1, so that a point stays
/// where it was put.
pub const PARTS: i64 = 10_000;
/// How far out, and how far in, the view can go. Each zoom is a doubling.
pub const ZOOM_OUT: i64 = -3;
pub const ZOOM_IN: i64 = 5;
/// The point and the view stay within this many parts of zero.
const FARTHEST: i64 = 200 * PARTS;

/// In tenths: how near the edge a line may be and still have a label.
const EDGE: i64 = 200;

/// What the student has done to the view, on top of the view the function
/// starts with. Moves are in parts of the starting half width and height.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub zoom: i64,
    pub x: i64,
    pub upper: i64,
    pub lower: i64,
}

/// The point, and how far left and right it has been.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i64,
    pub least: i64,
    pub most: i64,
}

impl Point {
    pub fn at(x: i64) -> Point {
        Point { x, least: x, most: x }
    }

    pub fn move_to(&mut self, x: i64) {
        self.x = x.clamp(-FARTHEST, FARTHEST);
        self.least = self.least.min(self.x);
        self.most = self.most.max(self.x);
    }

    fn num(self) -> Num {
        Num::ratio(self.x, PARTS)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tick {
    pub at: i64,
    pub label: String,
}

/// One graph as the page draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sheet {
    pub path: String,
    pub holes: Vec<(i64, i64)>,
    pub across: Vec<Tick>,
    pub up: Vec<Tick>,
    /// Where the lines x = 0 and y = 0 are, when they are in view.
    pub zero_x: Option<i64>,
    pub zero_y: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Graphs {
    /// In tenths, like every place on the graph.
    pub width: i64,
    pub height: i64,
    pub upper: Sheet,
    /// Missing when no derivative was found.
    pub lower: Option<Sheet>,
}

/// A marker. One outside the view waits at the edge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marker {
    pub x: i64,
    pub y: i64,
    pub outside: bool,
}

/// Everything that changes when the point moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// Where the point is across the graph, even where there is no value.
    pub x: i64,
    pub upper: Option<Marker>,
    pub lower: Option<Marker>,
    /// The tangent line, from end to end.
    pub tangent: Option<[i64; 4]>,
    /// The part of the lower curve the point has passed: left edge and width.
    pub traced: [i64; 2],
    pub words: String,
}

/// A function, its derivative, and the view they start with.
pub struct Plot<'a> {
    f: &'a Expr,
    d: Option<&'a Expr>,
    sizes: &'a GraphSizes,
    upper: Window,
    lower: Window,
}

fn middle_values(all: &[&Expr], point: Num, sizes: &GraphSizes) -> Option<(Num, Num)> {
    let at = |x: Num| {
        let mut y = None;
        for e in all {
            y = value(e, x);
            y?;
        }
        y
    };
    let half = Num::whole(sizes.half_x).half();
    let n = 80;
    // between simple numbers, like the places of the curve
    let place = |i: i64| Num::ratio(i * 14 - n * 7 + 1, n * 7).times(half);
    let mut seen: Vec<Num> = (0..=n).filter_map(|i| at(place(i))).collect();
    if seen.is_empty() {
        seen = (0..=n)
            .filter_map(|i| at(place(i).times(Num::whole(4))))
            .collect();
    }
    // a sixth is left off at each end, so that a spike does not flatten the rest
    seen.sort_by(|a, b| a.compare(*b));
    let cut = seen.len() / 6;
    let (mut lo, mut hi) = (*seen.get(cut)?, *seen.get(seen.len() - 1 - cut)?);
    // a curve that stays near these heights all the way across is shown whole
    let all: Vec<Num> = (0..=n)
        .filter_map(|i| at(place(i).times(Num::whole(2))))
        .collect();
    let least = all.iter().copied().fold(lo, Num::min);
    let most = all.iter().copied().fold(hi, Num::max);
    if !hi.minus(lo).times(Num::whole(3)).less(most.minus(least)) {
        (lo, hi) = (least, most);
    }
    for v in [Some(Num::ZERO), at(point)].into_iter().flatten() {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    Some((lo, hi))
}

fn first_window(all: &[&Expr], point: Num, sizes: &GraphSizes) -> Window {
    let (lo, hi) = middle_values(all, point, sizes).unwrap_or((Num::ZERO, Num::ZERO));
    let (lo, hi) = if lo == hi {
        (Num::whole(-1), Num::whole(1))
    } else {
        (lo, hi)
    };
    Window {
        x: Num::ZERO,
        y: lo.plus(hi).half(),
        half_x: Num::whole(sizes.half_x),
        half_y: hi.minus(lo).times(Num::ratio(13, 20)),
        width: sizes.width,
        height: sizes.height,
    }
}

fn looked(first: Window, look: Look, up: i64) -> Window {
    let scale = Num::two_to(-look.zoom);
    Window {
        x: first.x.plus(first.half_x.times(Num::ratio(look.x, PARTS))),
        y: first.y.plus(first.half_y.times(Num::ratio(up, PARTS))),
        half_x: first.half_x.times(scale),
        half_y: first.half_y.times(scale),
        ..first
    }
}

/// Lines at round numbers, at least `gap` units apart, in tenths.
fn ticks(middle: Num, half: Num, size: i64, gap: i64, place: impl Fn(Num) -> Option<i64>) -> Vec<Tick> {
    // a label at the edge would be cut off, or meet the other axis's labels
    let clear = EDGE..=size * 10 - EDGE * 5 / 4;
    let Some(least) = half.times(Num::whole(gap * 2)).over(Num::whole(size)) else {
        return Vec::new();
    };
    // 1, 2 or 5 times a power of ten
    let ten = |n: i64| {
        let mut out = Num::whole(1);
        for _ in 0..n.abs() {
            out = out.times(Num::whole(10));
        }
        if n < 0 {
            Num::whole(1).over(out).unwrap_or(out)
        } else {
            out
        }
    };
    let mut step = None;
    'search: for n in -9..=30 {
        for m in [1, 2, 5] {
            let s = ten(n).times(Num::whole(m));
            if !s.less(least) {
                step = Some((s, n));
                break 'search;
            }
        }
    }
    let Some((step, n)) = step else { return Vec::new() };
    let places = if n < 0 { (-n) as u32 } else { 0 };
    let first = middle.minus(half).over(step).and_then(Num::floor).unwrap_or(0);
    (first..first + size / gap * 3 + 3)
        .filter_map(|k| {
            let v = step.times(Num::whole(k));
            let at = place(v)?;
            (at >= 0 && at <= size * 10).then(|| Tick {
                at,
                label: if clear.contains(&at) {
                    v.text(places)
                } else {
                    String::new()
                },
            })
        })
        .collect()
}

fn sheet(curve: &Curve, w: &Window, gap: i64) -> Sheet {
    let within = |v: Option<i64>, size: i64| v.filter(|v| *v >= 0 && *v <= size * 10);
    Sheet {
        path: path(curve),
        holes: curve.holes.clone(),
        across: ticks(w.x, w.half_x, w.width, gap, |v| w.across(v)),
        up: ticks(w.y, w.half_y, w.height, gap * 3 / 4, |v| w.down(v)),
        zero_x: within(w.across(Num::ZERO), w.width),
        zero_y: within(w.down(Num::ZERO), w.height),
    }
}

/// Whether the curve is smooth at x, asked of the curve itself: the slopes
/// just left and just right agree.
fn smooth_at(f: &Expr, x: Num) -> bool {
    let h = Num::two_to(-20);
    let side = |to: Num| value(f, to)?.minus(value(f, x)?).over(to.minus(x));
    match (side(x.minus(h)), side(x.plus(h))) {
        (Some(a), Some(b)) => a.minus(b).abs().less(Num::ratio(1, 1000)),
        _ => false,
    }
}

impl<'a> Plot<'a> {
    pub fn new(f: &'a Expr, d: Option<&'a Expr>, home: i64, look: Look, sizes: &'a GraphSizes) -> Plot<'a> {
        let point = Num::ratio(home, PARTS);
        let upper = first_window(&[f], point, sizes);
        let lower = d.map_or(upper, |d| first_window(&[f, d], point, sizes));
        Plot {
            f,
            d,
            sizes,
            upper: looked(upper, look, look.upper),
            lower: looked(lower, look, look.lower),
        }
    }

    pub fn graphs(&self) -> Graphs {
        let s = self.sizes;
        Graphs {
            width: s.width * 10,
            height: s.height * 10,
            upper: sheet(&trace(&[self.f], self.upper, s.samples), &self.upper, s.tick_gap),
            lower: self.d.map(|d| {
                sheet(
                    &trace(&[self.f, d], self.lower, s.samples),
                    &self.lower,
                    s.tick_gap,
                )
            }),
        }
    }

    /// The function's value and slope at a point.
    pub fn at(&self, p: Point) -> (Option<Num>, Option<Num>) {
        let v = value(self.f, p.num());
        let slope = self.d.and_then(|d| value(d, p.num()));
        (v, v.and(slope))
    }

    fn marker(&self, w: &Window, x: Num, y: Num) -> Marker {
        let (right, bottom) = (w.width * 10, w.height * 10);
        let (px, py) = (w.across(x).unwrap_or(-1), w.down_near(y));
        Marker {
            x: px.clamp(0, right),
            y: py.clamp(0, bottom),
            outside: px < 0 || px > right || py < 0 || py > bottom,
        }
    }

    /// The tangent line, cut where it leaves the graph.
    fn tangent(&self, x: Num, y: Num, slope: Num) -> Option<[i64; 4]> {
        let w = &self.upper;
        let steep = w.half_y.less(slope.abs().times(w.half_x));
        let ends = |one: Num, half: Num| (one.minus(half), one.plus(half));
        if steep {
            let (low, high) = ends(w.y, w.half_y);
            let across = |to: Num| w.across(x.plus(to.minus(y).over(slope)?));
            Some([across(low)?, w.down(low)?, across(high)?, w.down(high)?])
        } else {
            let (left, right) = ends(w.x, w.half_x);
            let down = |to: Num| w.down(y.plus(slope.times(to.minus(x))));
            Some([w.across(left)?, down(left)?, w.across(right)?, down(right)?])
        }
    }

    pub fn shown(&self, p: Point, strings: &Strings) -> Shown {
        let (v, slope) = self.at(p);
        let x = p.num();
        let edge = |n: i64| {
            let at = self.lower.across(Num::ratio(n, PARTS));
            at.unwrap_or(0).clamp(0, self.lower.width * 10)
        };
        let text = |n: Option<Num>| n.map_or(String::new(), |n| n.text(3));
        let key = match (v, slope) {
            (Some(_), Some(_)) => "point_words",
            (None, _) => "point_no_value",
            _ if self.d.is_none() => "point_value",
            _ if smooth_at(self.f, x) => "point_no_formula",
            _ => "point_no_slope",
        };
        let values = [("x", x.text(4)), ("value", text(v)), ("slope", text(slope))];
        let values: Vec<(&str, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
        Shown {
            x: self.upper.across(x).unwrap_or(0).clamp(0, self.upper.width * 10),
            upper: v.map(|v| self.marker(&self.upper, x, v)),
            lower: slope.map(|s| self.marker(&self.lower, x, s)),
            tangent: v.zip(slope).and_then(|(v, s)| self.tangent(x, v, s)),
            traced: [edge(p.least), edge(p.most) - edge(p.least)],
            words: fill(&strings.text(key), &values),
        }
    }

    /// The x under a place that is `along` out of `size` across the graph,
    /// rounded to a number that reads well at this zoom.
    pub fn x_at(&self, along: i64, size: i64, zoom: i64) -> Option<i64> {
        let w = &self.upper;
        let along = along.clamp(0, size);
        let x = w
            .left()
            .plus(w.half_x.times(Num::ratio(along, 1)).over(Num::ratio(size, 2))?);
        let grain = grain(zoom);
        let steps = x.times(Num::whole(PARTS)).over(Num::whole(grain))?.round()?;
        Some(steps * grain)
    }
}

/// The smallest move of a dragged point: 0.02 at the first view.
fn grain(zoom: i64) -> i64 {
    let first = PARTS / 50;
    if zoom < 0 {
        first << -zoom
    } else {
        (first >> zoom).max(1)
    }
}

/// How far one press of an arrow key moves the point.
pub fn arrow(sizes: &GraphSizes, zoom: i64) -> i64 {
    let first = sizes.arrow_pixels * sizes.half_x * 2 * PARTS / sizes.width;
    if zoom < 0 {
        first << -zoom
    } else {
        (first >> zoom).max(1)
    }
}

/// Doubles or halves the view around the point, which stays where it is on
/// the screen.
pub fn zoomed(
    f: &Expr,
    d: Option<&Expr>,
    home: i64,
    look: Look,
    p: Point,
    sizes: &GraphSizes,
    by: i64,
) -> Look {
    let zoom = (look.zoom + by).clamp(ZOOM_OUT, ZOOM_IN);
    if zoom == look.zoom {
        return look;
    }
    let first = Plot::new(f, d, home, Look::default(), sizes);
    let (v, slope) = Plot::new(f, d, home, look, sizes).at(p);
    // the point's place in parts of the first view, from its middle
    let part = |to: Num, middle: Num, half: Num| {
        let n = to.minus(middle).over(half)?.times(Num::whole(PARTS)).round()?;
        (n.abs() < FARTHEST).then_some(n)
    };
    let toward = |now: i64, to: Option<i64>| match to {
        Some(to) if by > 0 => to + (now - to) / 2,
        Some(to) => to + (now - to) * 2,
        None => now,
    };
    let (u, l) = (first.upper, first.lower);
    Look {
        zoom,
        x: toward(look.x, part(p.num(), u.x, u.half_x)).clamp(-FARTHEST, FARTHEST),
        upper: toward(look.upper, v.and_then(|v| part(v, u.y, u.half_y))).clamp(-FARTHEST, FARTHEST),
        lower: toward(look.lower, slope.and_then(|s| part(s, l.y, l.half_y))).clamp(-FARTHEST, FARTHEST),
    }
}

/// Moves the view by `right` and `up`, in parts of the half width and height
/// that are showing.
pub fn panned(look: Look, right: i64, upper: i64, lower: i64) -> Look {
    let scaled = |n: i64| {
        if look.zoom < 0 {
            n << -look.zoom
        } else {
            n >> look.zoom
        }
    };
    let to = |now: i64, by: i64| (now + scaled(by)).clamp(-FARTHEST, FARTHEST);
    Look {
        zoom: look.zoom,
        x: to(look.x, right),
        upper: to(look.upper, upper),
        lower: to(look.lower, lower),
    }
}

/// Where the point starts: at 1, or the first simple place with a slope.
pub fn home(f: &Expr, d: Option<&Expr>) -> i64 {
    let halves = [2, 4, 1, -2, 6, -4, 3, 8, -1, -6];
    let fits = |n: &&i64| {
        let x = Num::ratio(**n, 2);
        value(f, x).is_some() && d.is_none_or(|d| value(d, x).is_some())
    };
    halves.iter().find(fits).map_or(PARTS, |n| n * PARTS / 2)
}
