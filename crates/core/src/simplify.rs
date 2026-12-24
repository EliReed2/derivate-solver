//! Tidies the answer, one named algebra move at a time. Every move keeps the
//! value wherever both sides exist (DE-2). A square root of a square is left
//! alone: sqrt(x^2) is -x when x is negative.
//!
//! What is taken out and what is multiplied out follows DE-Q4: a shared
//! e^(...) or a shared bracket is taken out, never a lone x or number; only
//! the top of a quotient is multiplied out, and only when it holds just
//! powers of x.

use crate::expr::{Expr, Func, Node};
use crate::fraction::{gcd, Fraction};
use crate::links::Maker;

/// Moves of one kind that follow each other make one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    Shared,
    Cancel,
    MultiplyOut,
    Tidy,
    Multiply,
    Powers,
    Trig,
    AsRoot,
    OneFraction,
    LikeTerms,
}

/// One move: the part that changed, before and after.
#[derive(Debug, Clone)]
pub struct Move {
    pub family: Family,
    pub before: Expr,
    pub after: Expr,
}

type Try = fn(&Expr, &mut Maker) -> Option<Expr>;

/// In order: the first move that fits anywhere is made, and the search starts
/// again. Sharing and cancelling a bracket come before multiplying out, so
/// that a bracket which is about to cancel is not lost.
const MOVES: [(Family, Try); 14] = [
    (Family::Powers, power_of_power),
    (Family::Shared, share_with_bottom),
    (Family::Cancel, cancel),
    (Family::MultiplyOut, multiply_out),
    (Family::Tidy, tidy_sum),
    (Family::Tidy, tidy),
    (Family::OneFraction, one_fraction),
    (Family::Multiply, multiply),
    (Family::Powers, same_base),
    (Family::Trig, sin_cos_one),
    (Family::AsRoot, as_root),
    (Family::LikeTerms, like_terms),
    (Family::LikeTerms, divide_each),
    (Family::Shared, share),
];

/// Makes the next move in `tree`, or returns `None` when there is none left.
pub fn next_move(tree: &mut Expr, mk: &mut Maker) -> Option<Move> {
    for (family, attempt) in MOVES {
        let mut nodes = tree.all();
        nodes.reverse(); // inside first
        for e in nodes {
            // an attempt that fails may have left links behind
            let mut trial = mk.clone();
            if let Some(after) = attempt(e, &mut trial) {
                let before = e.clone();
                trial.settle(&before, &after);
                *mk = trial;
                tree.replace(before.id, after.clone());
                return Some(Move {
                    family,
                    before,
                    after,
                });
            }
        }
    }
    None
}

// ---- reading a tree

/// The factors of a product, with products inside it opened up, and whether
/// there is a minus sign in front.
fn factors(e: &Expr) -> (bool, Vec<&Expr>) {
    match &e.node {
        Node::Neg(a) => {
            let (minus, v) = factors(a);
            (!minus, v)
        }
        Node::Product(_) => (false, flat(e)),
        _ => (false, vec![e]),
    }
}

fn flat(e: &Expr) -> Vec<&Expr> {
    match &e.node {
        Node::Product(v) => v.iter().flat_map(flat).collect(),
        _ => vec![e],
    }
}

fn number(e: &Expr) -> Option<Fraction> {
    match e.node {
        Node::Num(f) => Some(f),
        _ => None,
    }
}

/// A factor as a base and an exponent, with the exponent's node if it has one.
fn power_of(e: &Expr) -> (&Expr, Fraction, Option<&Expr>) {
    match &e.node {
        Node::Power(b, n) => match n.exact() {
            Some(v) => (b, v, Some(n)),
            None => (e, Fraction::ONE, None),
        },
        Node::Sqrt(a) => (a, Fraction::new(1, 2).unwrap_or(Fraction::ONE), None),
        _ => (e, Fraction::ONE, None),
    }
}

/// The nodes that are drawn for the exponent of a factor.
fn exponent_marks(e: &Expr) -> Vec<&Expr> {
    match &e.node {
        Node::Power(_, n) => vec![n],
        _ => Vec::new(),
    }
}

// ---- building a tree

fn product(mut v: Vec<Expr>, source: &Expr, mk: &mut Maker) -> Expr {
    match v.len() {
        0 => mk.num(Fraction::ONE, &[source]),
        1 => v.remove(0),
        _ => mk.make(Node::Product(v)),
    }
}

fn negated(minus: bool, e: Expr, mk: &mut Maker) -> Expr {
    match e.node {
        _ if !minus => e,
        Node::Neg(a) => *a,
        _ => mk.make(Node::Neg(e.into())),
    }
}

