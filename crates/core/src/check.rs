//! Compares the answer with the curve (DE-3). The slope is measured between
//! two very close points of the typed function, so it cannot repeat a mistake
//! in the rules. A match supports the answer; it does not prove it.

use crate::eval::value;
use crate::expr::{Expr, Node};
use crate::fraction::Fraction;
use crate::num::Num;

/// The places tried, in order. The first that works is the one shown.
const PLACES: [(i64, i64); 16] = [
    (1, 1),
    (2, 1),
    (1, 2),
    (-1, 1),
    (3, 1),
    (-2, 1),
    (0, 1),
    (1, 4),
    (-1, 2),
    (5, 1),
    (-5, 1),
    (1, 20),
    (10, 1),
    (-10, 1),
    (30, 1),
    (-30, 1),
];
/// How many places have to agree, when that many can be measured.
const ENOUGH: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub at: Fraction,
    /// The answer's value there, exact when it can be.
    pub slope: String,
    pub exact: bool,
    pub measured: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The curve and the answer differ: show no answer.
    Disagrees,
    /// No place where the function has a value and a slope was found.
    NoPlace,
}

fn close(a: Num, b: Num, one_part_in: i64) -> bool {
    let size = a.abs().max(b.abs()).max(Num::ratio(1, 1000));
    let gap = a.minus(b).abs();
    !size.less(gap.times(Num::whole(one_part_in)))
}

/// The slope of the line through the curve just before and just after x, or
/// `None` where it cannot be measured well.
pub fn measured_slope(f: &Expr, x: Num) -> Option<Num> {
    let across = |step: Num| {
        let (a, b) = (value(f, x.minus(step))?, value(f, x.plus(step))?);
        b.minus(a).over(step.plus(step))
    };
    // a curve that wiggles or jumps between the points gives two answers
    let (wide, narrow) = (across(Num::two_to(-20))?, across(Num::two_to(-22))?);
    close(wide, narrow, 100_000).then_some(narrow)
}

/// The exact value at a fraction, for functions built from powers alone.
fn exact_at(e: &Expr, x: Fraction) -> Option<Fraction> {
    let at = |a: &Expr| exact_at(a, x);
    match &e.node {
        Node::Num(f) => Some(*f),
        Node::X => Some(x),
        Node::Sum(v) => v.iter().try_fold(Fraction::ZERO, |s, t| s.plus(at(t)?)),
        Node::Product(v) => v.iter().try_fold(Fraction::ONE, |s, t| s.times(at(t)?)),
        Node::Quotient(a, b) => at(a)?.over(at(b)?),
        Node::Neg(a) => Some(at(a)?.negated()),
        Node::Power(b, n) => {
            let n = n.exact()?;
            if n.is_whole() {
                at(b)?.power(n.num())
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn check(f: &Expr, answer: &Expr) -> Result<Checked, Fault> {
    let mut first = None;
    let mut agreed = 0;
    for (a, b) in PLACES {
        let Some(at) = Fraction::new(a, b) else { continue };
        let x = Num::of(at);
        let Some(measured) = measured_slope(f, x) else {
            continue;
        };
        let Some(slope) = value(answer, x) else { continue };
        if !close(measured, slope, 10_000) {
            return Err(Fault::Disagrees);
        }
        agreed += 1;
        if first.is_none() {
            // a small fraction reads better exactly than as a decimal
            let exact = exact_at(answer, at).filter(|v| v.den() < 100 && v.num().abs() < 100_000);
            first = Some(Checked {
                at,
                slope: exact.map_or_else(|| slope.text(3), Fraction::text),
                exact: exact.is_some(),
                measured: measured.text(3),
            });
        }
        if agreed == ENOUGH {
            break;
        }
    }
    first.ok_or(Fault::NoPlace)
}
