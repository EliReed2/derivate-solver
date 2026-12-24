//! The stage: where symbols sit, what lasts from step to step, the words that
//! go with each step, and the files the videos are made from. Places were
//! worked out by hand from the sizes given here, not from the core's output.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use tool_core::glossary;
use tool_core::layout::{scene, Glyph, Placed, Scene};
use tool_core::parse::parse;
use tool_core::settings::{parse_stage, parse_strings, Stage, Strings};
use tool_core::steps::{solve, Kind, Solution, Step};
use tool_core::story::{tell, Told};
use tool_core::video::{scene_file, VIDEOS};

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn stage() -> Stage {
    parse_stage(&read("data/stage.json")).unwrap()
}

fn strings() -> Strings {
    parse_strings(&read("data/strings.json")).unwrap()
}

fn solved(typed: &str) -> Solution {
    solve(&parse(typed).unwrap()).unwrap_or_else(|t| panic!("{typed}: {t:?}"))
}

fn placed(typed: &str) -> (Solution, Scene) {
    let s = solved(typed);
    let scene = scene(&s.steps, &stage()).unwrap_or_else(|| panic!("{typed} is too long"));
    (s, scene)
}

fn told(typed: &str) -> Vec<Told> {
    tell(&solved(typed), &strings())
}

const MANY: [&str; 34] = [
    "5",
    "x",
    "x^2",
    "4x^3 - 2x^2 + 7x - 5",
    "1/x",
    "sqrt(x)",
    "(3x + 1)^2",
    "sin(x^2)",
    "e^(3x)",
    "ln(x^2 + 1)",
    "x^2 sin(x)",
    "x/(x + 1)",
    "tan(x)",
    "sin(x)/cos(x)",
    "x e^(2x)",
    "sin(e^(3x))",
    "(x + 1)^2 (x + 2)^3",
    "sqrt(4x)",
    "3/(2x)",
    "1/(1 + e^(-x))",
    "sin(x) cos(x) e^x",
    "5 - 3cos(2x)",
    "(x^2 - 1)/(x^2 + 1)",
    "x sqrt(x)",
    "e^(-x^2)",
    "ln(sin(x))",
    "tan(3x)",
    "x^(1/3)",
    "x^(3/2) + 1/x^2",
    "(1/2)x^2",
    "(x + 1)/2",
    "sqrt(x^2 + 1)",
    "e^(1/x)",
    "cos(x)^3",
];

fn overlap(a: &Glyph, b: &Glyph) -> bool {
    (a.x - b.x).abs() * 2 < a.w + b.w - 2 && (a.y - b.y).abs() * 2 < a.h + b.h - 2
}

fn text_of<'a>(p: &'a Placed, text: &str) -> Vec<&'a Glyph> {
    p.glyphs.iter().filter(|g| g.text == text).collect()
}

fn frame_of(s: &Solution, wanted: impl Fn(&Step) -> bool) -> usize {
    s.steps.iter().position(wanted).expect("no such step")
}

#[test]
fn no_symbols_overlap_in_any_frame() {
    for typed in MANY {
        let (_, scene) = placed(typed);
        for (i, p) in scene.frames.iter().enumerate() {
            let shown: Vec<&Glyph> = p.glyphs.iter().filter(|g| g.kind != "box").collect();
            for (k, a) in shown.iter().enumerate() {
                for b in &shown[k + 1..] {
                    assert!(!overlap(a, b), "{typed}, frame {i}: {a:?} and {b:?}");
                }
            }
        }
    }
}

#[test]
fn every_frame_fits_its_stage() {
    for typed in MANY {
        let (_, scene) = placed(typed);
        for (i, p) in scene.frames.iter().enumerate() {
            for g in &p.glyphs {
                let inside = g.x * 2 >= g.w
                    && g.y * 2 >= g.h
                    && g.x * 2 + g.w <= scene.width * 2
                    && g.y * 2 + g.h <= scene.height * 2;
                assert!(
                    inside,
                    "{typed}, frame {i}: {g:?} on {}×{}",
                    scene.width, scene.height
                );
            }
        }
    }
}

