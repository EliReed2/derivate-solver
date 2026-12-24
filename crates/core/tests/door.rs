//! The one door: what the page gets for each thing a student can do.

use std::fs;
use std::path::Path;

use serde_json::Value;
use tool_core::api::{act, start};

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// A page with no screen: it keeps the state and the last of each part.
struct Page {
    now: Value,
    state: String,
    glossary: String,
}

impl Page {
    fn open() -> Page {
        let glossary = read("GLOSSARY.md");
        let first = start(&read("data/strings.json"), &glossary, &read("data/stage.json"));
        let now: Value = serde_json::from_str(&first).unwrap();
        assert_eq!(now["error"], Value::Null, "{}", now["error"]);
        let state = now["ok"]["state"].to_string();
        Page { now, state, glossary }
    }

    fn act(&mut self, name: &str, value: &str) -> &Value {
        self.now = serde_json::from_str(&act(&self.state, &self.glossary, name, value)).unwrap();
        assert_eq!(
            self.now["error"],
            Value::Null,
            "{name} {value}: {}",
            self.now["error"]
        );
        self.state = self.now["ok"]["state"].to_string();
        &self.now["ok"]
    }

    fn solved(typed: &str) -> Page {
        let mut p = Page::open();
        p.act("function.solve", typed);
        p
    }

    fn screen(&self) -> &Value {
        &self.now["ok"]["screen"]
    }

    fn count(&self) -> &str {
        self.screen()["stage"]["count"].as_str().unwrap()
    }

    fn enabled(&self, name: &str) -> bool {
        let all = self.screen()["controls"].as_array().unwrap();
        all.iter().find(|c| c["name"] == name).unwrap()["enabled"]
            .as_bool()
            .unwrap()
    }
}

#[test]
fn the_page_opens_with_the_example_drawn_and_not_solved() {
    let p = Page::open();
    let ui = &p.now["ok"];
    assert_eq!(ui["fixed"]["typed"], "(3x + 1)^2");
    assert_eq!(ui["screen"]["solved"], false);
    assert_eq!(ui["screen"]["stage"]["line"], "f(x) = (3x + 1)^2");
    assert_eq!(ui["screen"]["rows"].as_array().unwrap().len(), 0);
    assert!(ui["graphs"]["upper"]["path"].as_str().unwrap().starts_with('M'));
    assert!(ui["graphs"]["lower"]["path"].as_str().unwrap().starts_with('M'));
    assert_eq!(
        ui["point"]["words"],
        "At x = 1, the function is 16 and the slope is 24."
    );
    for name in ["step.back", "step.next", "step.replay", "play.toggle"] {
        assert!(!p.enabled(name), "{name}");
    }
}

#[test]
fn solve_goes_to_the_first_step() {
    let p = Page::solved("(3x + 1)^2");
    assert_eq!(p.count(), "Step 1 of 6");
    assert_eq!(p.screen()["rows"].as_array().unwrap().len(), 7);
    assert_eq!(p.screen()["rows"][1]["current"], true);
}

#[test]
fn a_half_typed_function_keeps_the_last_graph() {
    let mut p = Page::open();
    p.act("function.type", "x^2");
    let drawn = p.now["ok"]["graphs"]["upper"]["path"].clone();
    assert!(drawn.as_str().unwrap().starts_with('M'));
    for typed in ["x^2 +", "x^2 + s", "x^2 + sin(", "", "x^2 + sin(x"] {
        let ui = p.act("function.type", typed);
        assert_eq!(
            (&ui["graphs"], &ui["screen"]),
            (&Value::Null, &Value::Null),
            "{typed}"
        );
        assert_eq!(
            ui["point"]["words"],
            "At x = 1, the function is 1 and the slope is 2."
        );
    }
    assert!(p.act("function.type", "x^2 + sin(x)")["graphs"].is_object());
}

#[test]
fn a_new_function_clears_the_old_solution() {
    let mut p = Page::solved("x^2");
    let ui = p.act("function.type", "x^3");
    assert_eq!(ui["screen"]["solved"], false);
    assert_eq!(ui["screen"]["stage"]["line"], "f(x) = x^3");
    // the same function with another space is not new
    let mut p = Page::solved("x^2 + 1");
    assert_eq!(p.act("function.type", "x^2+1")["screen"], Value::Null);
}

