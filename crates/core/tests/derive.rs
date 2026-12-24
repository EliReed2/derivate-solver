//! The derivatives, against answers worked out by hand (PLAN.md) and against
//! this file's own floating-point arithmetic, which shares nothing with the
//! core's.

use std::collections::BTreeSet;

use tool_core::check::Fault;
use tool_core::expr::{Expr, Func, Node};
use tool_core::links::{shows_content, Leave};
use tool_core::parse::parse;
use tool_core::rules::{rule_for, Rule};
use tool_core::simplify::Family;
use tool_core::steps::{solve, solve_with, Kind, Solution, Trouble};

fn solved(typed: &str) -> Solution {
    let f = parse(typed).unwrap_or_else(|r| panic!("{typed}: {r:?}"));
    solve(&f).unwrap_or_else(|t| panic!("{typed}: {t:?}"))
}

fn lines(typed: &str) -> Vec<String> {
    solved(typed).steps.iter().map(|s| s.tree.text()).collect()
}

/// This file's own evaluator. A derivative still to do is measured.
fn value(e: &Expr, x: f64) -> f64 {
    let v = |a: &Expr| value(a, x);
    match &e.node {
        Node::Num(f) => f.num() as f64 / f.den() as f64,
        Node::X => x,
        Node::E => std::f64::consts::E,
        Node::Sum(t) => t.iter().map(v).sum(),
        Node::Product(t) => t.iter().map(v).product(),
        Node::Quotient(a, b) => v(a) / v(b),
        Node::Power(b, n) => {
            let n = match &n.node {
                Node::Num(f) => *f,
                _ => n.exact().expect("a constant exponent"),
            };
            let base = v(b);
            if base < 0.0 && n.den() % 2 == 1 {
                let size = base.abs().powf(n.num() as f64 / n.den() as f64);
                if n.num() % 2 == 0 {
                    size
                } else {
                    -size
                }
            } else {
                base.powf(n.num() as f64 / n.den() as f64)
            }
        }
        Node::Exp(a) => v(a).exp(),
        Node::Sqrt(a) => v(a).sqrt(),
        Node::Neg(a) => -v(a),
        Node::Call(Func::Sin, a) => v(a).sin(),
        Node::Call(Func::Cos, a) => v(a).cos(),
        Node::Call(Func::Tan, a) => v(a).tan(),
        Node::Call(Func::Ln, a) => v(a).ln(),
        Node::Prime(a) => {
            // two central differences, combined to cancel the largest error
            let d = |h: f64| (value(a, x + h) - value(a, x - h)) / (2.0 * h);
            let h = 1e-3 * x.abs().max(0.1);
            let (wide, narrow) = (d(h), d(h / 2.0));
            // too wild between the two points to measure
            if (wide - narrow).abs() > 0.01 * narrow.abs().max(0.1) {
                return f64::NAN;
            }
            (4.0 * narrow - wide) / 3.0
        }
    }
}

const PLACES: [f64; 6] = [0.37, 0.81, 1.3, 2.2, -0.45, -1.7];

/// Where both have a value, they agree.
fn assert_equal(a: &Expr, b: &Expr, what: &str) -> usize {
    let mut seen = 0;
    for x in PLACES {
        let (p, q) = (value(a, x), value(b, x));
        if !p.is_finite() || !q.is_finite() || p.abs().max(q.abs()) > 1e8 {
            continue;
        }
        let rough = if a.has_prime() || b.has_prime() {
            2e-4
        } else {
            1e-8
        };
        assert!(
            (p - q).abs() <= rough * (1.0 + p.abs().max(q.abs())),
            "{what} at {x}: {} is {p}, {} is {q}",
            a.text(),
            b.text()
        );
        seen += 1;
    }
    seen
}

