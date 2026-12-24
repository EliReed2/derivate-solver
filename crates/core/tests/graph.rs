//! The curves, the point and its tangent line. Expected places are worked out
//! by hand from the window each test sets up.

use std::fs;
use std::path::Path;

use tool_core::check::measured_slope;
use tool_core::curve::{trace, Curve, Window};
use tool_core::expr::Expr;
use tool_core::graph::{arrow, home, panned, zoomed, Look, Plot, Point, PARTS};
use tool_core::num::Num;
use tool_core::parse::parse;
use tool_core::settings::{parse_stage, parse_strings, GraphSizes, Strings};
use tool_core::steps::solve;

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn strings() -> Strings {
    parse_strings(&read("data/strings.json")).unwrap()
}

fn sizes() -> GraphSizes {
    parse_stage(&read("data/stage.json")).unwrap().graph
}

fn both(typed: &str) -> (Expr, Expr) {
    let f = parse(typed).unwrap();
    let d = solve(&f).unwrap_or_else(|t| panic!("{typed}: {t:?}")).answer;
    (f, d)
}

/// From −4 to 4 both ways on 800 × 800: one unit of x is 1000 tenths.
fn square() -> Window {
    Window {
        x: Num::ZERO,
        y: Num::ZERO,
        half_x: Num::whole(4),
        half_y: Num::whole(4),
        width: 800,
        height: 800,
    }
}

fn drawn(typed: &str) -> Curve {
    trace(&[&parse(typed).unwrap()], square(), 160)
}

fn slope_drawn(typed: &str) -> Curve {
    let (f, d) = both(typed);
    trace(&[&f, &d], square(), 160)
}

/// The curve's height, in tenths, where it passes `x`.
fn height(c: &Curve, x: i64) -> Option<i64> {
    c.pieces.iter().flat_map(|p| p.windows(2)).find_map(|w| {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        (x0 <= x && x <= x1 && x0 < x1).then(|| y0 + (y1 - y0) * (x - x0) / (x1 - x0))
    })
}

/// The places in a path the page is given.
fn dots(path: &str) -> Vec<(i64, i64)> {
    let place = |s: &str| {
        let (x, y) = s.split_once(' ').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };
    path.split(['M', 'L'])
        .filter(|s| !s.is_empty())
        .map(place)
        .collect()
}

#[test]
fn x_squared_is_one_piece_through_the_right_places() {
    let c = drawn("x^2");
    assert_eq!(c.pieces.len(), 1);
    // x = 1 is 5000 across; its height 1 is 3000 down. x = 0 is 4000 and 4000.
    for (x, y) in [(5000, 3000), (3000, 3000), (4000, 4000), (5500, 1750)] {
        let got = height(&c, x).unwrap();
        assert!((got - y).abs() <= 15, "at {x}: {got}, not {y}");
    }
}

#[test]
fn one_over_x_has_two_pieces() {
    let c = drawn("1/x");
    assert_eq!(c.pieces.len(), 2);
    assert!(c.holes.is_empty());
    let end = c.pieces[0].last().unwrap().0;
    let start = c.pieces[1][0].0;
    assert!(
        end <= 4000 && start >= 4000 && start - end < 200,
        "{end} to {start}"
    );
}

#[test]
fn tan_breaks_at_each_quarter_turn() {
    // between −4 and 4: at −π/2 and π/2, about 1.5708 either side
    let c = drawn("tan(x)");
    assert_eq!(c.pieces.len(), 3);
    let breaks: Vec<i64> = c.pieces.windows(2).map(|p| p[1][0].0).collect();
    for (got, want) in breaks.iter().zip([2429, 5571]) {
        assert!((got - want).abs() <= 3, "{breaks:?}");
    }
}

#[test]
fn ln_is_drawn_only_right_of_zero() {
    let c = drawn("ln(x)");
    assert_eq!(c.pieces.len(), 1);
    assert!(c.pieces[0][0].0 >= 4000);
}