#[test]
fn a_refused_function_is_marked_where_the_trouble_is() {
    let mut p = Page::open();
    let ui = p.act("function.solve", "3x + * 2");
    assert!(ui["screen"]["message"]
        .as_str()
        .unwrap()
        .starts_with("This can’t be read."));
    assert_eq!(ui["screen"]["mark"], serde_json::json!(["3x + ", "*", " 2"]));
    assert_eq!(ui["screen"]["solved"], false);
    let ui = p.act("function.solve", "x^x");
    assert!(ui["screen"]["message"]
        .as_str()
        .unwrap()
        .contains("doesn’t support"));
    let ui = p.act("function.solve", "x^2 + y");
    assert!(ui["screen"]["message"]
        .as_str()
        .unwrap()
        .contains("doesn’t support y yet"));
    // a good one afterwards leaves no message behind
    assert_eq!(p.act("function.solve", "x^2")["screen"]["message"], "");
}

#[test]
fn back_returns_the_step_before() {
    let mut p = Page::solved("(3x + 1)^2");
    let first = p.act("step.next", "")["screen"]["stage"]["line"].clone();
    p.act("step.next", "");
    let back = p.act("step.back", "").clone();
    assert_eq!(back["screen"]["stage"]["line"], first);
    assert_eq!(back["screen"]["stage"]["count"], "Step 2 of 6");
    for _ in 0..5 {
        p.act("step.back", "");
    }
    assert_eq!(p.count(), "Start");
    assert!(!p.enabled("step.back"));
}

#[test]
fn next_stops_at_the_last_step() {
    let mut p = Page::solved("(3x + 1)^2");
    for _ in 0..9 {
        p.act("step.next", "");
    }
    assert_eq!(p.count(), "Step 6 of 6");
    assert!(!p.enabled("step.next"));
}

#[test]
fn play_stops_at_the_last_step() {
    let mut p = Page::solved("(3x + 1)^2");
    p.act("play.toggle", "");
    assert_eq!(p.screen()["playing"], true);
    let mut ticks = 0;
    while p.screen()["playing"] == true {
        p.act("play.tick", "");
        ticks += 1;
        assert!(ticks < 20, "Play all did not stop");
    }
    assert_eq!(p.count(), "Step 6 of 6");
    // from the end, Play all starts again
    p.act("play.toggle", "");
    assert_eq!((p.count(), &p.screen()["playing"]), ("Start", &Value::Bool(true)));
}

#[test]
fn replay_makes_the_same_move_again() {
    let mut p = Page::solved("(3x + 1)^2");
    let once = p.act("step.next", "")["screen"]["stage"].clone();
    let again = p.act("step.replay", "")["screen"]["stage"].clone();
    assert_eq!(
        (&once["glyphs"], &once["leave"]),
        (&again["glyphs"], &again["leave"])
    );
    assert!(!again["before"].as_array().unwrap().is_empty());
}

#[test]
fn only_the_caption_is_open_at_the_start() {
    let mut p = Page::solved("(3x + 1)^2");
    let open = |p: &Page| -> Vec<bool> {
        let layers = p.screen()["stage"]["layers"].as_array().unwrap().clone();
        layers.iter().map(|l| l["open"].as_bool().unwrap()).collect()
    };
    assert_eq!(open(&p), [false]);
    for _ in 0..3 {
        p.act("step.next", "");
    }
    // the step that multiplies has smaller steps too
    assert_eq!(open(&p), [false, false]);
    p.act("layer.toggle", "why");
    assert_eq!(open(&p), [true, false]);
    p.act("step.back", "");
    assert!(open(&p)[0], "a layer stays open from step to step");
}

