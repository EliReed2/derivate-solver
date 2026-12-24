//! Reads what the student typed. Typing with two meanings is sent back with
//! both of them (DE-Q6), because a wrong guess gives a right answer to the
//! wrong problem.

use crate::eval;
use crate::expr::{Expr, Func, Id, Node};
use crate::fraction::Fraction;
use crate::num::Num;

/// DE-Q8.
pub const MAX_CHARS: usize = 40;
pub const MAX_NUMBER: i64 = 999;
pub const MAX_POWER: i64 = 20;
pub const MAX_ROOT: i64 = 9;

/// A stretch of the typed text, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hint {
    Empty,
    /// Nothing the tool knows can stand here.
    Unexpected,
    /// The text stops where something should follow.
    Unfinished,
    /// `sin x` where `sin(x)` is needed.
    NeedsBrackets(&'static str),
    NeverClosed,
    NeverOpened,
    /// An equals sign: the student types the function alone.
    Equals,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    CannotRead(Hint, Span),
    /// Not supported yet, with the part named.
    NotYet(String, Span),
    Decimal(Span),
    TwoReadings(String, String, Span),
    TooManyCharacters,
    NumberTooLarge(Span),
    PowerOutOfRange(Span),
    NoValue(Span),
}

impl Refusal {
    pub fn span(&self) -> Option<Span> {
        match self {
            Refusal::TooManyCharacters | Refusal::CannotRead(Hint::Empty, _) => None,
            Refusal::CannotRead(_, s)
            | Refusal::NotYet(_, s)
            | Refusal::Decimal(s)
            | Refusal::TwoReadings(_, _, s)
            | Refusal::NumberTooLarge(s)
            | Refusal::PowerOutOfRange(s)
            | Refusal::NoValue(s) => Some(*s),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Name {
    Call(Func),
    Sqrt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Num(i64),
    X,
    E,
    Name(Name),
    Plus,
    Minus,
    Times,
    Over,
    Hat,
    Open,
    Close,
}

#[derive(Debug, Clone, Copy)]
struct Token {
    kind: Kind,
    span: Span,
}

const NAMES: [(&str, Name); 5] = [
    ("sqrt", Name::Sqrt),
    ("sin", Name::Call(Func::Sin)),
    ("cos", Name::Call(Func::Cos)),
    ("tan", Name::Call(Func::Tan)),
    ("ln", Name::Call(Func::Ln)),
];

/// Names a calculus student may well type. Longest first where one starts
/// with another.
const LATER: [&str; 17] = [
    "arcsin", "arccos", "arctan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "sec", "csc", "cot", "log",
    "exp", "abs", "cbrt", "pi",
];

fn tokens(typed: &[char]) -> Result<Vec<Token>, Refusal> {
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    let starts = |i: usize, word: &str| {
        word.chars()
            .enumerate()
            .all(|(k, w)| typed.get(i + k).is_some_and(|c| c.to_ascii_lowercase() == w))
    };
    while i < typed.len() {
        let c = typed[i];
        let one = Span { from: i, to: i + 1 };
        let simple = match c {
            c if c.is_whitespace() => {
                i += 1;
                continue;
            }
            '+' | '＋' => Kind::Plus,
            // hyphen, the dashes a phone puts in, and the true minus sign
            '-' | '‐' | '‑' | '‒' | '–' | '—' | '−' => Kind::Minus,
            '*' | '×' | '·' | '⋅' | '∙' => Kind::Times,
            '/' | '÷' => Kind::Over,
            '^' => Kind::Hat,
            '(' => Kind::Open,
            ')' => Kind::Close,
            '√' => Kind::Name(Name::Sqrt),
            'π' => return Err(Refusal::NotYet("π".into(), one)),
            '|' => return Err(Refusal::NotYet("|".into(), one)),
            '²' | '³' => {
                out.push(Token {
                    kind: Kind::Hat,
                    span: one,
                });
                Kind::Num(if c == '²' { 2 } else { 3 })
            }
            '.' | ',' => return Err(Refusal::Decimal(one)),
            c if c.is_ascii_digit() => {
                let to = i + typed[i..].iter().take_while(|c| c.is_ascii_digit()).count();
                let span = Span { from: i, to };
                if typed.get(to).is_some_and(|c| *c == '.' || *c == ',') {
                    return Err(Refusal::Decimal(Span { from: i, to: to + 1 }));
                }
                let n = typed[i..to].iter().fold(0i64, |n, c| {
                    (n * 10 + i64::from(c.to_digit(10).unwrap_or(0))).min(MAX_NUMBER + 1)
                });
                if n > MAX_NUMBER {
                    return Err(Refusal::NumberTooLarge(span));
                }
                out.push(Token {
                    kind: Kind::Num(n),
                    span,
                });
                i = to;
                continue;
            }
            c if c.is_alphabetic() => {
                if let Some(word) = LATER.iter().find(|w| starts(i, w)) {
                    let to = i + word.len();
                    return Err(Refusal::NotYet((*word).into(), Span { from: i, to }));
                }
                if let Some((word, name)) = NAMES.iter().find(|(w, _)| starts(i, w)) {
                    let to = i + word.len();
                    out.push(Token {
                        kind: Kind::Name(*name),
                        span: Span { from: i, to },
                    });
                    i = to;
                    continue;
                }
                match c {
                    'x' | 'X' => Kind::X,
                    'e' | 'E' => Kind::E,
                    other => return Err(Refusal::NotYet(other.to_string(), one)),
                }
            }
            _ => return Err(Refusal::CannotRead(Hint::Unexpected, one)),
        };
        out.push(Token {
            kind: simple,
            span: one,
        });
        i += 1;
    }
    Ok(out)
}

struct Reader<'a> {
    typed: &'a [char],
    tokens: Vec<Token>,
    at: usize,
    next: Id,
}

type Read = Result<Expr, Refusal>;

impl Reader<'_> {
    fn peek(&self) -> Option<Kind> {
        self.tokens.get(self.at).map(|t| t.kind)
    }

    fn take(&mut self, kind: Kind) -> bool {
        let yes = self.peek() == Some(kind);
        self.at += usize::from(yes);
        yes
    }

    /// Where the next token is, or just past the end.
    fn here(&self) -> Span {
        let end = self.typed.len();
        self.tokens
            .get(self.at)
            .map_or(Span { from: end, to: end }, |t| t.span)
    }

    fn since(&self, first: usize) -> Span {
        let from = self.tokens.get(first).map_or(0, |t| t.span.from);
        let last = self.at.max(first + 1) - 1;
        let to = self.tokens.get(last).map_or(self.typed.len(), |t| t.span.to);
        Span { from, to }
    }

    fn source(&self, s: Span) -> String {
        self.typed[s.from..s.to]
            .iter()
            .collect::<String>()
            .trim()
            .to_string()
    }

    fn make(&mut self, node: Node) -> Expr {
        self.next += 1;
        Expr { id: self.next, node }
    }

    fn stuck(&self) -> Refusal {
        let hint = match self.peek() {
            None => Hint::Unfinished,
            Some(Kind::Close) => Hint::NeverOpened,
            Some(_) => Hint::Unexpected,
        };
        Refusal::CannotRead(hint, self.here())
    }

    fn sum(&mut self) -> Read {
        let mut parts = vec![self.signed_product()?];
        loop {
            let minus = match self.peek() {
                Some(Kind::Plus) => false,
                Some(Kind::Minus) => true,
                _ => break,
            };
            self.at += 1;
            let part = self.signed_product()?;
            parts.push(if minus {
                self.make(Node::Neg(part.into()))
            } else {
                part
            });
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            self.make(Node::Sum(parts))
        })
    }