#[test]
fn ln_has_no_derivative_curve_left_of_zero() {
    // 1/x has values there, but ln(x) has none
    let c = slope_drawn("ln(x)");
    assert!(
        c.pieces.iter().flatten().all(|(x, _)| *x >= 4000),
        "{:?}",
        c.pieces[0][0]
    );
    assert!(height(&c, 6000).is_some());
    // and on the page: x = 0 is halfway across 4800 tenths
    let (f, d) = both("ln(x)");
    let lower = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).graphs();
    let places = dots(&lower.lower.unwrap().path);
    assert!(places.iter().all(|(x, _)| *x >= 2400), "{:?}", places[0]);
}

#[test]
fn a_steep_curve_is_not_broken() {
    for typed in ["200x^3", "x^20", "e^(9x)", "500sin(x)"] {
        assert_eq!(drawn(typed).pieces.len(), 1, "{typed}");
    }
}

#[test]
fn a_smooth_curve_whose_range_is_hard_to_find_is_not_broken() {
    for typed in [
        "1/(x^2 - x + 1)",
        "sqrt(x^2 - 2x + 1)",
        "ln(x^2 + x + 1)",
        "1/(2 + sin(x) cos(x))",
    ] {
        let c = drawn(typed);
        assert_eq!((c.pieces.len(), c.holes.len()), (1, 0), "{typed}");
    }
}

#[test]
fn a_single_missing_point_is_an_open_circle() {
    // (x^2 − 1)/(x − 1) runs along x + 1 with no value at 1, where it nears 2
    let c = drawn("(x^2 - 1)/(x - 1)");
    assert_eq!(c.holes.len(), 1);
    let (x, y) = c.holes[0];
    assert!((x - 5000).abs() <= 2 && (y - 2000).abs() <= 2, "{x}, {y}");
}

#[test]
fn a_corner_has_no_slope_at_its_point() {
    // sqrt(x^2) has slope −1 left of zero and 1 right of it
    let c = slope_drawn("sqrt(x^2)");
    assert_eq!(c.pieces.len(), 2);
    assert_eq!((height(&c, 2000), height(&c, 6000)), (Some(5000), Some(3000)));
    assert!(c.holes.is_empty());
}

#[test]
fn the_tangent_slope_is_the_height_of_the_lower_point() {
    // the slope the lower graph shows, against one measured on the curve
    let s = sizes();
    let cases = [
        "5",
        "x^2",
        "4x^3 - 2x^2 + 7x - 5",
        "1/x",
        "sqrt(x)",
        "(3x + 1)^2",
        "sin(x^2)",
        "e^(3x)",
        "ln(x^2 + 1)",
        "x^2 sin(x)",
        "x/(x + 1)",
        "tan(x)",
        "x e^(2x)",
        "sin(e^(3x))",
    ];
    for typed in cases {
        let (f, d) = both(typed);
        let plot = Plot::new(&f, Some(&d), PARTS, Look::default(), &s);
        for x in [-23_000, -7_000, 3_000, 10_000, 21_000] {
            let (_, slope) = plot.at(Point::at(x));
            let measured = measured_slope(&f, Num::ratio(x, PARTS));
            let (Some(slope), Some(measured)) = (slope, measured) else {
                continue;
            };
            let gap = slope.minus(measured).abs();
            let size = slope.abs().max(Num::whole(1));
            assert!(
                gap.less(size.times(Num::ratio(1, 1000))),
                "{typed} at {x}: {} and {}",
                slope.text(4),
                measured.text(4)
            );
        }
        // at 1 this one turns faster than a pixel, so no drawn line can follow it
        if typed == "sin(e^(3x))" {
            continue;
        }
        // the point on the lower graph lies on the lower curve
        let line = Curve {
            pieces: vec![dots(&plot.graphs().lower.unwrap().path)],
            holes: Vec::new(),
        };
        let shown = plot.shown(Point::at(PARTS), &strings());
        let lower = shown.lower.unwrap();
        let curve = height(&line, lower.x).unwrap();
        assert!((lower.y - curve).abs() <= 15, "{typed}: {} and {curve}", lower.y);
    }
}

