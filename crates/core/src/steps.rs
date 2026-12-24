//! The derivative as a list of steps. The same kind of problem always follows
//! the same method: name the structure, apply the rule that fits, work out
//! each smaller derivative (outside before inside, first factor before
//! second), simplify, and check against the curve.

use std::collections::BTreeMap;

use crate::check::{check, Checked, Fault};
use crate::expr::{Expr, Func, Id, Node};
use crate::fraction::Fraction;
use crate::links::{compose, shows_content, Leave, Links, Maker};
use crate::rules::{apply, rule_for, Rule, Small};
use crate::simplify::{next_move, numbers_alone, Family, Move};

/// What a colour on the stage means (the brief's Style section).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// The rule or operation being applied now.
    Op,
    /// The same, lighting up after the part before it.
    OpNext,
    /// A value just worked out.
    Value,
    Answer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Start,
    Rewrite,
    Spot(Rule),
    Rule(Rule),
    Algebra(Family),
    /// Like terms that add up to nothing.
    TermsCancel,
    WhyMultiply,
    Check,
}

/// A word a caption needs, by the name its string calls it.
pub type Words = Vec<(&'static str, String)>;

#[derive(Debug, Clone)]
pub struct Step {
    pub kind: Kind,
    /// What is on the stage after the step.
    pub tree: Expr,
    /// Whether it is the derivative yet, or still the function.
    pub derived: bool,
    pub links: Links,
    pub tones: BTreeMap<Id, Tone>,
    pub small: Vec<Small>,
    pub words: Words,
    /// How many moves of one kind the step makes.
    pub moves: usize,
    pub boxed: bool,
    /// The function a rule was applied to.
    pub source: Option<Expr>,
    /// Whether the check's value is exact.
    pub exact: bool,
}

#[derive(Debug, Clone)]
pub struct Solution {
    pub steps: Vec<Step>,
    pub answer: Expr,
    pub checked: Checked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// A number outgrew 64 bits, or the steps outgrew the limits.
    TooLong,
    Check(Fault),
}

const MOST_STEPS: usize = 40;
const MOST_MOVES: usize = 200;

fn whole_tone(e: &Expr, tone: Tone, out: &mut BTreeMap<Id, Tone>) {
    for id in e.ids() {
        out.insert(id, tone);
    }
}

/// How the outside function is said, with "something" for its inside.
fn outside_words(e: &Expr) -> (&'static str, String) {
    match &e.node {
        Node::Power(_, n) => match n.exact() {
            Some(v) if v == Fraction::whole(2) => ("outside_squared", String::new()),
            Some(v) if v == Fraction::whole(3) => ("outside_cubed", String::new()),
            Some(v) => ("outside_power", v.text()),
            None => ("outside_power", n.text()),
        },
        Node::Exp(_) => ("outside_exp", String::new()),
        Node::Call(Func::Sin, _) => ("outside_sin", String::new()),
        Node::Call(Func::Cos, _) => ("outside_cos", String::new()),
        Node::Call(Func::Tan, _) => ("outside_tan", String::new()),
        _ => ("outside_ln", String::new()),
    }
}

fn unsigned(e: &Expr) -> &Expr {
    match &e.node {
        Node::Neg(a) => unsigned(a),
        _ => e,
    }
}

fn inside(e: &Expr) -> Option<&Expr> {
    match &unsigned(e).node {
        Node::Power(b, _) => Some(b),
        Node::Exp(a) | Node::Call(_, a) => Some(a),
        _ => None,
    }
}

/// The words for a rule applied to `u`.
fn rule_words(rule: Rule, u: &Expr) -> Words {
    let mut out = vec![("of", u.text())];
    let u = unsigned(u);
    match (rule, &u.node) {
        (Rule::Chain | Rule::ChainPower, _) => {
            let (key, power) = outside_words(u);
            out.push(("outside", key.to_string()));
            if let Node::Power(_, n) = &u.node {
                let less = n.exact().and_then(|n| n.minus(Fraction::ONE));
                out.push(("less", less.map_or_else(String::new, Fraction::text)));
            }
            out.push(("power", power));
            out.push(("inside", inside(u).map_or_else(String::new, Expr::text)));
        }
        (Rule::Product, Node::Product(v)) => {
            let rest: Vec<String> = v[1..].iter().map(Expr::text).collect();
            out.push(("first", v[0].text()));
            out.push(("second", rest.join(" · ")));
        }
        (Rule::Quotient, Node::Quotient(a, b)) => {
            out.push(("top", a.text()));
            out.push(("bottom", b.text()));
        }
        (Rule::Divided, Node::Quotient(_, b)) => out.push(("number", b.text())),
        (Rule::Term | Rule::Multiple, Node::Product(v)) => {
            let still: Vec<String> = v.iter().filter(|e| !e.has_x()).map(Expr::text).collect();
            let rest: Vec<String> = v.iter().filter(|e| e.has_x()).map(Expr::text).collect();
            out.push(("number", still.join(" · ")));
            out.push(("rest", rest.join(" ")));
        }
        (Rule::Power, Node::Power(_, n)) => out.push(("power", n.text())),
        (Rule::Sum, Node::Sum(v)) => out.push(("count", v.len().to_string())),
        _ => {}
    }
    out
}

/// The parts the structure is made of, in the order they light up.
fn spot_tones(rule: Rule, e: &Expr) -> BTreeMap<Id, Tone> {
    let mut out = BTreeMap::new();
    let u = unsigned(e);
    match (rule, &u.node) {
        (Rule::Product | Rule::Multiple | Rule::Term, Node::Product(v)) => {
            whole_tone(&v[0], Tone::Op, &mut out);
            for p in &v[1..] {
                whole_tone(p, Tone::OpNext, &mut out);
            }
        }
        (Rule::Quotient | Rule::Divided, Node::Quotient(a, b)) => {
            whole_tone(a, Tone::Op, &mut out);
            whole_tone(b, Tone::OpNext, &mut out);
        }
        (Rule::ChainPower | Rule::Chain, _) => {
            whole_tone(u, Tone::Op, &mut out);
            if let Some(i) = inside(u) {
                whole_tone(i, Tone::OpNext, &mut out);
            }
        }
        _ => whole_tone(u, Tone::Op, &mut out),
    }
    out
}

/// After a rule: marks still to do are yellow, new values are blue.
fn rule_tones(before: &Expr, result: &Expr, rule: Rule) -> BTreeMap<Id, Tone> {
    let old = before.ids();
    let mut out = BTreeMap::new();
    let mut waiting: Vec<Id> = Vec::new();
    for e in result.all() {
        if let Node::Prime(a) = &e.node {
            out.insert(e.id, Tone::Op);
            waiting.extend(a.ids());
        }
    }
    if rule.splits() && !rule.is_chain() {
        return out;
    }
    for e in result.all() {
        let kept = old.contains(&e.id) && !matches!(e.node, Node::Num(_));
        if !waiting.contains(&e.id) && !kept && !matches!(e.node, Node::Prime(_)) {
            out.insert(e.id, Tone::Value);
        }
    }
    out
}

fn algebra_kind(family: Family, moves: &[(Move, Links)]) -> Kind {
    let cancels = |(_, l): &(Move, Links)| l.leave.values().any(|v| matches!(v, Leave::Cancel(_)));
    if family == Family::LikeTerms && moves.iter().all(cancels) {
        Kind::TermsCancel
    } else {
        Kind::Algebra(family)
    }
}

/// What the terms that cancel are, for the caption.
fn cancelled(before: &Expr, links: &Links) -> Vec<String> {
    let Node::Sum(v) = &before.node else {
        return Vec::new();
    };
    v.iter()
        .filter(|t| {
            t.ids()
                .iter()
                .any(|id| matches!(links.leave.get(id), Some(Leave::Cancel(_))))
        })
        .map(Expr::text)
        .collect()
}

/// Simplifies `tree`, one step for each run of moves of the same kind.
fn simplify(tree: &mut Expr, mk: &mut Maker, steps: &mut Vec<Step>) -> Result<(), Trouble> {
    let mut run: Vec<(Move, Links)> = Vec::new();
    let mut start = tree.clone();
    for _ in 0..MOST_MOVES {
        mk.begin();
        let was = tree.clone();
        let next = next_move(tree, mk);
        let same = matches!((&next, run.last()), (Some(n), Some((m, _))) if n.family == m.family);
        if !same && !run.is_empty() {
            let all: Vec<Links> = run.iter().map(|(_, l)| l.clone()).collect();
            let family = run[0].0.family;
            let kind = algebra_kind(family, &run);
            let links = compose(&all, &start, &was);
            let old = start.ids();
            let tones = was
                .all()
                .iter()
                .filter(|e| shows_content(e) && !old.contains(&e.id))
                .map(|e| (e.id, Tone::Value))
                .collect();
            let first = &run[0];
            let mut words = vec![("before", first.0.before.text()), ("after", first.0.after.text())];
            let gone = cancelled(&first.0.before, &first.1);
            if let [a, b] = gone.as_slice() {
                words.push(("first", a.clone()));
                words.push(("second", b.clone()));
            }
            steps.push(Step {
                kind,
                tree: was.clone(),
                derived: true,
                links,
                tones,
                small: run
                    .iter()
                    .map(|(m, _)| Small {
                        key: small_key(m.family),
                        parts: numbers_alone(m).unwrap_or_else(|| vec![m.before.clone(), m.after.clone()]),
                    })
                    .collect(),
                words,
                moves: run.len(),
                boxed: false,
                source: None,
                exact: false,
            });
            run.clear();
            start = was;
        }
        match next {
            None => return Ok(()),
            Some(m) => run.push((m, mk.links.clone())),
        }
    }
    Err(Trouble::TooLong)
}

pub fn small_key(f: Family) -> &'static str {
    match f {
        Family::Shared => "shared",
        Family::Cancel => "cancel",
        Family::MultiplyOut => "multiply_out",
        Family::Tidy => "tidy",
        Family::Multiply => "multiply",
        Family::Powers => "powers",
        Family::Trig => "trig",
        Family::AsRoot => "as_root",
        Family::OneFraction => "one_fraction",
        Family::LikeTerms => "like_terms",
    }
}