    /// A minus sign in front covers the whole product: -x^2 is -(x^2).
    fn signed_product(&mut self) -> Read {
        let minus = self.take(Kind::Minus);
        if !minus {
            self.take(Kind::Plus);
        }
        let p = self.product()?;
        Ok(if minus { self.make(Node::Neg(p.into())) } else { p })
    }

    fn signed_factor(&mut self) -> Read {
        let minus = self.take(Kind::Minus);
        let p = self.factor()?;
        Ok(if minus { self.make(Node::Neg(p.into())) } else { p })
    }

    fn starts_factor(&self) -> bool {
        matches!(self.peek(), Some(Kind::X | Kind::E | Kind::Name(_) | Kind::Open))
    }

    fn times(&mut self, left: Expr, right: Expr) -> Expr {
        match left.node {
            Node::Product(mut v) => {
                v.push(right);
                Expr {
                    id: left.id,
                    node: Node::Product(v),
                }
            }
            _ => self.make(Node::Product(vec![left, right])),
        }
    }

    fn product(&mut self) -> Read {
        let first = self.at;
        let mut out = self.factor()?;
        // a product the student put in brackets stays one factor
        let mut closed = true;
        loop {
            let explicit = self.take(Kind::Times);
            if explicit || self.starts_factor() {
                let next = if explicit {
                    self.signed_factor()?
                } else {
                    self.factor()?
                };
                out = if closed {
                    self.make(Node::Product(vec![out, next]))
                } else {
                    self.times(out, next)
                };
                closed = false;
            } else if self.peek() == Some(Kind::Over) {
                let top = self.source(self.since(first));
                self.at += 1;
                let under = self.at;
                let bottom = self.signed_factor()?;
                if self.starts_factor() {
                    let below = self.source(self.since(under));
                    let after = self.at;
                    self.factor()?;
                    let rest = self.source(self.since(after));
                    let gap = if rest.starts_with(|c: char| c.is_alphabetic() && c != 'x' && c != 'X') {
                        " "
                    } else {
                        ""
                    };
                    return Err(Refusal::TwoReadings(
                        format!("({top}/{below}){gap}{rest}"),
                        format!("{top}/({below}{gap}{rest})"),
                        self.since(first),
                    ));
                }
                out = self.divide(out, bottom);
                closed = true;
            } else {
                return Ok(out);
            }
        }
    }