/// Functions of every kind the brief accepts, alone and combined.
fn sweep() -> Vec<String> {
    let mut out: Vec<String> = [
        "5",
        "x",
        "-x",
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
        "sin(x)/cos(x)",
        "cos(x)/sin(x)",
        "(x + 1)^2 (x + 2)^3",
        "x^2/(x + 1)^2",
        "x/e^x",
        "ln(x)/x",
        "x sqrt(x)",
        "sqrt(x^2)",
        "sqrt(x^2 + 1)",
        "x^(3/2)",
        "x^(1/3)",
        "1/(x^2 + 1)",
        "3/(2x)",
        "(x^2 + 1)/3",
        "sin(x)^2 + cos(x)^2",
        "e^x e^x",
        "(e^x)^2",
        "ln(2) x^3",
        "e^2 x",
        "x^2 - (x + sin(x))",
        "sin(x) cos(x) e^x",
        "tan(3x)",
        "ln(sin(x))",
        "e^(-x^2)",
        "x^-3 + 2x^(-1/2)",
        "(1/2)x^2 - x/3",
        "sqrt(4x)",
        "((x^2 + 1)^3 + 1)^2",
        "2(x + 1)/5",
        "(2x)^3",
        "sin(2)x",
        "x^1 + x^0",
        "sin(cos(tan(x)))",
        "x*-2",
        "(x - x) + x",
        "0x",
        "x^2/x",
        "(x^2 + 2x)/2",
        "sqrt(sqrt(x))",
        "x/sqrt(x)",
        "1/ln(x)",
        "1/(1 + e^(-x))",
        "-(x + 1)^2",
        "5 - 3cos(2x)",
        "x ln(x) - x",
        "(x^2 - 1)/(x^2 + 1)",
        "(2x + 3x)^2",
    ]
    .map(String::from)
    .to_vec();
    let parts = [
        "x", "3x + 1", "x^2", "sin(x)", "e^(2x)", "ln(x)", "sqrt(x)", "1/x", "-2x", "tan(x)", "4",
    ];
    for a in parts {
        for b in parts {
            for joined in [
                format!("({a})({b})"),
                format!("({a})/({b})"),
                format!("({a}) - ({b})"),
            ] {
                out.push(joined);
            }
        }
        for outer in ["sin", "cos", "tan", "ln", "sqrt"] {
            out.push(format!("{outer}({a})"));
        }
        for n in ["2", "3", "(-2)", "(1/2)", "(2/3)"] {
            out.push(format!("({a})^{n}"));
        }
        out.push(format!("e^({a})"));
    }
    out
}

#[test]
fn the_answer_table_in_your_exact_form() {
    for (typed, answer) in [
        ("5", "0"),
        ("x^2", "2x"),
        ("4x^3 - 2x^2 + 7x - 5", "12x^2 − 4x + 7"),
        ("1/x", "−1/x^2"),
        ("sqrt(x)", "1/(2 sqrt(x))"),
        ("(3x + 1)^2", "6(3x + 1)"),
        ("sin(x^2)", "2x cos(x^2)"),
        ("e^(3x)", "3e^(3x)"),
        ("ln(x^2 + 1)", "2x/(x^2 + 1)"),
        ("x^2 sin(x)", "2x sin(x) + x^2 cos(x)"),
        ("x/(x + 1)", "1/(x + 1)^2"),
        ("tan(x)", "1/cos(x)^2"),
        ("x e^(2x)", "(2x + 1)e^(2x)"),
        ("sin(e^(3x))", "3e^(3x) cos(e^(3x))"),
    ] {
        assert_eq!(solved(typed).answer.text(), answer, "{typed}");
    }
}

#[test]
fn more_answers_worked_out_by_hand() {
    for (typed, answer) in [
        ("sin(x)/cos(x)", "1/cos(x)^2"),
        ("cos(x)/sin(x)", "−1/sin(x)^2"),
        ("x/e^x", "(−x + 1)/e^x"),
        ("ln(x)/x", "(1 − ln(x))/x^2"),
        ("1/(x^2 + 1)", "−2x/(x^2 + 1)^2"),
        ("x^2/(x + 1)^2", "2x/(x + 1)^3"),
        ("(x^2 + 2x)/2", "x + 1"),
        ("x ln(x) - x", "ln(x)"),
        ("sqrt(x^2 + 1)", "x/sqrt(x^2 + 1)"),
        ("e^x e^x", "2e^(2x)"),
        ("x^(3/2)", "(3/2) sqrt(x)"),
    ] {
        assert_eq!(solved(typed).answer.text(), answer, "{typed}");
    }
}

#[test]
fn every_step_keeps_the_value() {
    let mut compared = 0;
    for typed in sweep() {
        let f = parse(&typed).unwrap_or_else(|r| panic!("{typed}: {r:?}"));
        let s = match solve(&f) {
            Ok(s) => s,
            // ln(-2x) and the like have values, but some have none anywhere
            Err(Trouble::Check(Fault::NoPlace)) => continue,
            Err(t) => panic!("{typed}: {t:?}"),
        };
        for w in s.steps.windows(2) {
            if w[0].derived == w[1].derived {
                compared += assert_equal(&w[0].tree, &w[1].tree, &typed);
            }
        }
        for p in &s.steps {
            for l in &p.small {
                for w in l.parts.windows(2) {
                    assert_equal(&w[0], &w[1], &format!("{typed}, smaller step {}", l.key));
                }
            }
        }
        // and the answer is the slope of what was typed
        let prime = Expr {
            id: 0,
            node: Node::Prime(f.into()),
        };
        assert_equal(&prime, &s.answer, &typed);
    }
    assert!(compared > 2000, "only {compared} values compared");
}