fn sum(mut v: Vec<Expr>, source: &Expr, mk: &mut Maker) -> Expr {
    match v.len() {
        0 => mk.num(Fraction::ZERO, &[source]),
        1 => v.remove(0),
        _ => mk.make(Node::Sum(v)),
    }
}

/// `base` to the power `n`, as a root when `n` is a half. The factor it is
/// made from keeps as much of itself as it can.
fn raise(from: &Expr, n: Fraction, mk: &mut Maker) -> Expr {
    let (base, old, mark) = power_of(from);
    // x^(1/2) becomes a root, though its exponent stays the same
    if n == old && !(mark.is_some() && Fraction::new(1, 2) == Some(n)) {
        return from.clone();
    }
    let base = base.clone();
    if n == Fraction::ONE {
        for m in exponent_marks(from) {
            mk.gone(m, base.id);
        }
        return base;
    }
    if Fraction::new(1, 2) == Some(n) {
        let out = mk.from(Node::Sqrt(base.into()), mark.unwrap_or(from).id);
        for m in exponent_marks(from) {
            mk.gone(m, out.id);
        }
        return out;
    }
    let n = match mark {
        Some(m) => mk.num(n, &[m]),
        None => mk.from(Node::Num(n), from.id),
    };
    mk.make(Node::Power(base.into(), n.into()))
}

// ---- the moves

/// Zeros and brackets in a sum that change nothing.
fn tidy_sum(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Sum(v) = &e.node else { return None };
    let zero = |e: &Expr| unsigned(e).1.is_num(0);
    let nested = v.iter().any(|t| match &t.node {
        Node::Sum(_) => true,
        Node::Neg(a) => matches!(a.node, Node::Sum(_) | Node::Neg(_)),
        _ => false,
    });
    if !nested && !v.iter().any(zero) {
        return None;
    }
    let mut out: Vec<Expr> = Vec::new();
    for t in v {
        match &t.node {
            _ if zero(t) => {}
            Node::Sum(w) => out.extend(w.iter().cloned()),
            Node::Neg(a) => match &a.node {
                Node::Sum(w) => {
                    for t in w {
                        out.push(negated(true, t.clone(), mk));
                    }
                }
                Node::Neg(b) => out.push(b.as_ref().clone()),
                _ => out.push(t.clone()),
            },
            _ => out.push(t.clone()),
        }
    }
    let near = out.first().map(|f| f.id);
    for z in v.iter().filter(|t| zero(t)) {
        if let Some(id) = near {
            mk.gone(z, id);
        }
    }
    let source = v.first()?;
    Some(sum(out, source, mk))
}

/// Zeros, ones and minus signs in a product or a quotient.
fn tidy(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let zero = |e: &Expr| e.is_num(0);
    match &e.node {
        Node::Neg(a) => match &a.node {
            Node::Neg(b) => Some(b.as_ref().clone()),
            Node::Num(f) if *f == Fraction::ZERO => Some(a.as_ref().clone()),
            _ => None,
        },
        Node::Product(_) => {
            let v = flat(e);
            if let Some(z) = v.iter().find(|f| zero(f)) {
                for f in &v {
                    mk.gone(f, z.id);
                }
                return Some((*z).clone());
            }
            let minus = v.iter().filter(|f| matches!(f.node, Node::Neg(_))).count();
            let ones = v.iter().filter(|f| f.is_num(1)).count();
            if minus == 0 && ones == 0 {
                return None;
            }
            // the first minus sign moves to the front and stays the same one
            let sign = v.iter().find(|f| matches!(f.node, Node::Neg(_))).map(|f| f.id);
            let mut out: Vec<Expr> = Vec::new();
            let keep = v.iter().find(|f| !f.is_num(1)).map(|f| f.id);
            for f in v {
                match &f.node {
                    Node::Neg(a) => out.extend(flat(a).into_iter().cloned()),
                    _ if f.is_num(1) => {
                        if let Some(k) = keep {
                            mk.gone(f, k);
                        }
                    }
                    _ => out.push(f.clone()),
                }
            }
            let p = product(out, e, mk);
            Some(match sign {
                Some(id) if minus % 2 == 1 => Expr {
                    id,
                    node: Node::Neg(p.into()),
                },
                _ => p,
            })
        }
        Node::Quotient(a, b) => {
            if zero(a) {
                mk.gone(b, a.id);
                return Some(a.as_ref().clone());
            }
            if b.is_num(1) {
                mk.gone(b, a.id);
                return Some(a.as_ref().clone());
            }
            if let (Some(p), Some(q)) = (number(a), number(b)) {
                let f = p.over(q)?;
                return Some(mk.num(f, &[a, b]));
            }
            let (na, a2) = unsigned(a);
            let (nb, b2) = unsigned(b);
            if !na && !nb {
                return None;
            }
            let id = if na { a.id } else { b.id };
            let q = Expr {
                id: e.id,
                node: Node::Quotient(a2.clone().into(), b2.clone().into()),
            };
            Some(if na == nb {
                q
            } else {
                Expr {
                    id,
                    node: Node::Neg(q.into()),
                }
            })
        }
        Node::Power(b, n) => {
            let v = n.exact()?;
            if v == Fraction::ONE {
                mk.gone(n, b.id);
                return Some(b.as_ref().clone());
            }
            if v == Fraction::ZERO {
                return Some(mk.num(Fraction::ONE, &[b, n]));
            }
            None
        }
        _ => None,
    }
}

