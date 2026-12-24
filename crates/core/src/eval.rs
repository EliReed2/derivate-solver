//! The value of a function at a point, and the range of values it can take
//! between two points. `None` means there is no value, or, for a range, that
//! there may be a place in between where there is none.

use crate::expr::{Expr, Func, Node};
use crate::fraction::Fraction;
use crate::num::Num;

/// `base` to a constant power. An odd root of a negative number is real.
fn power(base: Num, n: Fraction) -> Option<Num> {
    if base.is_zero() {
        return match n.num() {
            0 => Some(Num::whole(1)),
            p if p > 0 => Some(Num::ZERO),
            _ => None,
        };
    }
    if n.is_whole() {
        let mut out = Num::whole(1);
        for _ in 0..n.num().unsigned_abs() {
            out = out.times(base);
        }
        return if n.is_negative() {
            Num::whole(1).over(out)
        } else {
            Some(out)
        }
        .filter(|v| v.in_reach());
    }
    if base.is_negative() && n.den() % 2 == 0 {
        return None;
    }
    let size = if n.den() == 2 {
        power(base.sqrt()?, Fraction::whole(n.num()))?
    } else {
        base.abs().ln()?.times(Num::of(n)).exp()?
    };
    Some(if base.is_negative() && n.num() % 2 != 0 {
        size.opposite()
    } else {
        size
    })
}

pub fn value(e: &Expr, x: Num) -> Option<Num> {
    let out = match &e.node {
        Node::Num(f) => Num::of(*f),
        Node::X => x,
        Node::E => Num::whole(1).exp()?,
        Node::Sum(v) => v.iter().try_fold(Num::ZERO, |s, t| Some(s.plus(value(t, x)?)))?,
        Node::Product(v) => v
            .iter()
            .try_fold(Num::whole(1), |s, t| Some(s.times(value(t, x)?)))?,
        Node::Quotient(a, b) => value(a, x)?.over(value(b, x)?)?,
        Node::Power(b, n) => power(value(b, x)?, n.exact()?)?,
        Node::Exp(a) => value(a, x)?.exp()?,
        Node::Sqrt(a) => value(a, x)?.sqrt()?,
        Node::Neg(a) => value(a, x)?.opposite(),
        Node::Call(f, a) => {
            let v = value(a, x)?;
            match f {
                Func::Ln => v.ln()?,
                Func::Sin => v.sin_cos()?.0,
                Func::Cos => v.sin_cos()?.1,
                Func::Tan => {
                    let (s, c) = v.sin_cos()?;
                    s.over(c)?
                }
            }
        }
        Node::Prime(_) => return None,
    };
    Some(out).filter(|v| v.in_reach())
}

type Range = (Num, Num);

fn hull(values: &[Num]) -> Option<Range> {
    let first = *values.first()?;
    Some(
        values
            .iter()
            .fold((first, first), |(a, b), v| (a.min(*v), b.max(*v))),
    )
}

/// Which stretch of length π, counted from `start`, a value is in.
fn stretch(v: Num, start: Num) -> Option<i64> {
    v.minus(start).over(Num::pi())?.floor()
}

fn wave(f: Func, (lo, hi): Range) -> Option<Range> {
    let quarter = Num::pi().half();
    // sine turns at each odd quarter turn, cosine at each half turn
    let start = if f == Func::Cos { Num::ZERO } else { quarter };
    let (a, b) = (stretch(lo, start)?, stretch(hi, start)?);
    let at = |v: Num| {
        let (s, c) = v.sin_cos()?;
        match f {
            Func::Sin => Some(s),
            Func::Cos => Some(c),
            _ => s.over(c),
        }
    };
    let mut seen = vec![at(lo)?, at(hi)?];
    if f == Func::Tan {
        return if a == b { hull(&seen) } else { None };
    }
    for k in [a + 1, a + 2] {
        if k <= b {
            seen.push(Num::whole(if k % 2 == 0 { 1 } else { -1 }));
        }
    }
    hull(&seen)
}

/// The values between `lo` and `hi`: never too narrow, sometimes too wide.
pub fn range(e: &Expr, lo: Num, hi: Num) -> Option<Range> {
    let straddles = |(a, b): Range| !Num::ZERO.less(a) && !b.less(Num::ZERO);
    let of = |a: &Expr| range(a, lo, hi);
    let out = match &e.node {
        Node::Num(_) | Node::E => {
            let v = value(e, lo)?;
            (v, v)
        }
        Node::X => (lo, hi),
        Node::Sum(v) => v.iter().try_fold((Num::ZERO, Num::ZERO), |(a, b), t| {
            let (c, d) = of(t)?;
            Some((a.plus(c), b.plus(d)))
        })?,
        Node::Product(v) => v.iter().try_fold((Num::whole(1), Num::whole(1)), |(a, b), t| {
            let (c, d) = of(t)?;
            hull(&[a.times(c), a.times(d), b.times(c), b.times(d)])
        })?,
        Node::Quotient(p, q) => {
            let ((a, b), (c, d)) = (of(p)?, of(q)?);
            if straddles((c, d)) {
                return None;
            }
            hull(&[a.over(c)?, a.over(d)?, b.over(c)?, b.over(d)?])?
        }
        Node::Power(b, n) => {
            let (a, b) = of(b)?;
            let n = n.exact()?;
            let mut seen = vec![power(a, n)?, power(b, n)?];
            if straddles((a, b)) {
                seen.push(power(Num::ZERO, n)?);
            }
            hull(&seen)?
        }
        Node::Exp(a) => {
            let (a, b) = of(a)?;
            (a.exp()?, b.exp()?)
        }
        Node::Sqrt(a) => {
            let (a, b) = of(a)?;
            (a.sqrt()?, b.sqrt()?)
        }
        Node::Neg(a) => {
            let (a, b) = of(a)?;
            (b.opposite(), a.opposite())
        }
        Node::Call(Func::Ln, a) => {
            let (a, b) = of(a)?;
            (a.ln()?, b.ln()?)
        }
        Node::Call(f, a) => wave(*f, of(a)?)?,
        Node::Prime(_) => return None,
    };
    Some(out).filter(|(a, b)| a.in_reach() && b.in_reach())
}