fn find_prime(tree: &Expr) -> Option<Expr> {
    tree.all()
        .into_iter()
        .find(|e| matches!(e.node, Node::Prime(_)))
        .cloned()
}

/// Every step up to the answer, without the two that look at the graph.
fn work(function: &Expr) -> Result<(Vec<Step>, Expr, Rule), Trouble> {
    let mut mk = Maker::above(function);
    let mut tree = function.clone();
    let mut steps = vec![Step {
        kind: Kind::Start,
        tree: tree.clone(),
        derived: false,
        links: Links::default(),
        tones: BTreeMap::new(),
        small: Vec::new(),
        words: vec![("of", tree.text())],
        moves: 0,
        boxed: false,
        source: None,
        exact: false,
    }];
    // the whole function written as a power first, where that is needed
    while rule_for(&tree, false) == Rule::Rewrite {
        mk.begin();
        let done = apply(&tree, false, &mut mk).ok_or(Trouble::TooLong)?;
        let new = without_prime(done.result);
        mk.settle(&tree, &new);
        steps.push(Step {
            kind: Kind::Rewrite,
            derived: false,
            links: mk.links.clone(),
            tones: rule_tones(&tree, &new, Rule::Rewrite),
            small: done.small,
            words: vec![("before", tree.text()), ("after", new.text())],
            moves: 1,
            boxed: false,
            source: None,
            exact: false,
            tree: new.clone(),
        });
        tree = new;
        if steps.len() > MOST_STEPS {
            return Err(Trouble::TooLong);
        }
    }
    let first = rule_for(&tree, false);
    steps.push(Step {
        kind: Kind::Spot(first),
        tones: spot_tones(first, &tree),
        links: Links::default(),
        derived: false,
        small: Vec::new(),
        words: rule_words(first, &tree),
        moves: 0,
        boxed: false,
        source: None,
        exact: false,
        tree: tree.clone(),
    });
    let mut nested = false;
    loop {
        // the first rule takes the whole function; later ones, one mark each
        let (id, target) = if nested {
            match find_prime(&tree) {
                Some(Expr {
                    id,
                    node: Node::Prime(u),
                }) => (id, *u),
                _ => break,
            }
        } else {
            (tree.id, tree.clone())
        };
        mk.begin();
        // ax + b is one step inside another function, not inside a sum
        let done = apply(&target, nested, &mut mk).ok_or(Trouble::TooLong)?;
        let before = tree.clone();
        tree.replace(id, done.result.clone());
        mk.settle(&before, &tree);
        let mut words = rule_words(done.rule, &target);
        words.push(("result", done.result.text()));
        if done.rule == Rule::Rewrite {
            words.push(("before", target.text()));
            words.push(("after", without_prime(done.result.clone()).text()));
        }
        if let (Node::Product(v), true) = (&unsigned(&done.result).node, done.rule.is_chain()) {
            words.push(("piece", v[0].text()));
        }
        steps.push(Step {
            kind: if done.rule == Rule::Rewrite {
                Kind::Rewrite
            } else {
                Kind::Rule(done.rule)
            },
            tree: tree.clone(),
            derived: true,
            links: mk.links.clone(),
            tones: rule_tones(&before, &done.result, done.rule),
            small: done.small,
            words,
            moves: 1,
            boxed: false,
            source: Some(target),
            exact: false,
        });
        nested = true;
        if steps.len() > MOST_STEPS {
            return Err(Trouble::TooLong);
        }
    }
    simplify(&mut tree, &mut mk, &mut steps)?;
    if steps.len() > MOST_STEPS {
        return Err(Trouble::TooLong);
    }
    Ok((steps, tree, first))
}