    /// 1/2 is one number; 2/4 stays as typed until a step shortens it.
    fn divide(&mut self, a: Expr, b: Expr) -> Expr {
        if let (Node::Num(p), Node::Num(q)) = (&a.node, &b.node) {
            if let Some(f) = p.over(*q) {
                if f.den() > 1 && f.num() == p.num() && p.is_whole() {
                    return self.make(Node::Num(f));
                }
            }
        }
        self.make(Node::Quotient(a.into(), b.into()))
    }

    fn factor(&mut self) -> Read {
        let first = self.at;
        let base = match self.peek() {
            Some(Kind::Num(n)) => {
                self.at += 1;
                self.make(Node::Num(Fraction::whole(n)))
            }
            Some(Kind::X) => {
                self.at += 1;
                self.make(Node::X)
            }
            Some(Kind::E) => {
                self.at += 1;
                self.make(Node::E)
            }
            Some(Kind::Open) => self.bracket()?,
            Some(Kind::Name(name)) => {
                self.at += 1;
                self.call(name, first)?
            }
            _ => return Err(self.stuck()),
        };
        if !self.take(Kind::Hat) {
            return Ok(base);
        }
        self.raised(base, first)
    }

    fn bracket(&mut self) -> Read {
        let open = self.here();
        self.at += 1;
        let inner = self.sum()?;
        if self.take(Kind::Close) {
            return Ok(inner);
        }
        Err(match self.peek() {
            None => Refusal::CannotRead(Hint::NeverClosed, open),
            Some(_) => self.stuck(),
        })
    }