#[test]
fn an_exponent_sits_above_its_base() {
    let (_, scene) = placed("x^2");
    let first = &scene.frames[0];
    let x = first
        .glyphs
        .iter()
        .find(|g| g.text == "x" && g.kind == "text")
        .unwrap();
    let two = text_of(first, "2")[0];
    assert_eq!(two.kind, "small");
    assert!(two.y < x.y && two.x > x.x);
}

#[test]
fn a_quotient_is_stacked_around_its_bar() {
    let (_, scene) = placed("sin(x)/cos(x)");
    let first = &scene.frames[0];
    let y = |text: &str| text_of(first, text)[0].y;
    let bar = first.glyphs.iter().find(|g| g.kind == "bar").unwrap();
    assert!(y("sin") < bar.y && bar.y < y("cos"));
    // sin(x) is 24·3 + 3 + 13 + 24 + 13 = 125 wide, and the bar 5 more at each end
    assert_eq!(bar.w, 135);
}

#[test]
fn a_long_step_breaks_before_a_sign() {
    let mut narrow = stage();
    narrow.line_width = 260;
    narrow.widest = 260;
    let steps = [tool_core::steps::opening(&parse("4x^3 - 2x^2 + 7x - 5").unwrap())];
    let scene = scene(&steps, &narrow).unwrap();
    let main: Vec<&Glyph> = scene.frames[0]
        .glyphs
        .iter()
        .filter(|g| g.kind == "text")
        .collect();
    let mut lines: BTreeMap<i64, Vec<&Glyph>> = BTreeMap::new();
    for g in main {
        lines.entry(g.y).or_default().push(g);
    }
    assert!(lines.len() > 1, "the line did not break");
    for line in lines.values_mut().skip(1) {
        line.sort_by_key(|g| g.x);
        assert!(
            ["+", "−"].contains(&line[0].text.as_str()),
            "a line starts with {:?}",
            line[0]
        );
    }
}

#[test]
fn a_step_that_needs_a_fourth_line_is_refused() {
    let mut narrow = stage();
    narrow.line_width = 110;
    narrow.widest = 110;
    let f = parse("x^5 + x^4 + x^3 + x^2 + x").unwrap();
    assert!(scene(&[tool_core::steps::opening(&f)], &narrow).is_none());
}

#[test]
fn a_symbol_keeps_its_text_for_life() {
    for typed in MANY {
        let (_, scene) = placed(typed);
        let mut texts: BTreeMap<String, (String, &str)> = BTreeMap::new();
        for p in &scene.frames {
            let ids: BTreeSet<&str> = p.glyphs.iter().map(|g| g.id.as_str()).collect();
            assert_eq!(ids.len(), p.glyphs.len(), "{typed}: an id is used twice");
            for g in &p.glyphs {
                let group = if ["small", "tiny"].contains(&g.kind) {
                    "text"
                } else {
                    g.kind
                };
                let was = texts.entry(g.id.clone()).or_insert((g.text.clone(), group));
                assert_eq!(*was, (g.text.clone(), group), "{typed}: {} changed", g.id);
            }
        }
    }
}

#[test]
fn no_symbol_vanishes_without_a_place() {
    for typed in MANY {
        let (_, scene) = placed(typed);
        for i in 1..scene.frames.len() {
            let ids = |p: &Placed| p.glyphs.iter().map(|g| g.id.clone()).collect::<BTreeSet<_>>();
            let (old, new) = (ids(&scene.frames[i - 1]), ids(&scene.frames[i]));
            let gone: BTreeSet<String> = scene.frames[i].leave.iter().map(|e| e.id.clone()).collect();
            let come: BTreeSet<String> = scene.frames[i].enter.keys().cloned().collect();
            assert_eq!(gone, &old - &new, "{typed}, frame {i}: leaving");
            assert_eq!(come, &new - &old, "{typed}, frame {i}: arriving");
        }
    }
}

