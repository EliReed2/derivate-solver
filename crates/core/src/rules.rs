//! The rules for derivatives: look at the outermost operation, choose the
//! rule, and apply it once. Integrals would need their own file like this
//! one; no other file names a derivative rule except `steps.rs`.

use crate::expr::{Expr, Func, Node};
use crate::fraction::Fraction;
use crate::links::Maker;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// sqrt and 1/... written as powers, and x^1 or x^0 written without one.
    Rewrite,
    Constant,
    /// x itself.
    Line,
    /// A number times a power of x, in one go.
    Term,
    /// ax + b inside another function, in one go.
    Linear,
    Multiple,
    Divided,
    Sum,
    Quotient,
    Product,
    Power,
    ChainPower,
    /// A known derivative: sin, cos, tan, ln or e^x, of x itself.
    Known,
    /// One of those around another function.
    Chain,
}

impl Rule {
    pub fn is_chain(self) -> bool {
        matches!(self, Rule::Chain | Rule::ChainPower)
    }

    /// The rule splits the work and leaves smaller derivatives to do.
    pub fn splits(self) -> bool {
        self.is_chain()
            || matches!(
                self,
                Rule::Multiple | Rule::Divided | Rule::Sum | Rule::Quotient | Rule::Product
            )
    }
}

/// One line of "Show me the smaller steps": expressions of equal value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Small {
    pub key: &'static str,
    pub parts: Vec<Expr>,
}

fn small(key: &'static str, parts: Vec<Expr>) -> Small {
    Small { key, parts }
}

#[derive(Debug, Clone)]
pub struct Applied {
    pub rule: Rule,
    /// The function the rule was applied to, without a minus sign in front.
    pub of: Expr,
    pub result: Expr,
    pub small: Vec<Small>,
}

/// A number times x, or a number: (coefficient of x, constant).
fn linear_term(e: &Expr) -> Option<(Fraction, Fraction)> {
    if let Some(c) = e.exact() {
        return Some((Fraction::ZERO, c));
    }
    match &e.node {
        Node::X => Some((Fraction::ONE, Fraction::ZERO)),
        Node::Neg(a) => linear_term(a).map(|(p, q)| (p.negated(), q.negated())),
        Node::Product(v) => match v.as_slice() {
            [c, x] if x.node == Node::X => Some((c.exact()?, Fraction::ZERO)),
            _ => None,
        },
        _ => None,
    }
}

fn is_linear(v: &[Expr]) -> bool {
    v.iter().all(|e| linear_term(e).is_some())
}

/// The power of x this is, when it is one.
fn x_power(e: &Expr) -> Option<Fraction> {
    match &e.node {
        Node::X => Some(Fraction::ONE),
        Node::Power(b, n) if b.node == Node::X => n.exact(),
        _ => None,
    }
}

/// Which rule fits. `nested` is true inside another function, where ax + b is
/// done in one step.
pub fn rule_for(e: &Expr, nested: bool) -> Rule {
    if !e.has_x() {
        return Rule::Constant;
    }
    match &e.node {
        Node::X => Rule::Line,
        Node::Neg(a) | Node::Prime(a) => rule_for(a, nested),
        Node::Sqrt(_) => Rule::Rewrite,
        Node::Sum(v) if nested && is_linear(v) => Rule::Linear,
        Node::Sum(_) => Rule::Sum,
        Node::Product(v) => {
            let (still, moving): (Vec<&Expr>, Vec<&Expr>) = v.iter().partition(|e| !e.has_x());
            match (still.as_slice(), moving.as_slice()) {
                ([], _) => Rule::Product,
                ([c], [m]) if c.exact().is_some() && x_power(m).is_some_and(|n| n.num() != 0) => Rule::Term,
                _ => Rule::Multiple,
            }
        }
        Node::Quotient(_, b) if !b.has_x() => Rule::Divided,
        Node::Quotient(a, _) if !a.has_x() => Rule::Rewrite,
        Node::Quotient(..) => Rule::Quotient,
        Node::Power(b, n) => match n.exact() {
            Some(n) if n == Fraction::ZERO || n == Fraction::ONE => Rule::Rewrite,
            _ if b.node == Node::X => Rule::Power,
            _ => Rule::ChainPower,
        },
        Node::Exp(a) | Node::Call(_, a) if a.node == Node::X => Rule::Known,
        _ => Rule::Chain,
    }
}