    fn call(&mut self, name: Name, first: usize) -> Read {
        // sin^2(x) is the usual way to write sin(x)^2
        let mut squared = None;
        if self.peek() == Some(Kind::Hat) {
            self.at += 1;
            match self.peek() {
                Some(Kind::Num(n)) if n > 0 => {
                    self.at += 1;
                    squared = Some(n);
                }
                _ => {
                    let bracketed = self.peek() == Some(Kind::Open);
                    self.signed_factor()?;
                    let span = self.since(first);
                    let part = self.source(span);
                    let part = if bracketed { part } else { part.replace(' ', "") };
                    return Err(Refusal::NotYet(part, span));
                }
            }
        }
        let word = match name {
            Name::Sqrt => "sqrt",
            Name::Call(f) => f.name(),
        };
        if self.peek() != Some(Kind::Open) {
            return Err(Refusal::CannotRead(Hint::NeedsBrackets(word), self.since(first)));
        }
        let inner = Box::new(self.bracket()?);
        let out = self.make(match name {
            Name::Sqrt => Node::Sqrt(inner),
            Name::Call(f) => Node::Call(f, inner),
        });
        match squared {
            None => Ok(out),
            Some(n) => {
                if n > MAX_POWER {
                    return Err(Refusal::PowerOutOfRange(self.since(first)));
                }
                let n = self.make(Node::Num(Fraction::whole(n)));
                Ok(self.make(Node::Power(out.into(), n.into())))
            }
        }
    }

    fn raised(&mut self, base: Expr, first: usize) -> Read {
        let start = self.at;
        let below = self.source(Span {
            from: self.tokens[first].span.from,
            to: self.tokens[start - 1].span.from,
        });
        let minus = self.take(Kind::Minus);
        let number = matches!(self.peek(), Some(Kind::Num(_)));
        let n = match self.peek() {
            Some(Kind::Num(n)) => {
                self.at += 1;
                self.make(Node::Num(Fraction::whole(n)))
            }
            Some(Kind::X) => {
                self.at += 1;
                self.make(Node::X)
            }
            Some(Kind::E) => {
                self.at += 1;
                self.make(Node::E)
            }
            Some(Kind::Open) => self.bracket()?,
            Some(Kind::Name(name)) => {
                let from = self.at;
                self.at += 1;
                self.call(name, from)?
            }
            _ => return Err(self.stuck()),
        };
        let up = self.source(self.since(start));
        // e^3x, x^2^3 and x^1/2 each have two meanings
        let touching = |r: &Self| r.at > 0 && r.here().from == r.tokens[r.at - 1].span.to;
        if number && self.peek() == Some(Kind::X) && touching(self) {
            self.at += 1;
            return Err(Refusal::TwoReadings(
                format!("({below}^{up})x"),
                format!("{below}^({up}x)"),
                self.since(first),
            ));
        }
        if self.take(Kind::Hat) {
            let from = self.at;
            self.signed_factor()?;
            let more = self.source(self.since(from));
            return Err(Refusal::TwoReadings(
                format!("({below}^{up})^{more}"),
                format!("{below}^({up}^{more})"),
                self.since(first),
            ));
        }
        if number && n.is_num(1) && self.peek() == Some(Kind::Over) {
            if let Some(Kind::Num(d)) = self.tokens.get(self.at + 1).map(|t| t.kind) {
                self.at += 2;
                return Err(Refusal::TwoReadings(
                    format!("({below}^{up})/{d}"),
                    format!("{below}^({up}/{d})"),
                    self.since(first),
                ));
            }
        }
        let n = if minus { self.make(Node::Neg(n.into())) } else { n };
        if base.node == Node::E {
            return Ok(Expr {
                id: base.id,
                node: Node::Exp(n.into()),
            });
        }
        let span = self.since(first);
        let Some(value) = n.exact() else {
            // x^(1/0) has no value; x^x and 2^x are for a later version
            return Err(if n.has_x() || eval::value(&n, Num::ZERO).is_some() {
                Refusal::NotYet(self.source(span), span)
            } else {
                Refusal::NoValue(span)
            });
        };
        let largest = Fraction::whole(MAX_POWER);
        if value.abs().compare(largest).is_gt() || value.den() > MAX_ROOT {
            return Err(Refusal::PowerOutOfRange(span));
        }
        let n = Expr {
            id: n.id,
            node: Node::Num(value),
        };
        Ok(self.make(Node::Power(base.into(), n.into())))
    }
}