fn without_prime(e: Expr) -> Expr {
    match e.node {
        Node::Prime(a) => *a,
        Node::Neg(a) => Expr {
            id: e.id,
            node: Node::Neg(without_prime(*a).into()),
        },
        _ => e,
    }
}

pub fn solve(function: &Expr) -> Result<Solution, Trouble> {
    solve_with(function, |answer| answer)
}

/// `solve`, with a chance for a test to spoil the answer before the check.
pub fn solve_with(function: &Expr, touch: fn(Expr) -> Expr) -> Result<Solution, Trouble> {
    let (mut steps, answer, first) = work(function)?;
    let answer = touch(answer);
    let checked = check(function, &answer).map_err(Trouble::Check)?;
    let last = steps.len() - 1;
    steps[last].boxed = true;
    let after = |kind: Kind, words: Words| Step {
        kind,
        tree: answer.clone(),
        derived: true,
        links: Links::default(),
        tones: BTreeMap::new(),
        small: Vec::new(),
        words,
        moves: 0,
        boxed: true,
        source: None,
        exact: checked.exact,
    };
    if first.is_chain() {
        let spot = steps.iter().find(|s| matches!(s.kind, Kind::Spot(_)));
        if let Some(inner) = spot.and_then(|s| inside(&s.tree)).cloned() {
            let rate = work(&inner)?.1;
            let words = vec![("inside", inner.text()), ("rate", rate.text())];
            steps.push(after(Kind::WhyMultiply, words));
        }
    }
    steps.push(after(
        Kind::Check,
        vec![
            ("x", checked.at.text()),
            ("slope", checked.slope.clone()),
            ("measured", checked.measured.clone()),
        ],
    ));
    Ok(Solution {
        steps,
        answer,
        checked,
    })
}

/// The stage before Solve: the function alone, as it was read.
pub fn opening(function: &Expr) -> Step {
    Step {
        kind: Kind::Start,
        tree: function.clone(),
        derived: false,
        links: Links::default(),
        tones: BTreeMap::new(),
        small: Vec::new(),
        words: vec![("of", function.text())],
        moves: 0,
        boxed: false,
        source: None,
        exact: false,
    }
}