fn unsigned(e: &Expr) -> (bool, &Expr) {
    match &e.node {
        Node::Neg(a) => (true, a),
        _ => (false, e),
    }
}

/// Largest number a power of a number is worked out to.
const WORKED_OUT: i64 = 1_000_000;

/// Where a factor is usually written: 2x(x + 1)e^x cos(x).
fn place(e: &Expr) -> u8 {
    match &power_of(e).0.node {
        Node::Num(_) => 0,
        _ if !e.has_x() => 1,
        Node::X if !matches!(e.node, Node::Sqrt(_)) => 2,
        Node::Sum(_) => 3,
        Node::Exp(_) => 4,
        _ => 5,
    }
}

/// Numbers in a product are multiplied, and the result goes to the front.
fn multiply(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    match &e.node {
        Node::Product(_) => {
            let v = flat(e);
            let nums: Vec<&Expr> = v.iter().copied().filter(|f| number(f).is_some()).collect();
            if nums.len() <= 1 && v.windows(2).all(|w| place(w[0]) <= place(w[1])) {
                return None;
            }
            let value = nums.iter().try_fold(Fraction::ONE, |p, f| p.times(number(f)?))?;
            let mut out = Vec::new();
            let mut rest: Vec<&Expr> = v.into_iter().filter(|f| number(f).is_none()).collect();
            rest.sort_by_key(|f| place(f));
            if nums.is_empty() {
                return Some(product(rest.into_iter().cloned().collect(), e, mk));
            }
            if value != Fraction::ONE || rest.is_empty() {
                out.push(mk.num(value, &nums));
            } else {
                for n in &nums {
                    mk.gone(n, rest[0].id);
                }
            }
            out.extend(rest.into_iter().cloned());
            Some(product(out, e, mk))
        }
        Node::Power(b, n) => {
            let (b2, n2) = (number(b)?, n.exact()?);
            if !n2.is_whole() {
                return None;
            }
            let value = b2.power(n2.num())?;
            if value.num().max(value.den()) > WORKED_OUT {
                return None;
            }
            Some(mk.num(value, &[b, n]))
        }
        _ => None,
    }
}

/// The numbers a multiplying move brings together, without the rest of the
/// product: 2 · 3 and 6, for 2(3x + 1) · 3. `None` when the move is about
/// something else or the product holds nothing but numbers.
pub fn numbers_alone(m: &Move) -> Option<Vec<Expr>> {
    let v = flat(&m.before);
    let nums: Vec<Expr> = v
        .iter()
        .filter(|f| number(f).is_some())
        .map(|f| (*f).clone())
        .collect();
    if m.family != Family::Multiply || nums.len() < 2 || nums.len() == v.len() {
        return None;
    }
    let value = nums.iter().try_fold(Fraction::ONE, |p, f| p.times(number(f)?))?;
    let node = |node| Expr {
        id: m.before.id,
        node,
    };
    Some(vec![node(Node::Product(nums)), node(Node::Num(value))])
}

/// (x^2)^3 = x^6, for whole powers alone: (x^2)^(1/2) is not x.
fn power_of_power(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Power(b, n) = &e.node else { return None };
    let Node::Power(c, m) = &b.node else { return None };
    let (m2, n2) = (m.exact()?, n.exact()?);
    if !n2.is_whole() || !m2.is_whole() {
        return None;
    }
    let new = mk.num(m2.times(n2)?, &[m, n]);
    Some(mk.make(Node::Power(c.clone(), new.into())))
}