#[test]
fn moving_the_point_sends_no_curve() {
    let mut p = Page::solved("x^2");
    let ui = p.act("point.step", "right");
    assert_eq!(
        ui["point"]["words"],
        "At x = 1.1, the function is 1.21 and the slope is 2.2."
    );
    assert_eq!((&ui["graphs"], &ui["screen"]), (&Value::Null, &Value::Null));
    // a pointer at 700 on a graph from 100, 800 wide: three quarters along
    let ui = p.act("point.drag", "700.5 100.25 800");
    assert_eq!(
        ui["point"]["words"],
        "At x = 2, the function is 4 and the slope is 4."
    );
    assert_eq!((&ui["graphs"], &ui["screen"]), (&Value::Null, &Value::Null));
}

#[test]
fn the_check_moves_the_point_to_its_x() {
    let mut p = Page::solved("(3x + 1)^2");
    p.act("point.step", "left");
    for _ in 0..5 {
        p.act("step.next", "");
    }
    assert_eq!(
        p.now["ok"]["point"]["words"],
        "At x = 1, the function is 16 and the slope is 24."
    );
}

#[test]
fn the_view_zooms_moves_and_resets() {
    let mut p = Page::open();
    let first = p.now["ok"]["graphs"].clone();
    let near = p.act("view.zoom", "in").clone();
    assert_ne!(near["graphs"]["upper"]["path"], first["upper"]["path"]);
    assert_eq!(near["screen"], Value::Null);
    p.act("view.pan", "up");
    p.act("view.drag", "lower 100 100 150 120 480 250");
    assert_eq!(p.act("view.reset", "")["graphs"], first);
    for _ in 0..12 {
        p.act("view.zoom", "in");
    }
    let zoom_in = p.now["ok"]["view"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["value"] == "in")
        .unwrap();
    assert_eq!(zoom_in["enabled"], false);
}

#[test]
fn dragging_the_view_moves_only_the_graph_it_starts_on_up() {
    let mut p = Page::open();
    let first = p.now["ok"]["graphs"].clone();
    // straight down by 25 of 250: a tenth of the height
    let ui = p.act("view.drag", "upper 100 100 100 125 480 250");
    assert_eq!(ui["graphs"]["lower"], first["lower"]);
    let line = |g: &Value| g["upper"]["zero_y"].as_i64().unwrap();
    assert!((line(&ui["graphs"]) - line(&first) - 250).abs() <= 2);
}

#[test]
fn odd_actions_are_refused_by_name() {
    let p = Page::open();
    for (name, value, says) in [
        ("step.jump", "", "Unknown action \"step.jump\"."),
        ("theme.set", "pink", "There is no theme \"pink\"."),
        ("speed.set", "warp", "There is no speed \"warp\"."),
        ("point.drag", "a b c", "The place \"a b c\" could not be read."),
        ("point.drag", "1", "There is no place \"1\"."),
        ("view.pan", "in", "There is no direction \"in\"."),
    ] {
        let v: Value = serde_json::from_str(&act(&p.state, "", name, value)).unwrap();
        assert_eq!(v["error"], says);
    }
    let v: Value = serde_json::from_str(&act("{}", "", "step.next", "")).unwrap();
    assert!(v["error"]
        .as_str()
        .unwrap()
        .starts_with("The state could not be read"));
}

#[test]
fn a_function_too_long_to_show_says_so_and_keeps_its_graph() {
    let mut p = Page::open();
    let ui = p
        .act("function.solve", "sin(x)cos(x)tan(x)ln(x)e^x sqrt(x)x^2")
        .clone();
    assert_eq!(ui["screen"]["solved"], false);
    assert!(ui["screen"]["message"].as_str().unwrap().contains("too long"));
    assert!(ui["graphs"]["upper"]["path"].as_str().unwrap().starts_with('M'));
}

#[test]
fn every_word_the_page_asks_for_is_in_the_strings_file() {
    // a missing word would show its own key, which has an underscore
    let mut p = Page::solved("(3x + 1)^2");
    let keyed = |v: &Value| -> Option<String> {
        let label = v["label"].as_str()?;
        label.contains('_').then(|| label.to_string())
    };
    for list in ["controls", "speeds", "themes"] {
        let found: Vec<String> = p.screen()[list]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(keyed)
            .collect();
        assert!(found.is_empty(), "{found:?}");
    }
    let view = p.act("view.reset", "")["view"].as_array().unwrap().clone();
    assert!(view.iter().filter_map(keyed).next().is_none());
}