#[test]
fn a_number_or_letter_never_leaves_without_a_reason() {
    // a sign or a bracket may fade; a number, letter or name joins or cancels
    for typed in MANY {
        let (_, scene) = placed(typed);
        for i in 1..scene.frames.len() {
            for e in &scene.frames[i].leave {
                let g = scene.frames[i - 1].glyphs.iter().find(|g| g.id == e.id).unwrap();
                let content = g.text.chars().any(char::is_alphanumeric) && !g.text.contains('=');
                assert!(
                    !content || e.how != "fade",
                    "{typed}, frame {i}: {} fades",
                    g.text
                );
            }
        }
    }
}

#[test]
fn the_2_and_the_3_merge_into_the_6() {
    let (s, scene) = placed("(3x + 1)^2");
    let at = frame_of(&s, |s| matches!(s.kind, Kind::Algebra(_)));
    let (old, new) = (&scene.frames[at - 1], &scene.frames[at]);
    let six = text_of(new, "6")[0];
    let main = |text: &str| *text_of(old, text).iter().rfind(|g| g.kind == "text").unwrap();
    // the 2 in front, and the 3 at the far right
    for g in [text_of(old, "2")[0], main("3")] {
        let exit = new.leave.iter().find(|e| e.id == g.id).unwrap();
        assert_eq!((exit.how, exit.x, exit.y), ("merge", six.x, six.y));
    }
    // the inside stays whole: each symbol of 3x + 1 is the same symbol after
    for text in ["x", "+", "1"] {
        assert_eq!(text_of(old, text)[0].id, text_of(new, text)[0].id, "{text}");
    }
}

#[test]
fn x_and_minus_x_cancel_in_red() {
    let (s, scene) = placed("x/(x + 1)");
    let at = frame_of(&s, |s| s.kind == Kind::TermsCancel);
    let old = &scene.frames[at - 1];
    let cancelled: Vec<&str> = scene.frames[at]
        .leave
        .iter()
        .filter(|e| e.how == "cancel")
        .map(|e| old.glyphs.iter().find(|g| g.id == e.id).unwrap().text.as_str())
        .collect();
    assert_eq!(
        cancelled.iter().filter(|t| **t == "x").count(),
        2,
        "{cancelled:?}"
    );
    assert!(cancelled.contains(&"−"));
}

#[test]
fn the_stage_keeps_one_size_and_the_answer_is_boxed() {
    let (s, scene) = placed("x^2 sin(x)");
    let last = scene.frames.last().unwrap();
    let boxed = last.glyphs.iter().filter(|g| g.kind == "box").count();
    assert_eq!(boxed, 1);
    let first_boxed = frame_of(&s, |s| s.boxed);
    assert!(scene.frames[..first_boxed]
        .iter()
        .all(|p| p.glyphs.iter().all(|g| g.kind != "box")));
}

// ---- the words

fn each_step(check: impl Fn(&str, &Step, &Told)) {
    for typed in MANY {
        let s = solved(typed);
        for (step, words) in s.steps.iter().zip(tell(&s, &strings())) {
            check(typed, step, &words);
        }
    }
}

#[test]
fn every_step_has_a_caption_and_a_why() {
    each_step(|typed, step, words| {
        for text in [&words.caption, &words.why] {
            assert!(text.contains(' '), "{typed}, {:?}: {text:?}", step.kind);
            assert!(!text.contains(['{', '}']), "{typed}, {:?}: {text}", step.kind);
        }
        assert!(!words.caption.contains("  "), "{typed}: {}", words.caption);
    });
}

#[test]
fn every_step_with_algebra_has_smaller_steps() {
    each_step(|typed, step, words| {
        if matches!(step.kind, Kind::Algebra(_) | Kind::TermsCancel) {
            assert!(!words.small.is_empty(), "{typed}, {:?}", step.kind);
        }
        for s in &words.small {
            assert!(s.label.contains(' ') && s.line.contains('='), "{typed}: {s:?}");
        }
    });
}