fn product(mut v: Vec<Expr>, mk: &mut Maker) -> Expr {
    if v.len() == 1 {
        v.remove(0)
    } else {
        mk.make(Node::Product(v))
    }
}

fn prime(e: Expr, mk: &mut Maker) -> Expr {
    if let Node::Neg(a) = e.node {
        let inner = prime(*a, mk);
        return Expr {
            id: e.id,
            node: Node::Neg(inner.into()),
        };
    }
    mk.make(Node::Prime(e.into()))
}

/// Writes a root or 1/u as a power.
fn rewrite(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    Some(match &e.node {
        Node::Sqrt(a) => {
            let n = mk.from(Node::Num(Fraction::new(1, 2)?), e.id);
            let out = mk.make(Node::Power(a.clone(), n.into()));
            mk.links
                .leave
                .insert(e.id, crate::links::Leave::Into(out.children()[1].id));
            out
        }
        Node::Quotient(c, u) => {
            let (base, n) = match &u.node {
                Node::Power(b, n) => (b.as_ref().clone(), mk.num(n.exact()?.negated(), &[n])),
                _ => (u.as_ref().clone(), mk.from(Node::Num(Fraction::whole(-1)), c.id)),
            };
            let power = mk.make(Node::Power(base.into(), n.into()));
            if c.is_num(1) {
                let Node::Power(_, n) = &power.node else {
                    return None;
                };
                mk.gone(c, n.id);
                power
            } else {
                mk.make(Node::Product(vec![c.as_ref().clone(), power]))
            }
        }
        Node::Power(b, n) => {
            if n.exact()? == Fraction::ONE {
                mk.gone(n, b.id);
                b.as_ref().clone()
            } else {
                mk.num(Fraction::ONE, &[b, n])
            }
        }
        _ => return None,
    })
}

/// n · base^(n-1), with the number at the front.
fn power_rule(base: Expr, n: &Expr, mk: &mut Maker) -> Option<(Expr, Vec<Expr>)> {
    let value = n.exact()?;
    let less = value.minus(Fraction::ONE)?;
    // the same thing before the exponent is worked out, for the smaller steps
    let one = mk.make(Node::Num(Fraction::ONE));
    let minus = mk.make(Node::Neg(one.into()));
    let raised = mk.make(Node::Sum(vec![n.clone(), minus]));
    let long = mk.make(Node::Power(base.clone().into(), raised.into()));
    let first = mk.make(Node::Num(value.abs()));
    let mut unworked = mk.make(Node::Product(vec![first, long]));
    if value.is_negative() {
        unworked = mk.make(Node::Neg(unworked.into()));
    }

    let mut factors = Vec::new();
    if value.abs() != Fraction::ONE {
        factors.push(mk.num(value.abs(), &[n]));
    }
    factors.push(if less == Fraction::ONE {
        base
    } else {
        let m = mk.from(Node::Num(less), n.id);
        mk.make(Node::Power(base.into(), m.into()))
    });
    let mut out = product(factors, mk);
    if value.is_negative() {
        out = mk.make(Node::Neg(out.into()));
    }
    Some((out, vec![unworked]))
}

