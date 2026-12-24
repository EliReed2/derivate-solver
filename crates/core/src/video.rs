//! The scene files the Manim videos are rendered from: the same frames the
//! page plays, as one JSON document each.

use serde_json::json;

use crate::layout::{scene, SHAPES};
use crate::parse::parse;
use crate::settings::{fill, parse_stage, parse_strings};
use crate::steps::solve;
use crate::story::{refusal, tell, trouble};

/// The three worked examples of BRIEF.md, by the id their files carry.
pub const VIDEOS: [(&str, &str); 3] = [
    ("example-chain", "(3x + 1)^2"),
    ("example-product", "x^2 sin(x)"),
    ("example-quotient", "x/(x + 1)"),
];

pub fn heading(typed: &str) -> Result<String, String> {
    let f = parse(typed).map_err(|why| format!("{typed}: {why:?}"))?;
    Ok(f.text())
}

/// One video's scene file, as text.
pub fn scene_file(id: &str, typed: &str, strings_json: &str, stage_json: &str) -> Result<String, String> {
    let strings = parse_strings(strings_json)?;
    let stage = parse_stage(stage_json)?;
    let f = parse(typed).map_err(|r| refusal(&r, &strings))?;
    let solution = solve(&f).map_err(|t| trouble(t, &strings))?;
    let placed = scene(&solution.steps, &stage).ok_or_else(|| strings.message("too_long"))?;
    let steps: Vec<serde_json::Value> = tell(&solution, &strings)
        .iter()
        .zip(&placed.frames)
        .map(|(told, p)| {
            json!({
                "t": told.caption,
                "move_ms": stage.move_ms,
                "hold_ms": stage.hold_ms,
                "glyphs": p.glyphs,
                "enter": p.enter,
                "leave": p.leave,
            })
        })
        .collect();
    let title = f.text();
    let file = json!({
        "id": id,
        "title": title,
        "summary": fill(&strings.text("video_summary"), &[("function", &title)]),
        "source": "Written by crates/export from the core's own frames. Do not edit.",
        "width": placed.width,
        "height": placed.height,
        "code": "animations/solution.py",
        "sizes": stage.char_w,
        "shapes": SHAPES,
        "steps": steps,
    });
    let text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    Ok(text + "\n")
}
