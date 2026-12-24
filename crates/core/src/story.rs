//! Puts each step into words: the caption, the "Why?" and the smaller steps.
//! All three come from the step itself, so they cannot disagree with the
//! math beside them.

use serde::Serialize;

use crate::expr::{Expr, Func, Node};
use crate::parse::{Hint, Refusal, MAX_CHARS, MAX_NUMBER, MAX_POWER, MAX_ROOT};
use crate::rules::Rule;
use crate::settings::{fill, Strings};
use crate::steps::{small_key, Kind, Solution, Step, Trouble};

/// One line of the smaller steps: what is done, and the line of math.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SmallLine {
    pub label: String,
    pub line: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub caption: String,
    pub why: String,
    pub small: Vec<SmallLine>,
    /// The stage as one line of text, for a screen reader and the list.
    pub line: String,
}

fn word<'a>(step: &'a Step, name: &str) -> &'a str {
    step.words.iter().find(|(k, _)| *k == name).map_or("", |(_, v)| v)
}

fn known(result: &Expr) -> &'static str {
    // the function a known derivative belongs to, by its first name
    for e in result.all() {
        match &e.node {
            Node::Call(Func::Sin, _) => return "rule_known_sin",
            Node::Call(Func::Cos, _) => return "rule_known_cos",
            Node::Call(Func::Tan, _) => return "rule_known_tan",
            Node::Call(Func::Ln, _) => return "rule_known_ln",
            Node::Exp(_) => return "rule_known_exp",
            _ => {}
        }
    }
    "rule_known_exp"
}

/// The key of the strings that explain a step.
pub fn key(step: &Step) -> String {
    let name = |r: Rule| match r {
        Rule::Rewrite => "rewrite",
        Rule::Constant => "constant",
        Rule::Line => "line",
        Rule::Term => "term",
        Rule::Linear => "linear",
        Rule::Multiple => "multiple",
        Rule::Divided => "divided",
        Rule::Sum => "sum",
        Rule::Quotient => "quotient",
        Rule::Product => "product",
        Rule::Power => "power",
        Rule::ChainPower | Rule::Chain => "chain",
        Rule::Known => "known",
    };
    match step.kind {
        Kind::Start => "start".into(),
        Kind::Rewrite => match step.small.first().and_then(|s| s.parts.first()) {
            Some(e) if matches!(e.node, Node::Power(..)) => "rewrite_plain".into(),
            _ => "rewrite".into(),
        },
        Kind::Spot(r) => format!("spot_{}", name(r)),
        Kind::Rule(Rule::Term) if word(step, "rest") == "x" => "rule_term_line".into(),
        Kind::Rule(Rule::Known) => step.source.as_ref().map_or("rule_known_exp", known).to_string(),
        Kind::Rule(r) => format!("rule_{}", name(r)),
        Kind::Algebra(f) => format!("algebra_{}", small_key(f)),
        Kind::TermsCancel => "terms_cancel".into(),
        Kind::WhyMultiply => "why_multiply".into(),
        Kind::Check if step.exact => "check_exact".into(),
        Kind::Check => "check_about".into(),
    }
}

/// A step right after the outside of a chain is about the inside.
fn follows_outside(steps: &[Step], i: usize) -> bool {
    let simple = matches!(
        steps[i].kind,
        Kind::Rule(Rule::Line | Rule::Term | Rule::Linear | Rule::Power | Rule::Known)
    );
    simple && i > 0 && matches!(steps[i - 1].kind, Kind::Rule(r) if r.is_chain())
}

pub fn tell(solution: &Solution, strings: &Strings) -> Vec<Told> {
    let steps = &solution.steps;
    steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let mut values: Vec<(&str, String)> = step.words.clone();
            if let Some([name, result]) = strings.outside.get(word(step, "outside")) {
                let power = word(step, "power").to_string();
                let own = [("power", power.as_str()), ("less", word(step, "less"))];
                let (name, result) = (fill(name, &own), fill(result, &own));
                values.retain(|(k, _)| *k != "outside");
                values.push(("outside", name));
                values.push(("outside_result", result));
            }
            let values: Vec<(&str, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let key = key(step);
            let own = strings.captions.get(&key);
            let say = match own {
                _ if follows_outside(steps, i) => {
                    strings.captions.get("then_inside").map_or("", |c| c.say.as_str())
                }
                Some(c) if step.moves > 1 && !c.many.is_empty() => &c.many,
                Some(c) => &c.say,
                None => &key,
            };
            Told {
                caption: fill(say, &values),
                why: fill(own.map_or("", |c| c.why.as_str()), &values),
                small: step
                    .small
                    .iter()
                    .map(|s| SmallLine {
                        label: strings
                            .small
                            .get(s.key)
                            .cloned()
                            .unwrap_or_else(|| s.key.to_string()),
                        line: s.parts.iter().map(Expr::text).collect::<Vec<_>>().join(" = "),
                    })
                    .collect(),
                line: format!(
                    "{} = {}",
                    strings.text(if step.derived {
                        "derivative_name"
                    } else {
                        "function_name"
                    }),
                    step.tree.text()
                ),
            }
        })
        .collect()
}

/// The first example of the brief, offered when nothing is typed.
pub const EXAMPLE: &str = "(3x + 1)^2";

/// Why what was typed cannot be used.
pub fn refusal(r: &Refusal, strings: &Strings) -> String {
    let say = |key: &str, values: &[(&str, &str)]| fill(&strings.message(key), values);
    match r {
        Refusal::CannotRead(h, _) => match h {
            Hint::Empty => say("empty", &[("example", EXAMPLE)]),
            Hint::Unexpected => say("unexpected", &[]),
            Hint::Unfinished => say("unfinished", &[]),
            Hint::NeedsBrackets(name) => say("needs_brackets", &[("name", name)]),
            Hint::NeverClosed => say("never_closed", &[]),
            Hint::NeverOpened => say("never_opened", &[]),
            Hint::Equals => say("equals", &[]),
        },
        Refusal::NotYet(part, _) => say("not_yet", &[("part", part)]),
        Refusal::Decimal(_) => say("decimal", &[]),
        Refusal::TwoReadings(a, b, _) => say("two_readings", &[("first", a), ("second", b)]),
        Refusal::TooManyCharacters => say("too_many_characters", &[("limit", &MAX_CHARS.to_string())]),
        Refusal::NumberTooLarge(_) => say("number_too_large", &[("limit", &MAX_NUMBER.to_string())]),
        Refusal::PowerOutOfRange(_) => say(
            "power_out_of_range",
            &[("limit", &MAX_POWER.to_string()), ("root", &MAX_ROOT.to_string())],
        ),
        Refusal::NoValue(_) => say("no_value", &[]),
    }
}

pub fn trouble(t: Trouble, strings: &Strings) -> String {
    use crate::check::Fault;
    strings.message(match t {
        Trouble::TooLong => "too_long",
        Trouble::Check(Fault::Disagrees) => "disagrees",
        Trouble::Check(Fault::NoPlace) => "no_place",
    })
}
