//! The supplement at the foot of the page: one note for each rule, with
//! examples. The words are data; the lines of an example are the solver's own
//! steps, so a note cannot disagree with the solution above it.

use serde::Serialize;

use crate::parse::parse;
use crate::rules::Rule;
use crate::settings::Strings;
use crate::steps::{solve, Kind};
use crate::story::{refusal, tell, trouble};

/// The rules that need a note, and the name each has in `data/strings.json`.
pub const NOTES: [(&str, Rule); 8] = [
    ("chain", Rule::Chain),
    ("constant", Rule::Constant),
    ("power", Rule::Power),
    ("multiple", Rule::Multiple),
    ("sum", Rule::Sum),
    ("product", Rule::Product),
    ("quotient", Rule::Quotient),
    ("known", Rule::Known),
];

/// One line of an example: the math, what was done, and the reason when the
/// note itself gives none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub line: String,
    pub caption: String,
    pub why: String,
}

/// A rule as the page shows it. An empty part is left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown {
    pub rule: String,
    pub name: String,
    pub formula: String,
    pub says: String,
    pub why: String,
    pub mistake: String,
    pub examples: Vec<Vec<Line>>,
}

/// The steps that do the work: the opening, the reason for multiplying and
/// the check on the graph are left to the solution itself.
fn worked(typed: &str, reasons: bool, strings: &Strings) -> Result<Vec<Line>, String> {
    let f = parse(typed).map_err(|r| refusal(&r, strings))?;
    let solution = solve(&f).map_err(|t| trouble(t, strings))?;
    let told = tell(&solution, strings);
    let kept = solution.steps.iter().zip(told).filter(|(step, _)| {
        !matches!(
            step.kind,
            Kind::Start | Kind::WhyMultiply | Kind::Check | Kind::Spot(Rule::Known)
        )
    });
    let lines = kept.map(|(_, told)| Line {
        line: told.line,
        caption: told.caption,
        why: if reasons { told.why } else { String::new() },
    });
    Ok(lines.collect())
}

pub fn notes(strings: &Strings) -> Result<Vec<Shown>, String> {
    let show = |n: &crate::settings::Note| {
        let examples = n
            .examples
            .iter()
            .map(|typed| worked(typed, n.why.is_empty(), strings));
        Ok(Shown {
            rule: n.rule.clone(),
            name: n.name.clone(),
            formula: n.formula.clone(),
            says: n.says.clone(),
            why: n.why.clone(),
            mistake: n.mistake.clone(),
            examples: examples.collect::<Result<_, String>>()?,
        })
    };
    strings.notes.iter().map(show).collect()
}
