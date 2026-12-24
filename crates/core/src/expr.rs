//! A function as a tree. Every node has an id, which the symbols on the stage
//! are named after: a node that lasts from one step to the next keeps its id,
//! and that is what lets its symbols glide instead of blink (DE-4).
//!
//! A number in a tree is never negative, except as an exponent; the minus
//! sign is a node of its own.

use crate::fraction::Fraction;

pub type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Ln,
}

impl Func {
    pub fn name(self) -> &'static str {
        match self {
            Func::Sin => "sin",
            Func::Cos => "cos",
            Func::Tan => "tan",
            Func::Ln => "ln",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Num(Fraction),
    X,
    /// The number e on its own.
    E,
    Sum(Vec<Expr>),
    Product(Vec<Expr>),
    Quotient(Box<Expr>, Box<Expr>),
    /// A base and a constant exponent.
    Power(Box<Expr>, Box<Expr>),
    /// e to a power.
    Exp(Box<Expr>),
    Call(Func, Box<Expr>),
    Sqrt(Box<Expr>),
    Neg(Box<Expr>),
    /// A derivative still to do, written with a prime mark (DE-Q3).
    Prime(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub id: Id,
    pub node: Node,
}

/// What stands between two factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    Touching,
    Space,
    Dot,
}

impl Expr {
    pub fn children(&self) -> Vec<&Expr> {
        match &self.node {
            Node::Num(_) | Node::X | Node::E => Vec::new(),
            Node::Sum(v) | Node::Product(v) => v.iter().collect(),
            Node::Quotient(a, b) | Node::Power(a, b) => vec![a, b],
            Node::Exp(a) | Node::Call(_, a) | Node::Sqrt(a) | Node::Neg(a) | Node::Prime(a) => vec![a],
        }
    }

    pub fn children_mut(&mut self) -> Vec<&mut Expr> {
        match &mut self.node {
            Node::Num(_) | Node::X | Node::E => Vec::new(),
            Node::Sum(v) | Node::Product(v) => v.iter_mut().collect(),
            Node::Quotient(a, b) | Node::Power(a, b) => vec![a, b],
            Node::Exp(a) | Node::Call(_, a) | Node::Sqrt(a) | Node::Neg(a) | Node::Prime(a) => vec![a],
        }
    }

    /// This node and everything under it, outside first.
    pub fn all(&self) -> Vec<&Expr> {
        let mut out = vec![self];
        for c in self.children() {
            out.extend(c.all());
        }
        out
    }

    pub fn ids(&self) -> Vec<Id> {
        self.all().iter().map(|e| e.id).collect()
    }

    pub fn find(&self, id: Id) -> Option<&Expr> {
        self.all().into_iter().find(|e| e.id == id)
    }

    /// Puts `new` where the node `id` is.
    pub fn replace(&mut self, id: Id, new: Expr) {
        if self.id == id {
            *self = new;
            return;
        }
        for c in self.children_mut() {
            if c.ids().contains(&id) {
                c.replace(id, new);
                return;
            }
        }
    }

    /// Whether x appears in it.
    pub fn has_x(&self) -> bool {
        self.all().iter().any(|e| e.node == Node::X)
    }

    pub fn has_prime(&self) -> bool {
        self.all().iter().any(|e| matches!(e.node, Node::Prime(_)))
    }

    /// The same expression, whatever the ids.
    pub fn same(&self, o: &Expr) -> bool {
        let kind = self.same_symbol(o);
        let (a, b) = (self.children(), o.children());
        kind && a.len() == b.len() && a.iter().zip(&b).all(|(p, q)| p.same(q))
    }