/// The derivative of an outside function, with `u` left inside it.
fn outside(e: &Expr, u: &Expr, mk: &mut Maker) -> Option<Expr> {
    let call = |f: Func, u: Expr| Expr {
        // the name changes, so it is a new symbol
        id: 0,
        node: Node::Call(f, u.into()),
    };
    Some(match &e.node {
        Node::Exp(_) => e.clone(),
        Node::Call(Func::Sin, _) => mk.from(call(Func::Cos, u.clone()).node, e.id),
        Node::Call(Func::Cos, _) => {
            let s = mk.from(call(Func::Sin, u.clone()).node, e.id);
            mk.make(Node::Neg(s.into()))
        }
        Node::Call(Func::Tan, _) => {
            let c = mk.from(call(Func::Cos, u.clone()).node, e.id);
            let two = mk.from(Node::Num(Fraction::whole(2)), e.id);
            let square = mk.make(Node::Power(c.into(), two.into()));
            let one = mk.from(Node::Num(Fraction::ONE), e.id);
            mk.make(Node::Quotient(one.into(), square.into()))
        }
        Node::Call(Func::Ln, _) => {
            let one = mk.from(Node::Num(Fraction::ONE), e.id);
            mk.make(Node::Quotient(one.into(), u.clone().into()))
        }
        _ => return None,
    })
}