#[test]
fn the_tangent_line_runs_through_the_point() {
    let s = sizes();
    for typed in ["x^2", "(3x + 1)^2", "sin(x)", "1/x", "x/10"] {
        let (f, d) = both(typed);
        let shown = Plot::new(&f, Some(&d), PARTS, Look::default(), &s).shown(Point::at(PARTS), &strings());
        let [x0, y0, x1, y1] = shown.tangent.unwrap();
        let p = shown.upper.unwrap();
        // the cross product of the two directions, against the line's length
        let off = (x1 - x0) * (p.y - y0) - (y1 - y0) * (p.x - x0);
        let long = (x1 - x0).abs() + (y1 - y0).abs();
        assert!(off.abs() <= long * 3, "{typed}: {off} for {long}");
    }
}

#[test]
fn sqrt_x_has_no_slope_at_zero() {
    let (f, d) = both("sqrt(x)");
    let s = sizes();
    let shown = Plot::new(&f, Some(&d), PARTS, Look::default(), &s).shown(Point::at(0), &strings());
    assert!(shown.upper.is_some() && shown.lower.is_none() && shown.tangent.is_none());
    assert_eq!(
        shown.words,
        "At x = 0, the function is 0. The curve has no slope here, so there is no tangent line."
    );
    let left = Plot::new(&f, Some(&d), PARTS, Look::default(), &s).shown(Point::at(-PARTS), &strings());
    assert!(left.upper.is_none());
    assert_eq!(
        left.words,
        "At x = −1, the function has no value, so there is no point on the curve."
    );
}

#[test]
fn a_formula_with_no_value_is_not_called_a_missing_slope() {
    // sqrt(x^4) is x^2, flat at zero, but 4x^3/(2 sqrt(x^4)) has no value there
    let (f, d) = both("sqrt(x^4)");
    let shown = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).shown(Point::at(0), &strings());
    if shown.lower.is_none() {
        assert!(shown.words.contains("formula has no value"), "{}", shown.words);
    }
}

#[test]
fn the_words_give_the_point_its_value_and_its_slope() {
    let (f, d) = both("(3x + 1)^2");
    let shown = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).shown(Point::at(PARTS), &strings());
    assert_eq!(shown.words, "At x = 1, the function is 16 and the slope is 24.");
}

#[test]
fn tracing_keeps_what_the_point_has_passed() {
    let mut p = Point::at(PARTS);
    for x in [2 * PARTS, 0, PARTS] {
        p.move_to(x);
    }
    assert_eq!((p.x, p.least, p.most), (PARTS, 0, 2 * PARTS));
    let (f, d) = both("x^2");
    let shown = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).shown(p, &strings());
    // 480 wide for 8 units: x = 0 is at 240, and 2 units are 120, in tenths
    assert_eq!(shown.traced, [2400, 1200]);
}

#[test]
fn a_place_on_the_graph_becomes_an_x() {
    let (f, d) = both("x^2");
    let s = sizes();
    let plot = Plot::new(&f, Some(&d), PARTS, Look::default(), &s);
    // three quarters along −4 to 4 is 2, however wide the graph is drawn
    assert_eq!(plot.x_at(360, 480, 0), Some(2 * PARTS));
    assert_eq!(plot.x_at(225, 300, 0), Some(2 * PARTS));
    // past the edge is the edge
    assert_eq!(plot.x_at(900, 480, 0), Some(4 * PARTS));
    // 0.02 at a time: 1/480 along is x = −3.9833, which reads as −3.98
    assert_eq!(plot.x_at(1, 480, 0), Some(-39_800));
}

#[test]
fn an_arrow_key_moves_a_tenth_and_less_when_zoomed_in() {
    let s = sizes();
    assert_eq!((arrow(&s, 0), arrow(&s, 1), arrow(&s, -1)), (1000, 500, 2000));
}