#[test]
fn three_x_plus_one_squared_has_your_five_steps() {
    let s = solved("(3x + 1)^2");
    let kinds: Vec<Kind> = s.steps.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        [
            Kind::Start,
            Kind::Spot(Rule::ChainPower),
            Kind::Rule(Rule::ChainPower),
            Kind::Rule(Rule::Linear),
            Kind::Algebra(Family::Multiply),
            Kind::WhyMultiply,
            Kind::Check,
        ]
    );
    assert_eq!(
        lines("(3x + 1)^2")[1..5],
        [
            "(3x + 1)^2",
            "2(3x + 1) · (3x + 1)′",
            "2(3x + 1) · 3",
            "6(3x + 1)"
        ]
    );
}

#[test]
fn x_squared_sin_x_does_the_first_factor_first() {
    assert_eq!(
        lines("x^2 sin(x)")[2..5],
        [
            "(x^2)′ sin(x) + x^2 · (sin(x))′",
            "2x sin(x) + x^2 · (sin(x))′",
            "2x sin(x) + x^2 cos(x)"
        ]
    );
}

#[test]
fn a_quotient_multiplies_out_then_cancels() {
    assert_eq!(
        lines("x/(x + 1)")[2..7],
        [
            "((x)′(x + 1) − x · (x + 1)′)/(x + 1)^2",
            "(1 · (x + 1) − x · (x + 1)′)/(x + 1)^2",
            "(1 · (x + 1) − x · 1)/(x + 1)^2",
            "(x + 1 − x)/(x + 1)^2",
            "1/(x + 1)^2"
        ]
    );
}

#[test]
fn the_rule_for_each_structure() {
    for (typed, rule) in [
        ("5", Rule::Constant),
        ("ln(2)", Rule::Constant),
        ("x", Rule::Line),
        ("x^2", Rule::Power),
        ("5x^2", Rule::Term),
        ("5sin(x)", Rule::Multiple),
        ("sin(x)/5", Rule::Divided),
        ("4x^3 - 2x^2 + 7x - 5", Rule::Sum),
        ("1/x", Rule::Rewrite),
        ("1/(x^2 + 1)", Rule::Rewrite),
        ("sqrt(x)", Rule::Rewrite),
        ("(3x + 1)^2", Rule::ChainPower),
        ("sin(x^2)", Rule::Chain),
        ("e^(3x)", Rule::Chain),
        ("ln(x^2 + 1)", Rule::Chain),
        ("x^2 sin(x)", Rule::Product),
        ("x/(x + 1)", Rule::Quotient),
        ("tan(x)", Rule::Known),
        ("x e^(2x)", Rule::Product),
        ("-x^2", Rule::Power),
    ] {
        assert_eq!(rule_for(&parse(typed).unwrap(), false), rule, "{typed}");
    }
}

#[test]
fn sqrt_of_x_squared_is_not_x() {
    let answer = solved("sqrt(x^2)").answer;
    assert_eq!(answer.text(), "x/sqrt(x^2)");
    assert_eq!(value(&answer, -2.0), -1.0);
}

#[test]
fn the_check_for_three_x_plus_one_squared_is_24_at_1() {
    let c = solved("(3x + 1)^2").checked;
    assert_eq!(
        (
            c.at.text().as_str(),
            c.slope.as_str(),
            c.measured.as_str(),
            c.exact
        ),
        ("1", "24", "24", true)
    );
    let c = solved("x^2 sin(x)").checked;
    // 2 sin(1) + cos(1) = 2.2232...
    assert_eq!((c.slope.as_str(), c.exact), ("2.223", false));
}

#[test]
fn an_answer_that_fails_the_check_is_not_shown() {
    let f = parse("(3x + 1)^2").unwrap();
    let spoiled = solve_with(&f, |_| parse("6(3x + 2)").unwrap());
    assert_eq!(spoiled.unwrap_err(), Trouble::Check(Fault::Disagrees));
}

#[test]
fn a_function_with_no_values_is_refused() {
    let f = parse("sqrt(-x^2 - 1)").unwrap();
    assert_eq!(solve(&f).unwrap_err(), Trouble::Check(Fault::NoPlace));
}