    /// Whether two nodes with the same id put the same symbol on the stage.
    pub fn same_symbol(&self, o: &Expr) -> bool {
        match (&self.node, &o.node) {
            (Node::Num(a), Node::Num(b)) => a == b,
            (Node::Call(f, _), Node::Call(g, _)) => f == g,
            (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
        }
    }

    /// The exact value, when it is a number built from whole numbers alone.
    pub fn exact(&self) -> Option<Fraction> {
        match &self.node {
            Node::Num(f) => Some(*f),
            Node::Neg(a) => Some(a.exact()?.negated()),
            Node::Sum(v) => v.iter().try_fold(Fraction::ZERO, |s, e| s.plus(e.exact()?)),
            Node::Product(v) => v.iter().try_fold(Fraction::ONE, |s, e| s.times(e.exact()?)),
            Node::Quotient(a, b) => a.exact()?.over(b.exact()?),
            Node::Power(a, n) => {
                let n = n.exact()?;
                if n.is_whole() {
                    a.exact()?.power(n.num())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn is_num(&self, n: i64) -> bool {
        self.node == Node::Num(Fraction::whole(n))
    }

    // ---- how it is written

    /// Whether this factor needs brackets when it is number `i` in a product.
    pub fn wrapped_as_factor(&self, i: usize) -> bool {
        match &self.node {
            Node::Sum(_) => true,
            Node::Neg(_) => i > 0,
            Node::Product(v) => i > 0 && v.first().is_some_and(|e| matches!(e.node, Node::Neg(_))),
            _ => false,
        }
    }

    pub fn wrapped_as_base(&self) -> bool {
        match &self.node {
            Node::Num(f) => !f.is_whole() || f.is_negative(),
            Node::X | Node::E | Node::Call(..) | Node::Sqrt(_) => false,
            _ => true,
        }
    }

    /// Under a minus sign, or as a later part of a sum.
    pub fn wrapped_as_term(&self) -> bool {
        matches!(self.node, Node::Sum(_) | Node::Neg(_))
    }

    /// What goes between `self` and `next` in a product.
    pub fn join(&self, next: &Expr, next_index: usize) -> Join {
        if let Node::Product(v) = &self.node {
            return v.last().map_or(Join::Dot, |last| last.join(next, next_index));
        }
        // 1(x + 1) and 1x look like slips; a fraction needs its dot
        if self.is_num(1) || matches!(self.node, Node::Quotient(..)) {
            return Join::Dot;
        }
        if next.wrapped_as_factor(next_index) {
            return Join::Touching;
        }
        if let Node::Product(v) = &next.node {
            return v.first().map_or(Join::Dot, |first| self.join(first, 0));
        }
        let before = match &self.node {
            Node::Neg(a) => a.as_ref(),
            _ => self,
        };
        let lead = match &next.node {
            Node::Power(b, _) if !b.wrapped_as_base() => b,
            _ => next,
        };
        let bracket = before.wrapped_as_factor(1);
        match (&before.node, &lead.node) {
            (_, Node::Num(_) | Node::Prime(_) | Node::Quotient(..)) => Join::Dot,
            (_, Node::Power(..)) => Join::Touching,
            (Node::Num(_), Node::X | Node::E | Node::Exp(_)) => Join::Touching,
            (_, Node::X | Node::E | Node::Exp(_)) if bracket => Join::Touching,
            _ => Join::Space,
        }
    }

    fn bracketed(&self, yes: bool) -> String {
        if yes {
            format!("({})", self.text())
        } else {
            self.text()
        }
    }

    /// The expression on one line, the way a student would type it, with a
    /// true minus sign and a raised dot for "times" where one is needed.
    pub fn text(&self) -> String {
        match &self.node {
            Node::Num(f) => f.text(),
            Node::X => "x".into(),
            Node::E => "e".into(),
            Node::Neg(a) => format!("−{}", a.bracketed(a.wrapped_as_term())),
            Node::Prime(a) => format!("({})′", a.text()),
            Node::Sqrt(a) => format!("sqrt({})", a.text()),
            Node::Call(f, a) => format!("{}({})", f.name(), a.text()),
            Node::Exp(a) => match &a.node {
                Node::X => "e^x".into(),
                Node::Num(n) if n.is_whole() && !n.is_negative() => format!("e^{}", n.text()),
                _ => format!("e^({})", a.text()),
            },
            Node::Power(b, n) => {
                let plain = matches!(&n.node, Node::Num(f) if f.is_whole() && !f.is_negative());
                format!("{}^{}", b.bracketed(b.wrapped_as_base()), n.bracketed(!plain))
            }
            Node::Quotient(a, b) => {
                let top = matches!(
                    a.node,
                    Node::Sum(_) | Node::Neg(_) | Node::Quotient(..) | Node::Prime(_)
                ) || matches!(a.node, Node::Num(f) if !f.is_whole())
                    || matches!(&a.node, Node::Product(v) if v.windows(2).any(|w| w[0].join(&w[1], 1) == Join::Dot)
                        || v.iter().any(|e| matches!(e.node, Node::Quotient(..))));
                let bottom = matches!(
                    b.node,
                    Node::Sum(_) | Node::Neg(_) | Node::Quotient(..) | Node::Product(_)
                ) || matches!(b.node, Node::Num(f) if !f.is_whole());
                format!("{}/{}", a.bracketed(top), b.bracketed(bottom))
            }
            Node::Sum(v) => {
                let mut out = String::new();
                for (i, e) in v.iter().enumerate() {
                    match &e.node {
                        _ if i == 0 => out.push_str(&e.bracketed(matches!(e.node, Node::Sum(_)))),
                        Node::Neg(a) => {
                            out.push_str(" − ");
                            out.push_str(&a.bracketed(a.wrapped_as_term()));
                        }
                        _ => {
                            out.push_str(" + ");
                            out.push_str(&e.bracketed(e.wrapped_as_term()));
                        }
                    }
                }
                out
            }
            Node::Product(v) => {
                let mut out = String::new();
                for (i, e) in v.iter().enumerate() {
                    if i > 0 {
                        out.push_str(match v[i - 1].join(e, i) {
                            Join::Touching => "",
                            Join::Space => " ",
                            Join::Dot => " · ",
                        });
                    }
                    let fraction = matches!(e.node, Node::Num(f) if !f.is_whole());
                    out.push_str(&e.bracketed(e.wrapped_as_factor(i) || fraction));
                }
                out
            }
        }
    }
}