#[test]
fn zoom_keeps_the_point_where_it_is() {
    let (f, d) = both("(3x + 1)^2");
    let s = sizes();
    let p = Point::at(PARTS);
    let place = |look: Look| {
        let shown = Plot::new(&f, Some(&d), PARTS, look, &s).shown(p, &strings());
        let (u, l) = (shown.upper.unwrap(), shown.lower.unwrap());
        [u.x, u.y, l.x, l.y]
    };
    let first = Look::default();
    let near = zoomed(&f, Some(&d), PARTS, first, p, &s, 1);
    assert_eq!(near.zoom, 1);
    for (a, b) in place(first).iter().zip(place(near)) {
        assert!((a - b).abs() <= 3, "{a} became {b}");
    }
    let back = zoomed(&f, Some(&d), PARTS, near, p, &s, -1);
    assert!(
        (back.x - first.x).abs() <= 2 && (back.upper - first.upper).abs() <= 2,
        "{back:?}"
    );
}

#[test]
fn a_view_moves_by_half_of_what_it_shows() {
    let look = panned(Look::default(), PARTS / 2, 0, 0);
    let (f, d) = both("x^2");
    let s = sizes();
    // the middle was 0; half of the half width of 4 further right is 2
    let plot = Plot::new(&f, Some(&d), PARTS, look, &s);
    assert_eq!(plot.x_at(240, 480, 0), Some(2 * PARTS));
    // zoomed in once, half of what shows is half as far
    let near = Look {
        zoom: 1,
        ..Look::default()
    };
    assert_eq!(panned(near, PARTS / 2, 0, 0).x, PARTS / 4);
}

#[test]
fn the_point_starts_where_the_curve_has_a_slope() {
    let start = |typed: &str| {
        let (f, d) = both(typed);
        home(&f, Some(&d))
    };
    assert_eq!(start("x^2"), PARTS);
    // no value at 1, so it starts at 2
    assert_eq!(start("1/(x - 1)"), 2 * PARTS);
    // a value at 1 but no slope there
    assert_eq!(start("sqrt(x - 1)"), 2 * PARTS);
}

#[test]
fn ticks_are_round_numbers_about_a_finger_apart() {
    let (f, d) = both("x^2");
    let graphs = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).graphs();
    let labels: Vec<&str> = graphs.upper.across.iter().map(|t| t.label.as_str()).collect();
    // 480 units for 8: 60 a unit is under the 64 asked for, so every 2; the
    // two at the very edge have a line but no label
    assert_eq!(labels, ["", "−2", "0", "2", ""]);
    let at: Vec<i64> = graphs.upper.across.iter().map(|t| t.at).collect();
    assert_eq!(at, [0, 1200, 2400, 3600, 4800]);
    let lower = graphs.lower.unwrap();
    assert_eq!(lower.across, graphs.upper.across);
    assert_eq!(graphs.upper.zero_x, Some(2400));
}

#[test]
fn a_spike_does_not_flatten_the_rest_and_a_wave_is_shown_whole() {
    let tallest = |typed: &str, derived: bool| {
        let (f, d) = both(typed);
        let graphs = Plot::new(&f, Some(&d), PARTS, Look::default(), &sizes()).graphs();
        let sheet = if derived {
            graphs.lower.unwrap()
        } else {
            graphs.upper
        };
        sheet.up.iter().map(|t| t.label.clone()).collect::<Vec<_>>()
    };
    // 1/(x + 1)^2 passes 100 near −1; away from there it is under 10
    let spike = tallest("x/(x + 1)", true);
    assert!(
        spike.iter().all(|l| !l.contains("0") || l == "0" || l == "10"),
        "{spike:?}"
    );
    // cos goes from −1 to 1, so both lines are on the graph
    let wave = tallest("cos(x)", false);
    assert!(
        wave.contains(&"−1".to_string()) && wave.contains(&"1".to_string()),
        "{wave:?}"
    );
}