/// Applies the rule that fits to `e`, giving the derivative of `e`, perhaps
/// with smaller derivatives still to do. `None` if a number grows too large.
pub fn apply(e: &Expr, nested: bool, mk: &mut Maker) -> Option<Applied> {
    let rule = rule_for(e, nested);
    if let Node::Neg(a) = &e.node {
        if rule != Rule::Constant {
            let mut inner = apply(a, nested, mk)?;
            inner.result = Expr {
                id: e.id,
                node: Node::Neg(inner.result.into()),
            };
            return Some(inner);
        }
    }
    let mut lines = Vec::new();
    let asked = |mk: &mut Maker, e: &Expr| {
        let e = mk.copy(e);
        mk.make(Node::Prime(e.into()))
    };
    let result = match (&e.node, rule) {
        (_, Rule::Rewrite) => {
            let new = rewrite(e, mk)?;
            lines.push(small("rewrite", vec![e.clone(), new.clone()]));
            mk.make(Node::Prime(new.into()))
        }
        (_, Rule::Constant) => mk.num(Fraction::ZERO, &[e]),
        (_, Rule::Line) => mk.num(Fraction::ONE, &[e]),
        (Node::Sum(v), Rule::Linear) => {
            let (mut slope, mut from) = (Fraction::ZERO, Vec::new());
            let (mut asks, mut gives) = (Vec::new(), Vec::new());
            for t in v {
                let (a, _) = linear_term(t)?;
                slope = slope.plus(a)?;
                if let (Node::Product(p), true) = (&t.node, a != Fraction::ZERO) {
                    from.push(&p[0]);
                }
                let copy = mk.copy(t);
                asks.push(prime(copy, mk));
                gives.push(mk.signed(a, &[]));
            }
            let sources: Vec<&Expr> = from.into_iter().chain([e]).collect();
            let out = mk.signed(slope, &sources);
            let (ask, each, sum) = (asked(mk, e), mk.make(Node::Sum(asks)), mk.make(Node::Sum(gives)));
            lines.push(small("each_part", vec![ask, each.clone()]));
            lines.push(small("each_known", vec![each, sum.clone()]));
            lines.push(small("add_up", vec![sum, out.clone()]));
            out
        }
        (Node::Sum(v), _) => {
            let parts = v.iter().map(|t| prime(t.clone(), mk)).collect();
            mk.make(Node::Sum(parts))
        }
        (Node::Product(v), Rule::Term) => {
            let (c, m) = if v[0].has_x() {
                (&v[1], &v[0])
            } else {
                (&v[0], &v[1])
            };
            let ask = asked(mk, e);
            let inner = asked(mk, m);
            let kept = mk.make(Node::Product(vec![c.clone(), inner]));
            lines.push(small("constant_stays", vec![ask, kept.clone()]));
            match &m.node {
                Node::Power(b, n) => {
                    let (d, unworked) = power_rule(b.as_ref().clone(), n, mk)?;
                    let mut last = kept;
                    for u in unworked {
                        let next = mk.make(Node::Product(vec![c.clone(), u]));
                        lines.push(small("power_down", vec![last, next.clone()]));
                        last = next;
                    }
                    let out = match d.node {
                        // -1 times a power keeps its minus sign in front
                        Node::Neg(d) => {
                            let p = mk.make(Node::Product(vec![c.clone(), *d]));
                            mk.make(Node::Neg(p.into()))
                        }
                        _ => mk.make(Node::Product(vec![c.clone(), d])),
                    };
                    lines.push(small("exponent_less", vec![last, out.clone()]));
                    out
                }
                _ => {
                    let one = mk.make(Node::Num(Fraction::ONE));
                    let times = mk.make(Node::Product(vec![c.clone(), one]));
                    lines.push(small("line", vec![kept, times.clone()]));
                    lines.push(small("times_one", vec![times, c.clone()]));
                    mk.gone(m, c.id);
                    c.clone()
                }
            }
        }
        (Node::Product(v), Rule::Multiple) => {
            let (still, moving): (Vec<Expr>, Vec<Expr>) = v.iter().cloned().partition(|e| !e.has_x());
            let rest = product(moving, mk);
            let rest = prime(rest, mk);
            let all = still.into_iter().chain([rest]).collect();
            mk.make(Node::Product(all))
        }
        (Node::Product(v), _) => {
            let (a, b) = (v[0].clone(), product(v[1..].to_vec(), mk));
            let (a2, b2) = (mk.copy(&a), mk.copy(&b));
            let (da, db) = (prime(a, mk), prime(b2, mk));
            let first = mk.make(Node::Product(vec![da, b]));
            let second = mk.make(Node::Product(vec![a2, db]));
            mk.make(Node::Sum(vec![first, second]))
        }
        (Node::Quotient(a, b), Rule::Divided) => {
            let top = prime(a.as_ref().clone(), mk);
            Expr {
                id: e.id,
                node: Node::Quotient(top.into(), b.clone()),
            }
        }
        (Node::Quotient(u, v), _) => {
            let (u, v) = (u.as_ref().clone(), v.as_ref().clone());
            let (u2, v2, v3) = (mk.copy(&u), mk.copy(&v), mk.copy(&v));
            let (du, dv) = (prime(u, mk), prime(v3, mk));
            let first = mk.make(Node::Product(vec![du, v2]));
            let second = mk.make(Node::Product(vec![u2, dv]));
            let minus = mk.make(Node::Neg(second.into()));
            let top = mk.make(Node::Sum(vec![first, minus]));
            let two = mk.from(Node::Num(Fraction::whole(2)), v.id);
            let bottom = mk.make(Node::Power(v.into(), two.into()));
            Expr {
                id: e.id,
                node: Node::Quotient(top.into(), bottom.into()),
            }
        }
        (Node::Power(b, n), _) => {
            let ask = asked(mk, e);
            let mut last = ask;
            let (d, unworked) = power_rule(b.as_ref().clone(), n, mk)?;
            let inner = (rule == Rule::ChainPower).then(|| asked(mk, b));
            let whole = |d: Expr, inner: Option<Expr>, mk: &mut Maker| match inner {
                Some(i) => mk.make(Node::Product(vec![d, i])),
                None => d,
            };
            for u in unworked {
                let next = whole(u, inner.clone(), mk);
                lines.push(small("power_down", vec![last, next.clone()]));
                last = next;
            }
            let out = whole(d, inner, mk);
            lines.push(small("exponent_less", vec![last, out.clone()]));
            out
        }
        (Node::Exp(u) | Node::Call(_, u), _) => {
            let d = outside(e, u, mk)?;
            if rule == Rule::Known {
                d
            } else {
                let inner = asked(mk, u);
                mk.make(Node::Product(vec![d, inner]))
            }
        }
        _ => return None,
    };
    Some(Applied {
        rule,
        of: e.clone(),
        result,
        small: lines,
    })
}
