//! The supplement: each rule has a note, and its examples are right.

use std::fs;
use std::path::Path;

use serde_json::Value;
use tool_core::api::{act, start};
use tool_core::notes::{notes, NOTES};
use tool_core::parse::parse;
use tool_core::rules::Rule;
use tool_core::settings::{parse_strings, Strings};
use tool_core::steps::{solve, Kind};

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn strings() -> Strings {
    parse_strings(&read("data/strings.json")).unwrap()
}

#[test]
fn each_example_uses_the_rule_its_note_is_about() {
    let strings = strings();
    assert_eq!(strings.notes.len(), NOTES.len());
    for (name, rule) in NOTES {
        let note = strings.notes.iter().find(|n| n.rule == name).unwrap();
        assert!(!note.examples.is_empty(), "{name} has no example");
        for typed in &note.examples {
            let solution = solve(&parse(typed).unwrap()).unwrap();
            let used = solution.steps.iter().any(|s| match s.kind {
                Kind::Rule(r) => r == rule || (rule.is_chain() && r.is_chain()),
                _ => false,
            });
            assert!(used, "{typed} does not use the {name} rule");
        }
    }
}

#[test]
fn each_rule_that_splits_the_work_has_a_note() {
    // division by a constant is told as its own step but is the constant multiple rule
    for rule in [
        Rule::Chain,
        Rule::Multiple,
        Rule::Sum,
        Rule::Quotient,
        Rule::Product,
    ] {
        assert!(rule.splits());
        assert!(NOTES.iter().any(|(_, r)| *r == rule), "{rule:?}");
    }
}

#[test]
fn the_examples_end_in_answers_worked_out_by_hand() {
    let by_hand = [
        ("chain", vec!["2x cos(x^2)", "6(2x + 5)^2"]),
        ("constant", vec!["0"]),
        ("power", vec!["3x^2", "1/(2 sqrt(x))"]),
        ("multiple", vec!["4 cos(x)"]),
        ("sum", vec!["2x − 3"]),
        ("product", vec!["2x sin(x) + x^2 cos(x)"]),
        ("quotient", vec!["1/(x + 1)^2"]),
        ("known", vec!["cos(x)", "−sin(x)", "1/cos(x)^2", "1/x", "e^x"]),
    ];
    let shown = notes(&strings()).unwrap();
    for (rule, answers) in by_hand {
        let note = shown.iter().find(|n| n.rule == rule).unwrap();
        let last: Vec<&str> = note
            .examples
            .iter()
            .map(|e| e.last().unwrap().line.as_str())
            .collect();
        let want: Vec<String> = answers.iter().map(|a| format!("f′(x) = {a}")).collect();
        assert_eq!(last, want, "{rule}");
    }
}

#[test]
fn an_example_shows_the_work_and_leaves_the_check_out() {
    let shown = notes(&strings()).unwrap();
    let chain = &shown.iter().find(|n| n.rule == "chain").unwrap().examples[0];
    let lines: Vec<&str> = chain.iter().map(|l| l.line.as_str()).collect();
    assert_eq!(
        lines,
        [
            "f(x) = sin(x^2)",
            "f′(x) = cos(x^2) · (x^2)′",
            "f′(x) = cos(x^2) · 2x",
            "f′(x) = 2x cos(x^2)"
        ]
    );
}

#[test]
fn every_note_gives_a_reason() {
    for n in notes(&strings()).unwrap() {
        let each = n.examples.iter().flatten().all(|l| !l.why.is_empty());
        assert!(!n.why.is_empty() || each, "{} gives no reason", n.rule);
    }
}

#[test]
fn a_missing_note_is_refused_by_name() {
    let mut json: Value = serde_json::from_str(&read("data/strings.json")).unwrap();
    json["notes"]
        .as_array_mut()
        .unwrap()
        .retain(|n| n["rule"] != "product");
    assert_eq!(
        parse_strings(&json.to_string()).unwrap_err(),
        "The strings file has no note on the rule \"product\"."
    );
}

#[test]
fn the_notes_are_sent_once_and_the_word_list_is_not_sent() {
    let glossary = read("GLOSSARY.md");
    let first = start(&read("data/strings.json"), &glossary, &read("data/stage.json"));
    let first: Value = serde_json::from_str(&first).unwrap();
    let fixed = &first["ok"]["fixed"];
    assert_eq!(fixed["notes"].as_array().unwrap().len(), 8);
    assert_eq!(fixed["notes"][0]["name"], "Chain rule");
    assert!(fixed.get("hints").is_none());
    let state = first["ok"]["state"].to_string();
    assert!(first["ok"]["state"]["strings"].get("notes").is_none());
    let next: Value = serde_json::from_str(&act(&state, &glossary, "function.solve", "x^2")).unwrap();
    assert_eq!(next["error"], Value::Null);
}
