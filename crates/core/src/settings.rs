//! The numbers and words the core is given: `data/stage.json` and
//! `data/strings.json`. A file with something missing is refused by name when
//! the page starts, not when a student reaches the step that needs it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::notes::NOTES;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Stage {
    /// Three sizes of lettering: the main line, an exponent, and an exponent
    /// on an exponent.
    pub char_w: [i64; 3],
    pub text_h: [i64; 3],
    pub bracket_w: [i64; 3],
    pub space_w: [i64; 3],
    pub touch_w: [i64; 3],
    pub sign_gap: [i64; 3],
    pub raise_in: [i64; 3],
    pub hook_w: [i64; 3],
    pub bar_h: i64,
    pub bar_pad: i64,
    pub bar_gap: i64,
    pub line_gap: i64,
    pub label_h: i64,
    pub margin: i64,
    pub box_pad: i64,
    pub min_width: i64,
    pub min_height: i64,
    pub line_width: i64,
    pub widest: i64,
    pub most_lines: usize,
    pub move_ms: i64,
    pub slow_move_ms: i64,
    pub hold_ms: i64,
    pub slow_hold_ms: i64,
    pub graph: GraphSizes,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct GraphSizes {
    pub width: i64,
    pub height: i64,
    pub samples: i64,
    pub half_x: i64,
    pub tick_gap: i64,
    pub arrow_pixels: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Caption {
    pub say: String,
    /// Used when the step makes several moves of the same kind.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub many: String,
    pub why: String,
}

/// One rule in the supplement. `examples` holds functions as a student types
/// them; the core solves them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub rule: String,
    pub name: String,
    #[serde(default)]
    pub formula: String,
    pub says: String,
    /// Left out when each example has its own reason.
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub mistake: String,
    pub examples: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Strings {
    pub title: String,
    pub intro: String,
    pub text: BTreeMap<String, String>,
    pub captions: BTreeMap<String, Caption>,
    /// What the outside of a chain is called, and its derivative in words.
    pub outside: BTreeMap<String, [String; 2]>,
    pub small: BTreeMap<String, String>,
    pub messages: BTreeMap<String, String>,
    /// Sent once, with their examples solved, so the state leaves them out.
    #[serde(default, skip_serializing)]
    pub notes: Vec<Note>,
}

/// Every key the core looks up, so that a missing one is found at the start.
pub const CAPTIONS: [&str; 46] = [
    "start",
    "rewrite",
    "rewrite_plain",
    "spot_constant",
    "spot_line",
    "spot_term",
    "spot_multiple",
    "spot_divided",
    "spot_sum",
    "spot_quotient",
    "spot_product",
    "spot_power",
    "spot_chain",
    "spot_known",
    "rule_constant",
    "rule_line",
    "rule_term",
    "rule_term_line",
    "rule_linear",
    "rule_multiple",
    "rule_divided",
    "rule_sum",
    "rule_quotient",
    "rule_product",
    "rule_power",
    "rule_chain",
    "rule_known_sin",
    "rule_known_cos",
    "rule_known_tan",
    "rule_known_ln",
    "rule_known_exp",
    "then_inside",
    "algebra_shared",
    "algebra_cancel",
    "algebra_multiply_out",
    "algebra_tidy",
    "algebra_multiply",
    "algebra_powers",
    "algebra_trig",
    "algebra_as_root",
    "algebra_one_fraction",
    "algebra_like_terms",
    "terms_cancel",
    "why_multiply",
    "check_exact",
    "check_about",
];

pub fn parse_stage(json: &str) -> Result<Stage, String> {
    let s: Stage =
        serde_json::from_str(json).map_err(|e| format!("The stage file could not be read: {e}"))?;
    let sizes = [s.width_check(), s.graph.width, s.graph.height, s.graph.samples];
    if sizes.iter().any(|n| *n < 1) {
        return Err("The stage file has a size that is not above zero.".into());
    }
    Ok(s)
}

impl Stage {
    fn width_check(&self) -> i64 {
        self.char_w
            .iter()
            .chain(&self.text_h)
            .copied()
            .chain([self.min_width, self.line_width, self.widest])
            .min()
            .unwrap_or(0)
    }
}

pub fn parse_strings(json: &str) -> Result<Strings, String> {
    let s: Strings =
        serde_json::from_str(json).map_err(|e| format!("The strings file could not be read: {e}"))?;
    for (name, text) in [("title", &s.title), ("intro", &s.intro)] {
        if text.trim().is_empty() {
            return Err(format!("The strings file has an empty \"{name}\"."));
        }
    }
    for key in CAPTIONS {
        if !s.captions.contains_key(key) {
            return Err(format!("The strings file has no caption \"{key}\"."));
        }
    }
    for (rule, _) in NOTES {
        if !s.notes.iter().any(|n| n.rule == rule) {
            return Err(format!("The strings file has no note on the rule \"{rule}\"."));
        }
    }
    Ok(s)
}

impl Strings {
    /// A word by its key. A missing one shows its key, and a test finds it.
    pub fn text(&self, key: &str) -> String {
        self.text.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    pub fn message(&self, key: &str) -> String {
        self.messages.get(key).cloned().unwrap_or_else(|| key.to_string())
    }
}

/// Puts values in place of {name}.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let (before, after) = rest.split_at(open);
        out.push_str(before);
        let Some(close) = after.find('}') else {
            rest = after;
            break;
        };
        let name = &after[1..close];
        match values.iter().find(|(k, _)| *k == name) {
            Some((_, v)) => out.push_str(v),
            None => out.push_str(&after[..=close]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_go_in_place_of_their_names() {
        assert_eq!(
            fill("{a} and {b}, {a}", &[("a", "x"), ("b", "{a}")]),
            "x and {a}, x"
        );
        assert_eq!(fill("{c} {", &[("a", "x")]), "{c} {");
    }

    #[test]
    fn an_empty_title_is_rejected_by_name() {
        let json =
            r#"{"title":" ","intro":"I","text":{},"captions":{},"outside":{},"small":{},"messages":{}}"#;
        assert_eq!(
            parse_strings(json).unwrap_err(),
            "The strings file has an empty \"title\"."
        );
    }

    #[test]
    fn a_missing_caption_is_rejected_by_name() {
        let json =
            r#"{"title":"T","intro":"I","text":{},"captions":{},"outside":{},"small":{},"messages":{}}"#;
        assert_eq!(
            parse_strings(json).unwrap_err(),
            "The strings file has no caption \"start\"."
        );
    }
}