/// The typed function, or why it cannot be used.
pub fn parse(typed: &str) -> Read {
    let chars: Vec<char> = typed.chars().collect();
    let whole = Span {
        from: 0,
        to: chars.len(),
    };
    if typed.trim().is_empty() {
        return Err(Refusal::CannotRead(Hint::Empty, whole));
    }
    if typed.trim().chars().count() > MAX_CHARS {
        return Err(Refusal::TooManyCharacters);
    }
    if let Some(i) = chars.iter().position(|c| *c == '=') {
        return Err(Refusal::CannotRead(Hint::Equals, Span { from: i, to: i + 1 }));
    }
    let mut r = Reader {
        tokens: tokens(&chars)?,
        typed: &chars,
        at: 0,
        next: 0,
    };
    let out = r.sum()?;
    if r.peek().is_some() {
        return Err(r.stuck());
    }
    // 1/0 and ln(-1) have no value for any x
    let none = |e: &Expr| !e.has_x() && eval::value(e, Num::ZERO).is_none();
    let zero = |e: &Expr| !e.has_x() && eval::value(e, Num::ZERO).is_some_and(Num::is_zero);
    let broken = out.all().into_iter().any(|e| {
        none(e)
            || match &e.node {
                Node::Quotient(_, b) => zero(b),
                Node::Power(b, n) => zero(b) && n.exact().is_some_and(Fraction::is_negative),
                _ => false,
            }
    });
    if broken {
        return Err(Refusal::NoValue(whole));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(typed: &str) -> String {
        parse(typed).map_or_else(|r| format!("{r:?}"), |e| e.text())
    }

    #[test]
    fn a_tree_prints_as_it_was_typed() {
        for (typed, read) in [
            ("5", "5"),
            ("4x^3 - 2x^2 + 7x - 5", "4x^3 − 2x^2 + 7x − 5"),
            ("1/x", "1/x"),
            ("sqrt(x)", "sqrt(x)"),
            ("(3x + 1)^2", "(3x + 1)^2"),
            ("x^2 sin(x)", "x^2 sin(x)"),
            ("x/(x + 1)", "x/(x + 1)"),
            ("x e^(2x)", "x e^(2x)"),
            ("sin(e^(3x))", "sin(e^(3x))"),
            ("(1/2)x^(-3)", "(1/2)x^(−3)"),
            ("x^(2/4)", "x^(1/2)"),
            ("-(x - 1)/(2x)", "−(x − 1)/(2x)"),
            ("x*-2", "x(−2)"),
        ] {
            assert_eq!(text(typed), read, "{typed}");
        }
    }

    #[test]
    fn spaces_dashes_and_capitals_do_not_matter() {
        for typed in ["x^2sin(x)", " X ^ 2 * SIN( x ) ", "x²·sin(x)", "x^2 × sin(x)"] {
            assert_eq!(text(typed), "x^2 sin(x)", "{typed}");
        }
        assert_eq!(text("x–1"), "x − 1");
        assert_eq!(text("sin^2(x)"), "sin(x)^2");
        assert_eq!(text("+x + -2"), text("x+-2"));
    }

    #[test]
    fn minus_x_squared_is_negative_at_two() {
        let v = |typed: &str| {
            eval::value(&parse(typed).unwrap(), Num::whole(2))
                .unwrap()
                .text(3)
        };
        assert_eq!(v("-x^2"), "−4");
        assert_eq!(v("(-x)^2"), "4");
        assert_eq!(v("8/x/2"), "2");
        assert_eq!(v("x^3 - x - 1"), "5");
    }

    fn readings(typed: &str) -> (String, String) {
        match parse(typed) {
            Err(Refusal::TwoReadings(a, b, _)) => (a, b),
            other => panic!("{typed}: {other:?}"),
        }
    }

    #[test]
    fn one_over_2x_asks_for_parentheses() {
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(readings("1/2x"), pair("(1/2)x", "1/(2x)"));
        assert_eq!(readings("e^3x"), pair("(e^3)x", "e^(3x)"));
        assert_eq!(readings("x^2^3"), pair("(x^2)^3", "x^(2^3)"));
        assert_eq!(readings("x^1/2"), pair("(x^1)/2", "x^(1/2)"));
        assert_eq!(readings("1/x sin(x)"), pair("(1/x) sin(x)", "1/(x sin(x))"));
    }

    #[test]
    fn both_readings_offered_can_be_typed() {
        for typed in [
            "1/2x",
            "e^3x",
            "e^-2x",
            "x^2^3",
            "x^1/2",
            "1/x sin(x)",
            "x/2(x+1)",
        ] {
            let (a, b) = readings(typed);
            assert!(parse(&a).is_ok(), "{a}");
            assert!(parse(&b).is_ok(), "{b}");
        }
    }

    fn not_yet(typed: &str) -> String {
        match parse(typed) {
            Err(Refusal::NotYet(part, _)) => part,
            other => panic!("{typed}: {other:?}"),
        }
    }

    #[test]
    fn x_to_the_x_is_not_supported_yet() {
        assert_eq!(not_yet("x^x"), "x^x");
        assert_eq!(not_yet("2^x + 1"), "2^x");
        assert_eq!(not_yet("sin^(-1)(x)"), "sin^(-1)");
        assert_eq!(not_yet("sec(x)"), "sec");
        assert_eq!(not_yet("x^ln(2)"), "x^ln(2)");
        assert!(matches!(parse("1.5x"), Err(Refusal::Decimal(_))));
    }

    #[test]
    fn x_squared_plus_y_is_not_supported_yet() {
        assert_eq!(not_yet("x^2 + y"), "y");
        assert_eq!(
            parse("x^2 + y").unwrap_err().span(),
            Some(Span { from: 6, to: 7 })
        );
    }

    fn hint(typed: &str) -> (Hint, usize) {
        match parse(typed) {
            Err(Refusal::CannotRead(h, s)) => (h, s.from),
            other => panic!("{typed}: {other:?}"),
        }
    }

    #[test]
    fn three_x_plus_star_two_cannot_be_read() {
        assert_eq!(hint("3x + * 2"), (Hint::Unexpected, 5));
        assert_eq!(hint("3x +"), (Hint::Unfinished, 4));
        assert_eq!(hint("(x + 1"), (Hint::NeverClosed, 0));
        assert_eq!(hint("x + 1)"), (Hint::NeverOpened, 5));
        assert_eq!(hint("sin x"), (Hint::NeedsBrackets("sin"), 0));
        assert_eq!(hint("y = x"), (Hint::Equals, 2).clone());
        assert_eq!(hint("  "), (Hint::Empty, 0));
    }

    #[test]
    fn what_has_no_value_is_refused_as_that() {
        for typed in ["1/0", "ln(-1)", "x + sqrt(-4)", "0^-1", "x^(1/0)", "x/(2 - 2)"] {
            assert!(
                matches!(parse(typed), Err(Refusal::NoValue(_))),
                "{typed}: {}",
                text(typed)
            );
        }
    }

    #[test]
    fn the_limits_hold_at_their_edges() {
        assert!(parse("999x^20").is_ok());
        assert!(matches!(parse("1000x"), Err(Refusal::NumberTooLarge(_))));
        assert!(matches!(parse("x^21"), Err(Refusal::PowerOutOfRange(_))));
        assert!(matches!(parse("x^-21"), Err(Refusal::PowerOutOfRange(_))));
        assert!(parse("x^(1/9)").is_ok());
        assert!(matches!(parse("x^(1/10)"), Err(Refusal::PowerOutOfRange(_))));
        assert!(parse(&"x".repeat(40)).is_ok());
        assert_eq!(parse(&"x".repeat(41)), Err(Refusal::TooManyCharacters));
    }
}