/// x · x^2 = x^3, (2x)^2 = 4x^2, e^x · e^x = e^(2x).
fn same_base(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    match &e.node {
        Node::Product(_) => {
            let v = flat(e);
            for (i, a) in v.iter().enumerate() {
                for (j, b) in v.iter().enumerate().skip(i + 1) {
                    let one = joined(a, b, mk);
                    if let Some(one) = one {
                        let mut out: Vec<Expr> = v.iter().map(|f| (*f).clone()).collect();
                        out[i] = one;
                        out.remove(j);
                        return Some(product(out, e, mk));
                    }
                }
            }
            None
        }
        Node::Power(b, n) => {
            let n2 = n.exact()?;
            match &b.node {
                Node::Sqrt(c) if n2 == Fraction::whole(2) => {
                    mk.gone(n, c.id);
                    mk.links
                        .leave
                        .insert(b.id, crate::links::Leave::Cancel(vec![b.id, n.id]));
                    Some(c.as_ref().clone())
                }
                Node::Exp(u) if n2.is_whole() => {
                    let (n3, u) = (n.as_ref().clone(), u.as_ref().clone());
                    let up = mk.make(Node::Product(vec![n3, u]));
                    Some(Expr {
                        id: b.id,
                        node: Node::Exp(up.into()),
                    })
                }
                Node::Product(v) if n2.is_whole() => {
                    // only for a number times powers of x
                    let known = v.iter().any(|f| number(f).is_some())
                        && v.iter().all(|f| {
                            number(f).is_some() || {
                                let (b, m, _) = power_of(f);
                                b.node == Node::X && m.is_whole()
                            }
                        });
                    if !known {
                        return None;
                    }
                    let mut out = Vec::new();
                    for f in v {
                        let (f2, n2) = (f.clone(), mk.reuse(n));
                        out.push(mk.make(Node::Power(f2.into(), n2.into())));
                    }
                    Some(mk.make(Node::Product(out)))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Two factors with the same base as one, with the exponents added.
fn joined(a: &Expr, b: &Expr, mk: &mut Maker) -> Option<Expr> {
    if let (Node::Exp(p), Node::Exp(q)) = (&a.node, &b.node) {
        let up = mk.make(Node::Sum(vec![p.as_ref().clone(), q.as_ref().clone()]));
        mk.links.leave.insert(b.id, crate::links::Leave::Into(a.id));
        return Some(Expr {
            id: a.id,
            node: Node::Exp(up.into()),
        });
    }
    let ((p, m, _), (q, n, _)) = (power_of(a), power_of(b));
    if number(p).is_some() || !p.same(q) {
        return None;
    }
    let total = m.plus(n)?;
    let out = if total == Fraction::ZERO {
        mk.num(Fraction::ONE, &[a, b])
    } else {
        raise(a, total, mk)
    };
    // the second base slides onto the first, and its exponent onto the new one
    let onto = out.all().into_iter().find(|e| e.same(p)).cloned();
    if let Some(onto) = onto {
        mk.joins(q, &onto);
    }
    for m in exponent_marks(b) {
        mk.gone(m, out.children().get(1).map_or(out.id, |n| n.id));
    }
    if matches!(b.node, Node::Sqrt(_)) {
        mk.links.leave.insert(b.id, crate::links::Leave::Into(out.id));
    }
    Some(out)
}

/// Negative exponents go under a fraction bar, and a half power is a root.
fn as_root(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Power(_, n) = &e.node else {
        return None;
    };
    let v = n.exact()?;
    if v.is_negative() {
        let one = mk.from(Node::Num(Fraction::ONE), n.id);
        let below = raise(e, v.negated(), mk);
        return Some(mk.make(Node::Quotient(one.into(), below.into())));
    }
    if Fraction::new(1, 2) == Some(v) {
        return Some(raise(e, v, mk));
    }
    None
}

/// A product with a fraction in it, or a fraction inside a fraction, is
/// written with one bar.
fn one_fraction(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let (tops, bottoms, bar) = match &e.node {
        Node::Product(_) => {
            let v = flat(e);
            let bar = v.iter().find(|f| matches!(f.node, Node::Quotient(..)))?.id;
            (v, Vec::new(), bar)
        }
        Node::Quotient(a, b) => {
            let (a, b) = (flat(a), flat(b));
            let split = |v: &[&Expr]| {
                v.iter()
                    .any(|f| matches!(f.node, Node::Quotient(..)) || number(f).is_some_and(|n| !n.is_whole()))
            };
            if !split(&a) && !split(&b) {
                return None;
            }
            (a, b, e.id)
        }
        _ => return None,
    };
    let (mut up, mut down) = (Vec::new(), Vec::new());
    let mut sort = |v: Vec<&Expr>, flip: bool| {
        for f in v {
            let (mut p, mut q) = match &f.node {
                Node::Quotient(a, b) => (
                    flat(a).into_iter().cloned().collect(),
                    flat(b).into_iter().cloned().collect(),
                ),
                Node::Num(n) if !n.is_whole() => (
                    vec![mk.from(Node::Num(Fraction::whole(n.num())), f.id)],
                    vec![mk.from(Node::Num(Fraction::whole(n.den())), f.id)],
                ),
                _ => (vec![f.clone()], Vec::new()),
            };
            if let (Node::Num(_), Some(n)) = (&f.node, q.first()) {
                mk.gone(f, n.id);
            }
            if flip {
                std::mem::swap(&mut p, &mut q);
            }
            up.append(&mut p);
            down.append(&mut q);
        }
    };
    sort(tops, false);
    sort(bottoms, true);
    let mut line = |v: Vec<Expr>| {
        let (ones, mut rest): (Vec<Expr>, Vec<Expr>) = v.into_iter().partition(|f| f.is_num(1));
        if rest.is_empty() {
            return ones
                .into_iter()
                .next()
                .unwrap_or_else(|| mk.num(Fraction::ONE, &[e]));
        }
        for o in &ones {
            mk.gone(o, rest[0].id);
        }
        // the number is written first
        if let Some(i) = rest.iter().position(|f| number(f).is_some()) {
            let n = rest.remove(i);
            rest.insert(0, n);
        }
        product(rest, e, mk)
    };
    let (top, bottom) = (line(up), line(down));
    Some(Expr {
        id: bar,
        node: Node::Quotient(top.into(), bottom.into()),
    })
}

/// A factor on the top and the same factor on the bottom divide to 1.
fn cancel(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Quotient(top, bottom) = &e.node else {
        return None;
    };
    let ((minus, up), (_, down)) = (factors(top), (false, flat(bottom)));
    let sign = match &top.node {
        Node::Neg(_) => Some(top.id),
        _ => None,
    };
    let rebuild = |up: Vec<Expr>, down: Vec<Expr>, mk: &mut Maker| {
        let up = product(up, top, mk);
        let out = if down.is_empty() {
            up
        } else {
            let down = product(down, bottom, mk);
            Expr {
                id: e.id,
                node: Node::Quotient(up.into(), down.into()),
            }
        };
        match sign {
            Some(id) if minus => Expr {
                id,
                node: Node::Neg(out.into()),
            },
            _ => negated(minus, out, mk),
        }
    };
    let own = |v: &[&Expr], skip: usize| -> Vec<Expr> {
        v.iter()
            .enumerate()
            .filter(|(k, _)| *k != skip)
            .map(|(_, f)| (*f).clone())
            .collect()
    };
    for (i, a) in up.iter().enumerate() {
        for (j, b) in down.iter().enumerate() {
            if let (Some(p), Some(q)) = (number(a), number(b)) {
                if !p.is_whole() || !q.is_whole() || q == Fraction::ZERO {
                    continue;
                }
                let g = gcd(p.num(), q.num());
                if g <= 1 {
                    continue;
                }
                let (mut u, mut d) = (own(&up, i), own(&down, j));
                let (p2, q2) = (p.num() / g, q.num() / g);
                if p2 != 1 || u.is_empty() {
                    u.insert(0, mk.num(Fraction::whole(p2), &[a]));
                }
                if q2 != 1 {
                    d.insert(0, mk.num(Fraction::whole(q2), &[b]));
                }
                if p2 == 1 && q2 == 1 {
                    mk.cancel(&[a, b]);
                }
                return Some(rebuild(u, d, mk));
            }
            let ((p, m, _), (q, n, _)) = (power_of(a), power_of(b));
            if number(p).is_some() || !p.same(q) || m.is_negative() || n.is_negative() {
                continue;
            }
            let (mut u, mut d) = (own(&up, i), own(&down, j));
            match m.compare(n) {
                std::cmp::Ordering::Equal => mk.cancel(&[a, b]),
                std::cmp::Ordering::Greater => {
                    let left = raise(a, m.minus(n)?, mk);
                    let mut group = vec![*b];
                    group.extend(
                        exponent_marks(a)
                            .into_iter()
                            .filter(|x| !left.ids().contains(&x.id)),
                    );
                    mk.cancel(&group);
                    u.insert(i, left);
                }
                std::cmp::Ordering::Less => {
                    let left = raise(b, n.minus(m)?, mk);
                    let mut group = vec![*a];
                    group.extend(
                        exponent_marks(b)
                            .into_iter()
                            .filter(|x| !left.ids().contains(&x.id)),
                    );
                    mk.cancel(&group);
                    d.insert(j, left);
                }
            }
            return Some(rebuild(u, d, mk));
        }
    }
    None
}

/// One term as a number and the rest. `None` when it has two numbers in it.
struct Term<'a> {
    value: Fraction,
    source: Option<&'a Expr>,
    rest: Vec<&'a Expr>,
}

fn term(e: &Expr) -> Option<Term<'_>> {
    let (minus, v) = factors(e);
    let (nums, rest): (Vec<&Expr>, Vec<&Expr>) = v.into_iter().partition(|f| number(f).is_some());
    if nums.len() > 1 {
        return None;
    }
    let source = nums.first().copied();
    let value = source.and_then(number).unwrap_or(Fraction::ONE);
    Some(Term {
        value: if minus { value.negated() } else { value },
        source,
        rest,
    })
}

fn same_rest(a: &[&Expr], b: &[&Expr]) -> bool {
    let mut left: Vec<&&Expr> = b.iter().collect();
    a.len() == b.len()
        && a.iter().all(|p| {
            let at = left.iter().position(|q| p.same(q));
            at.map(|i| left.remove(i)).is_some()
        })
}

/// 3x + 2x = 5x, and x - x leaves nothing.
fn like_terms(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Sum(v) = &e.node else { return None };
    for (i, a) in v.iter().enumerate() {
        let Some(p) = term(a) else { continue };
        for (j, b) in v.iter().enumerate().skip(i + 1) {
            let Some(q) = term(b) else { continue };
            if !same_rest(&p.rest, &q.rest) {
                continue;
            }
            let total = p.value.plus(q.value)?;
            let mut out = v.clone();
            out.remove(j);
            if total == Fraction::ZERO {
                out.remove(i);
                mk.cancel(&[a, b]);
                return Some(sum(out, a, mk));
            }
            let mut parts = Vec::new();
            if total.abs() != Fraction::ONE || p.rest.is_empty() {
                let from: Vec<&Expr> = [p.source, q.source].into_iter().flatten().collect();
                if from.is_empty() {
                    let n = mk.from(Node::Num(total.abs()), b.id);
                    parts.push(n);
                } else {
                    parts.push(mk.num(total.abs(), &from));
                }
            }
            for (x, y) in p.rest.iter().zip(&q.rest) {
                mk.joins(y, x);
                parts.push((*x).clone());
            }
            let one = product(parts, a, mk);
            out[i] = match (&a.node, total.is_negative()) {
                (Node::Neg(_), true) => Expr {
                    id: a.id,
                    node: Node::Neg(one.into()),
                },
                (_, minus) => negated(minus, one, mk),
            };
            return Some(sum(out, a, mk));
        }
    }
    None
}

/// (2x + 4)/2 = x + 2, when the bottom number divides every part.
fn divide_each(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Quotient(top, bottom) = &e.node else {
        return None;
    };
    let (Node::Sum(v), Some(d)) = (&top.node, number(bottom)) else {
        return None;
    };
    let mut out = Vec::new();
    for t in v {
        let p = term(t)?;
        let share = p.value.over(d)?;
        let source = p.source?;
        if !share.is_whole() {
            return None;
        }
        let mut parts = Vec::new();
        if share.abs() != Fraction::ONE || p.rest.is_empty() {
            parts.push(mk.num(share.abs(), &[source]));
        } else {
            mk.gone(source, p.rest[0].id);
        }
        parts.extend(p.rest.into_iter().cloned());
        let one = product(parts, t, mk);
        out.push(match (&t.node, share.is_negative()) {
            (Node::Neg(_), true) => Expr {
                id: t.id,
                node: Node::Neg(one.into()),
            },
            (_, minus) => negated(minus, one, mk),
        });
    }
    let first = out.first()?.id;
    mk.gone(bottom, first);
    Some(sum(out, top, mk))
}

/// sin(u)^2 + cos(u)^2 = 1, the one trig fact the tool uses (DE-Q7).
fn sin_cos_one(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Sum(v) = &e.node else { return None };
    let square = |e: &Expr| -> Option<(Fraction, Func, Expr)> {
        let t = term(e)?;
        let [f] = t.rest.as_slice() else { return None };
        let (b, n, _) = power_of(f);
        match &b.node {
            Node::Call(f @ (Func::Sin | Func::Cos), u) if n == Fraction::whole(2) => {
                Some((t.value, *f, u.as_ref().clone()))
            }
            _ => None,
        }
    };
    for (i, a) in v.iter().enumerate() {
        let Some((p, f, u)) = square(a) else { continue };
        for (j, b) in v.iter().enumerate().skip(i + 1) {
            let Some((q, g, w)) = square(b) else { continue };
            if p != q || f == g || !u.same(&w) {
                continue;
            }
            let mut out = v.clone();
            out.remove(j);
            out[i] = mk.signed(p, &[a, b]);
            return Some(sum(out, a, mk));
        }
    }
    None
}

/// The brackets and powers of e that every term of a sum shares.
fn shared(v: &[Expr], keep: impl Fn(&Expr) -> bool) -> Vec<(Expr, Fraction)> {
    let mut out: Vec<(Expr, Fraction)> = Vec::new();
    let Some(first) = v.first() else { return out };
    for f in factors(first).1 {
        let (base, n, _) = power_of(f);
        if !matches!(base.node, Node::Sum(_) | Node::Exp(_))
            || !n.is_whole()
            || n.is_negative()
            || !keep(base)
        {
            continue;
        }
        let least = v[1..].iter().try_fold(n, |least, t| {
            let m = factors(t)
                .1
                .iter()
                .map(|g| power_of(g))
                .find(|(b, m, _)| b.same(base) && m.is_whole() && !m.is_negative())?
                .1;
            Some(if m.compare(least).is_lt() { m } else { least })
        });
        if let Some(n) = least {
            out.push((base.clone(), n));
        }
    }
    out
}

fn degree(e: &Expr) -> Option<Fraction> {
    let t = term(e)?;
    match t.rest.as_slice() {
        [] => Some(Fraction::ZERO),
        [f] => {
            let (b, n, _) = power_of(f);
            (b.node == Node::X).then_some(n)
        }
        _ => None,
    }
}

/// Writes a sum as what its terms share, times what is left of each.
fn take_out(e: &Expr, v: &[Expr], common: &[(Expr, Fraction)], mk: &mut Maker) -> Expr {
    let mut front: Vec<Expr> = Vec::new();
    let mut rest: Vec<Expr> = Vec::new();
    for t in v {
        let (minus, parts) = factors(t);
        let mut left: Vec<Expr> = Vec::new();
        for f in parts {
            let (base, n, _) = power_of(f);
            let Some(k) = common.iter().position(|(b, _)| b.same(base)) else {
                left.push(f.clone());
                continue;
            };
            let take = common[k].1;
            let more = n.minus(take).unwrap_or(Fraction::ZERO);
            if front.len() <= k {
                // the first term's own factor goes to the front
                let mut kept = f.clone();
                if more != Fraction::ZERO {
                    left.push(raise(&mk.copy(f), more, mk));
                    kept = raise(f, take, mk);
                }
                front.push(kept);
                continue;
            }
            let whole = &front[k];
            if more == Fraction::ZERO {
                if f.same(whole) {
                    mk.joins(f, whole);
                } else {
                    mk.gone(f, whole.id);
                }
            } else {
                left.push(raise(f, more, mk));
            }
        }
        if left.is_empty() {
            let source = front.first().map_or(t.id, |f| f.id);
            left.push(mk.from(Node::Num(Fraction::ONE), source));
        }
        let one = product(left, t, mk);
        rest.push(match &t.node {
            Node::Neg(_) if minus => Expr {
                id: t.id,
                node: Node::Neg(one.into()),
            },
            _ => negated(minus, one, mk),
        });
    }
    // (2x + 1), not (1 + 2x)
    if rest.iter().all(|t| degree(t).is_some()) {
        rest.sort_by(|a, b| match (degree(a), degree(b)) {
            (Some(p), Some(q)) => q.compare(p),
            _ => std::cmp::Ordering::Equal,
        });
    }
    let rest = sum(rest, e, mk);
    let (mut all, after): (Vec<Expr>, Vec<Expr>) = front
        .into_iter()
        .partition(|f| matches!(power_of(f).0.node, Node::Sum(_)));
    all.push(rest);
    all.extend(after);
    mk.make(Node::Product(all))
}

fn share(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Sum(v) = &e.node else { return None };
    let common = shared(v, |_| true);
    if common.is_empty() {
        return None;
    }
    Some(take_out(e, v, &common, mk))
}

/// The same for the top of a quotient, when the bottom has the factor too.
fn share_with_bottom(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Quotient(top, bottom) = &e.node else {
        return None;
    };
    let Node::Sum(v) = &top.node else { return None };
    let below: Vec<&Expr> = flat(bottom).into_iter().map(|f| power_of(f).0).collect();
    let common = shared(v, |b| below.iter().any(|c| c.same(b)));
    if common.is_empty() {
        return None;
    }
    let new = take_out(top, v, &common, mk);
    Some(Expr {
        id: e.id,
        node: Node::Quotient(new.into(), bottom.clone()),
    })
}

/// Most terms the top of a quotient is multiplied out to.
const MOST_TERMS: usize = 12;

/// One product of powers of x: its number, its power, and where they are from.
#[derive(Clone)]
struct Piece {
    value: Fraction,
    power: i64,
    numbers: Vec<Expr>,
    letters: Vec<Expr>,
    marks: Vec<Expr>,
}

/// A factor as a sum of pieces, when it holds just powers of x.
fn pieces(e: &Expr) -> Option<Vec<Piece>> {
    let blank = Piece {
        value: Fraction::ONE,
        power: 0,
        numbers: Vec::new(),
        letters: Vec::new(),
        marks: Vec::new(),
    };
    match &e.node {
        Node::Num(f) => Some(vec![Piece {
            value: *f,
            numbers: vec![e.clone()],
            ..blank
        }]),
        Node::X => Some(vec![Piece {
            power: 1,
            letters: vec![e.clone()],
            ..blank
        }]),
        Node::Neg(a) => Some(
            pieces(a)?
                .into_iter()
                .map(|p| Piece {
                    value: p.value.negated(),
                    ..p
                })
                .collect(),
        ),
        Node::Sum(v) => {
            let mut out = Vec::new();
            for t in v {
                out.extend(pieces(t)?);
            }
            Some(out)
        }
        Node::Product(v) => {
            let mut out = vec![blank];
            for f in v {
                let next = pieces(f)?;
                let mut all = Vec::new();
                for a in &out {
                    for b in &next {
                        let mut p = a.clone();
                        p.value = a.value.times(b.value)?;
                        p.power += b.power;
                        p.numbers.extend(b.numbers.iter().cloned());
                        p.letters.extend(b.letters.iter().cloned());
                        p.marks.extend(b.marks.iter().cloned());
                        all.push(p);
                    }
                }
                if all.len() > MOST_TERMS {
                    return None;
                }
                out = all;
            }
            Some(out)
        }
        Node::Power(b, n) => {
            let k = n.exact()?;
            if !k.is_whole() || k.num() < 1 {
                return None;
            }
            if b.node == Node::X {
                return Some(vec![Piece {
                    power: k.num(),
                    letters: vec![b.as_ref().clone()],
                    marks: vec![n.as_ref().clone()],
                    ..blank
                }]);
            }
            if k.num() > 3 {
                return None;
            }
            let v = vec![b.as_ref().clone(); usize::try_from(k.num()).ok()?];
            pieces(&Expr {
                id: e.id,
                node: Node::Product(v),
            })
        }
        _ => None,
    }
}

fn multiply_out(e: &Expr, mk: &mut Maker) -> Option<Expr> {
    let Node::Quotient(top, bottom) = &e.node else {
        return None;
    };
    let Node::Sum(v) = &top.node else { return None };
    let bracket = |t: &Expr| {
        factors(t)
            .1
            .iter()
            .any(|f| matches!(power_of(f).0.node, Node::Sum(_)))
    };
    if !v.iter().any(bracket) {
        return None;
    }
    let mut out = Vec::new();
    for p in pieces(top)? {
        if p.value == Fraction::ZERO {
            continue;
        }
        let mut parts = Vec::new();
        let nums: Vec<&Expr> = p.numbers.iter().collect();
        if p.value.abs() != Fraction::ONE || p.power == 0 {
            parts.push(mk.num(p.value.abs(), &nums));
        }
        if let Some(x) = p.letters.first() {
            let x2 = mk.reuse(x);
            for y in &p.letters[1..] {
                mk.gone(y, x2.id);
            }
            parts.push(if p.power == 1 {
                x2
            } else {
                let marks: Vec<&Expr> = p.marks.iter().collect();
                let n = if marks.is_empty() {
                    mk.from(Node::Num(Fraction::whole(p.power)), x.id)
                } else {
                    mk.num(Fraction::whole(p.power), &marks)
                };
                mk.make(Node::Power(x2.into(), n.into()))
            });
        }
        let one = product(parts, top, mk);
        // a 1 that was multiplied in goes into what it multiplied
        for n in nums {
            mk.gone(n, one.id);
        }
        out.push(negated(p.value.is_negative(), one, mk));
    }
    let new = sum(out, top, mk);
    Some(Expr {
        id: e.id,
        node: Node::Quotient(new.into(), bottom.clone()),
    })
}