#[test]
fn no_id_is_used_twice_and_each_symbol_says_where_it_goes() {
    for typed in sweep() {
        let Ok(s) = solve(&parse(&typed).unwrap()) else {
            continue;
        };
        for p in &s.steps {
            let ids = p.tree.ids();
            let once: BTreeSet<_> = ids.iter().collect();
            assert_eq!(ids.len(), once.len(), "{typed}: {} repeats an id", p.tree.text());
        }
        for w in s.steps.windows(2) {
            let (a, b, l) = (&w[0].tree, &w[1].tree, &w[1].links);
            for e in b.all().into_iter().filter(|e| shows_content(e)) {
                match a.find(e.id) {
                    // a symbol keeps its text for life
                    Some(old) => assert!(
                        old.node == e.node || old.children().len() == 1 && old.same_symbol(e),
                        "{typed}: {} became {}",
                        old.text(),
                        e.text()
                    ),
                    None => {
                        let from = l.enter.get(&e.id);
                        assert!(
                            from.is_some_and(|f| a.find(*f).is_some()),
                            "{typed}: {} appears",
                            e.text()
                        );
                    }
                }
            }
            for e in a.all().into_iter().filter(|e| shows_content(e)) {
                if b.find(e.id).is_none() {
                    let there = match l.leave.get(&e.id) {
                        Some(Leave::Into(t)) => b.find(*t).is_some(),
                        Some(Leave::Cancel(v)) => v.iter().all(|i| a.find(*i).is_some()),
                        None => false,
                    };
                    assert!(there, "{typed}: {} vanishes", e.text());
                }
            }
        }
    }
}

#[test]
fn the_2_and_the_3_merge_into_the_6() {
    let s = solved("(3x + 1)^2");
    let (before, step) = (&s.steps[3].tree, &s.steps[4]);
    let number =
        |t: &Expr, n: i64| -> Vec<u32> { t.all().iter().filter(|e| e.is_num(n)).map(|e| e.id).collect() };
    let six = number(&step.tree, 6)[0];
    let two = number(before, 2)[0];
    let three = *number(before, 3).last().unwrap();
    assert_eq!(step.links.leave.get(&two), Some(&Leave::Into(six)));
    assert_eq!(step.links.leave.get(&three), Some(&Leave::Into(six)));
    // (3x + 1) stays whole
    let inside = |t: &Expr| t.all().into_iter().find(|e| e.text() == "3x + 1").unwrap().ids();
    assert_eq!(inside(before), inside(&step.tree));
}

#[test]
fn x_and_minus_x_cancel_with_each_other() {
    let s = solved("x/(x + 1)");
    let step = s.steps.iter().find(|p| p.kind == Kind::TermsCancel).unwrap();
    let pairs = step
        .links
        .leave
        .values()
        .filter(|l| matches!(l, Leave::Cancel(_)))
        .count();
    assert_eq!(pairs, 3, "x, the minus sign and x");
}

#[test]
fn every_step_with_algebra_has_smaller_steps() {
    for typed in sweep() {
        let Ok(s) = solve(&parse(&typed).unwrap()) else {
            continue;
        };
        for p in &s.steps {
            let algebra = matches!(
                p.kind,
                Kind::Algebra(_)
                    | Kind::TermsCancel
                    | Kind::Rewrite
                    | Kind::Rule(Rule::Power | Rule::ChainPower | Rule::Term | Rule::Linear)
            );
            assert_eq!(algebra, !p.small.is_empty(), "{typed}: {:?}", p.kind);
        }
    }
}

#[test]
fn odd_input_never_crashes() {
    let bits = [
        "x", "3", "-", "+", "*", "/", "^", "(", ")", "sin", "e", "ln(", " ", "=", "0", "y", "sqrt(",
    ];
    let mut count = 0;
    for a in bits {
        for b in bits {
            for c in bits {
                for d in bits {
                    if let Ok(f) = parse(&format!("{a}{b}{c}{d}")) {
                        let _ = solve(&f);
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 17usize.pow(4));
    for odd in [
        "𝒙",
        "x²³",
        "((((((((((((((((((((x",
        "💡",
        "\n",
        "x^",
        "^x",
        "1e5",
        "x''",
    ] {
        let _ = parse(odd);
    }
}

#[test]
fn the_smaller_step_of_a_multiplication_is_about_its_numbers() {
    let s = solved("(3x + 1)^2");
    let parts: Vec<String> = s.steps[4].small[0].parts.iter().map(Expr::text).collect();
    assert_eq!(parts, ["2 · 3", "6"]);
}