#[test]
fn the_captions_of_three_x_plus_one_squared() {
    let captions: Vec<String> = told("(3x + 1)^2").into_iter().map(|t| t.caption).collect();
    assert_eq!(
        captions,
        [
            "Find the derivative of (3x + 1)^2.",
            "One function is inside another. The outside is “something squared” and the inside is 3x + 1.",
            "Outside first: the derivative of something squared is 2 times that something.",
            "Then the inside: the derivative of 3x + 1 is 3.",
            "Multiply them: 2(3x + 1) · 3 = 6(3x + 1).",
            "Why multiply? The inside, 3x + 1, changes 3 times as fast as x, so the whole function changes 3 times as fast too.",
            "At x = 1 the answer gives 24, and the curve’s measured slope is about 24. This supports the answer but does not prove it.",
        ]
    );
}

#[test]
fn a_known_derivative_gives_the_reason_for_its_own_function() {
    let why = |typed: &str| {
        let s = solved(typed);
        let at = s
            .steps
            .iter()
            .position(|s| matches!(s.kind, Kind::Rule(_)))
            .unwrap();
        tell(&s, &strings())[at].why.clone()
    };
    assert!(why("sin(x)").contains("height of the cos curve"));
    assert!(why("cos(x)").contains("−sin(x)"));
    assert!(why("ln(x)").contains("flatter"));
    assert!(why("e^x").contains("The number e"));
}

#[test]
fn every_calculus_word_in_a_caption_has_an_entry() {
    let entries = glossary::parse(&read("GLOSSARY.md")).unwrap_or_else(|e| panic!("{}", e.message()));
    let terms: Vec<String> = entries.iter().map(|e| e.term.to_lowercase()).collect();
    // each word on the left may appear in a caption; its entry is on the right
    let words = [
        ("derivative", "derivative"),
        ("function", "function"),
        ("slope", "slope"),
        ("measured slope", "measured slope"),
        ("curve", "curve"),
        ("constant", "constant"),
        ("exponent", "exponent"),
        ("power rule", "power rule"),
        ("power", "power"),
        ("product rule", "product rule"),
        ("product", "product"),
        ("quotient rule", "quotient rule"),
        ("quotient", "quotient"),
        ("chain rule", "chain rule"),
        ("factor", "factor"),
        ("inside", "inside and outside"),
        ("sum", "sum"),
        ("like terms", "like terms"),
        ("cancel", "cancel"),
        ("square root", "square root"),
        ("tangent line", "tangent line"),
        ("base", "base"),
        ("simplify", "simplify"),
        ("prime mark", "prime mark"),
        ("constant rule", "constant rule"),
        ("constant multiple rule", "constant multiple rule"),
        ("sum rule", "sum rule"),
        ("known derivative", "known derivative"),
    ];
    let all = read("data/strings.json").to_lowercase();
    for (word, term) in words {
        assert!(terms.contains(&term.to_string()), "no entry for \"{term}\"");
        assert!(
            all.contains(word) || ["simplify", "prime mark"].contains(&word),
            "\"{word}\" is no longer used"
        );
    }
    // words of calculus that no entry explains must not slip in
    for word in [
        "limit of",
        "differentiable",
        "integral",
        "asymptote",
        "composite",
        "coefficient",
        "polynomial",
        "secant",
        "continuous",
        "instantaneous",
    ] {
        assert!(!all.contains(word), "\"{word}\" is used but not explained");
    }
}

// ---- the videos

#[test]
fn exported_scenes_match_the_core() {
    let (strings, stage) = (read("data/strings.json"), read("data/stage.json"));
    for (id, typed) in VIDEOS {
        let fresh = scene_file(id, typed, &strings, &stage).unwrap();
        assert_eq!(
            read(&format!("deck/scenes/{id}.json")),
            fresh,
            "run: cargo run -p export"
        );
    }
}
