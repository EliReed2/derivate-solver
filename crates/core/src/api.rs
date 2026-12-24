//! The door into the core. Every function takes strings and returns a JSON
//! string: `{"ok": ...}` on success or `{"error": "..."}` with a message the
//! page can show as it is. The shim forwards these calls and nothing else.
//!
//! The answer comes in parts: the stage and everything around it (`screen`),
//! the two graphs (`graphs`) and the point on them (`point`). A part that did
//! not change is left out, so moving the point sends no curve. Every button,
//! key, drag and timer comes back through `act`, with a dotted name.

use serde::{Deserialize, Serialize};

use crate::expr::Expr;
use crate::fraction::Fraction;
use crate::glossary;
use crate::graph::{arrow, home, panned, zoomed, Graphs, Look, Plot, Point, Shown, PARTS, ZOOM_IN, ZOOM_OUT};
use crate::layout::{scene, Exit, Glyph, Scene, SHAPES};
use crate::notes;
use crate::num::Num;
use crate::parse::parse;
use crate::settings::{fill, parse_stage, parse_strings, Stage, Strings};
use crate::steps::{opening, solve, Kind, Solution, Step};
use crate::story::{refusal, tell, trouble, SmallLine, Told, EXAMPLE};
use crate::video;

/// What the page hands back on the next call. The page stores it and does
/// not read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// The last function that could be read; it is on the graph.
    function: String,
    solved: bool,
    at: usize,
    playing: bool,
    slow: bool,
    theme: String,
    why: bool,
    small: bool,
    look: Look,
    /// Where the point starts for this function.
    home: i64,
    point: Point,
    strings: Strings,
    stage: Stage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Control {
    pub name: &'static str,
    pub value: &'static str,
    pub label: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressed: Option<bool>,
}

/// A keyboard key, the box it works in, and the action it stands for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Key {
    pub place: &'static str,
    pub key: &'static str,
    pub name: &'static str,
    pub value: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Video {
    pub id: String,
    pub heading: String,
}

/// A symbol and the place it starts from: its own place, unless it arrives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moving {
    #[serde(flatten)]
    pub glyph: Glyph,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<(i64, i64)>,
}

/// A layer under the caption, opened and closed by its button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Layer {
    pub button: Control,
    pub open: bool,
    pub text: String,
    pub lines: Vec<SmallLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    /// Changes with each new function: the page then starts a clean stage.
    pub key: String,
    pub width: i64,
    pub height: i64,
    /// For Replay: the frame to stand on, without motion, before the move.
    pub before: Vec<Glyph>,
    pub glyphs: Vec<Moving>,
    pub leave: Vec<Exit>,
    pub line: String,
    pub caption: String,
    pub layers: Vec<Layer>,
    pub count: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub line: String,
    pub caption: String,
    pub current: bool,
}

/// The stage and everything around it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Screen {
    pub message: String,
    /// What was typed, cut around the part that is in the way.
    pub mark: Option<[String; 3]>,
    pub theme: String,
    pub solved: bool,
    pub controls: Vec<Control>,
    pub speeds: Vec<Control>,
    pub themes: Vec<Control>,
    pub stage: Option<View>,
    pub rows: Vec<Row>,
    pub playing: bool,
    pub move_ms: i64,
    /// How long Play all waits before it sends `play.tick`.
    pub wait_ms: i64,
}

/// What stays the same for the whole visit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fixed {
    pub text: Strings,
    pub typed: &'static str,
    pub videos: Vec<Video>,
    pub notes: Vec<notes::Shown>,
    pub keys: Vec<Key>,
    /// The lines of brackets and roots, by the kind of symbol.
    pub shapes: Vec<(&'static str, &'static str)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ui {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed: Option<Fixed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<Screen>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphs: Option<Graphs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<Vec<Control>>,
    pub point: Shown,
    pub state: State,
}

/// How the page gets to the frame it is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Still,
    Forward,
    Backward,
    Again,
}

/// Which parts of the page a call changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Screen,
    View,
    All,
    Point,
}

fn answer(result: Result<Ui, String>) -> String {
    match result {
        Ok(ui) => serde_json::json!({ "ok": ui }).to_string(),
        Err(message) => serde_json::json!({ "error": message }).to_string(),
    }
}

/// A function that could be read, and what came of solving it.
struct Work {
    f: Expr,
    solution: Result<Solution, String>,
}

impl Work {
    fn of(function: &str, s: &Strings) -> Result<Work, String> {
        let f = parse(function).map_err(|r| refusal(&r, s))?;
        let solution = solve(&f).map_err(|t| trouble(t, s));
        Ok(Work { f, solution })
    }

    fn derivative(&self) -> Option<&Expr> {
        self.solution.as_ref().ok().map(|s| &s.answer)
    }

    fn last(&self) -> usize {
        self.solution.as_ref().map_or(0, |s| s.steps.len() - 1)
    }
}

/// Refuses a glossary with a missing definition or a name nothing fills. The
/// page does not list the definitions (T1); the tests hold the words to them.
fn check_glossary(glossary_md: &str) -> Result<(), String> {
    let e = Num::whole(1).exp().map_or(String::new(), |e| e.text(3));
    let values = [
        ("zero", "0"),
        ("one", "1"),
        ("two", "2"),
        ("five", "5"),
        ("e", &e),
    ];
    let entries = glossary::parse(glossary_md).map_err(|e| e.message())?;
    match entries
        .iter()
        .find(|e| fill(&e.definition, &values).contains('{'))
    {
        Some(e) => Err(format!(
            "The glossary entry \"{}\" has a name the core does not fill.",
            e.term
        )),
        None => Ok(()),
    }
}

fn count(at: usize, last: usize, s: &Strings) -> String {
    if at == 0 {
        s.text("count_start")
    } else {
        fill(
            &s.text("count"),
            &[("n", &at.to_string()), ("of", &last.to_string())],
        )
    }
}

/// The symbols of frame `at`, and how they get there.
fn motion(scene: &Scene, at: usize, way: Way) -> (Vec<Glyph>, Vec<Moving>, Vec<Exit>) {
    let here = &scene.frames[at];
    let moving = |from: &dyn Fn(&Glyph) -> Option<(i64, i64)>| {
        let one = |g: &Glyph| Moving {
            glyph: g.clone(),
            from: from(g),
        };
        here.glyphs.iter().map(one).collect::<Vec<_>>()
    };
    match way {
        Way::Backward => {
            // the next frame's ways in and out, the other way round
            let next = &scene.frames[at + 1];
            let exit = |(id, (x, y)): (&String, &(i64, i64))| Exit {
                id: id.clone(),
                x: *x,
                y: *y,
                how: "merge",
            };
            let from = |g: &Glyph| next.leave.iter().find(|e| e.id == g.id).map(|e| (e.x, e.y));
            (Vec::new(), moving(&from), next.enter.iter().map(exit).collect())
        }
        Way::Forward | Way::Again if at > 0 => {
            let before = if way == Way::Again {
                scene.frames[at - 1].glyphs.clone()
            } else {
                Vec::new()
            };
            let from = |g: &Glyph| here.enter.get(&g.id).copied();
            (before, moving(&from), here.leave.clone())
        }
        _ => (Vec::new(), moving(&|_| None), Vec::new()),
    }
}

fn control(name: &'static str, value: &'static str, label: String, enabled: bool) -> Control {
    Control {
        name,
        value,
        label,
        enabled,
        pressed: None,
    }
}

fn choice(name: &'static str, value: &'static str, label: String, pressed: bool) -> Control {
    Control {
        name,
        value,
        label,
        enabled: true,
        pressed: Some(pressed),
    }
}

fn layers(state: &State, told: &Told) -> Vec<Layer> {
    let layer = |value, label: &str, open: bool, text: &str, lines: &[SmallLine]| Layer {
        button: control("layer.toggle", value, state.strings.text(label), true),
        open,
        text: text.into(),
        lines: lines.to_vec(),
    };
    let mut out = vec![layer("why", "why_layer", state.why, &told.why, &[])];
    if !told.small.is_empty() {
        out.push(layer("small", "small_layer", state.small, "", &told.small));
    }
    out
}

fn screen(state: &State, work: &Work, refused: Refused, way: Way) -> Screen {
    let s = &state.strings;
    let alone: Vec<Step>;
    let steps = match &work.solution {
        Ok(solution) if scene(&solution.steps, &state.stage).is_some() => &solution.steps,
        _ => {
            alone = vec![opening(&work.f)];
            &alone
        }
    };
    let told = work
        .solution
        .as_ref()
        .ok()
        .filter(|_| state.solved)
        .map(|solution| tell(solution, s));
    let last = work.last();
    let at = state.at;
    let stage = scene(steps, &state.stage).map(|scene| {
        let (before, glyphs, leave) = motion(&scene, at, way);
        let line = |step: &Step| {
            let name = if step.derived {
                "derivative_name"
            } else {
                "function_name"
            };
            format!("{} = {}", s.text(name), step.tree.text())
        };
        View {
            key: state.function.clone(),
            width: scene.width,
            height: scene.height,
            before,
            glyphs,
            leave,
            line: line(&steps[at]),
            caption: told.as_ref().map_or(String::new(), |t| t[at].caption.clone()),
            layers: told.as_ref().map_or(Vec::new(), |t| layers(state, &t[at])),
            count: if state.solved {
                count(at, last, s)
            } else {
                String::new()
            },
        }
    });
    let rows = told.unwrap_or_default().into_iter().enumerate();
    let on = state.solved;
    let (move_ms, hold_ms) = if state.slow {
        (state.stage.slow_move_ms, state.stage.slow_hold_ms)
    } else {
        (state.stage.move_ms, state.stage.hold_ms)
    };
    let theme = |value, label: &str| choice("theme.set", value, s.text(label), state.theme == value);
    Screen {
        message: refused.message,
        mark: refused.mark,
        theme: state.theme.clone(),
        solved: on,
        controls: vec![
            control("step.back", "", s.text("back"), on && at > 0),
            control("step.next", "", s.text("next"), on && at < last),
            control("step.replay", "", s.text("replay"), on && at > 0),
            control(
                "play.toggle",
                "",
                s.text(if state.playing { "pause" } else { "play" }),
                on,
            ),
        ],
        speeds: vec![
            choice("speed.set", "slow", s.text("slow"), state.slow),
            choice("speed.set", "normal", s.text("normal"), !state.slow),
        ],
        themes: vec![
            theme("device", "theme_device"),
            theme("light", "theme_light"),
            theme("dark", "theme_dark"),
        ],
        stage,
        rows: rows
            .map(|(i, t)| Row {
                line: t.line,
                caption: t.caption,
                current: i == at,
            })
            .collect(),
        playing: state.playing,
        move_ms,
        wait_ms: move_ms + hold_ms,
    }
}

fn view_controls(state: &State) -> Vec<Control> {
    let s = &state.strings;
    let zoom = state.look.zoom;
    vec![
        control("point.step", "left", s.text("point_left"), true),
        control("point.step", "right", s.text("point_right"), true),
        control("view.zoom", "in", s.text("zoom_in"), zoom < ZOOM_IN),
        control("view.zoom", "out", s.text("zoom_out"), zoom > ZOOM_OUT),
        control("view.pan", "left", s.text("pan_left"), true),
        control("view.pan", "right", s.text("pan_right"), true),
        control("view.pan", "up", s.text("pan_up"), true),
        control("view.pan", "down", s.text("pan_down"), true),
        control("view.reset", "", s.text("reset"), state.look != Look::default()),
    ]
}

/// Why nothing new is shown, and where the trouble is in what was typed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Refused {
    message: String,
    mark: Option<[String; 3]>,
}

impl Refused {
    fn say(message: String) -> Refused {
        Refused { message, mark: None }
    }

    /// Reads what was typed, or says why it cannot be read.
    fn read(typed: &str, s: &Strings) -> Result<Expr, Refused> {
        parse(typed).map_err(|r| {
            let chars: Vec<char> = typed.chars().collect();
            let mark = r.span().map(|span| {
                let to = span.to.min(chars.len());
                let from = span.from.min(to);
                [&chars[..from], &chars[from..to], &chars[to..]].map(|c| c.iter().collect())
            });
            Refused {
                message: refusal(&r, s),
                mark,
            }
        })
    }
}

fn ui(state: State, work: &Work, refused: Refused, way: Way, part: Part) -> Ui {
    let d = work.derivative();
    let plot = Plot::new(&work.f, d, state.home, state.look, &state.stage.graph);
    let graph = matches!(part, Part::View | Part::All);
    Ui {
        fixed: None,
        screen: matches!(part, Part::Screen | Part::All).then(|| screen(&state, work, refused, way)),
        graphs: graph.then(|| plot.graphs()),
        view: graph.then(|| view_controls(&state)),
        point: plot.shown(state.point, &state.strings),
        state,
    }
}

const KEYS: [Key; 4] = [
    Key {
        place: "stage",
        key: "ArrowRight",
        name: "step.next",
        value: "",
    },
    Key {
        place: "stage",
        key: "ArrowLeft",
        name: "step.back",
        value: "",
    },
    Key {
        place: "graph",
        key: "ArrowRight",
        name: "point.step",
        value: "right",
    },
    Key {
        place: "graph",
        key: "ArrowLeft",
        name: "point.step",
        value: "left",
    },
];

/// Puts a new function on the graph, not yet solved.
fn show(state: &mut State, function: &str) -> Result<Work, String> {
    let work = Work::of(function, &state.strings)?;
    state.function = function.into();
    state.solved = false;
    state.playing = false;
    state.at = 0;
    state.look = Look::default();
    state.home = home(&work.f, work.derivative());
    state.point = Point::at(state.home);
    Ok(work)
}

/// Checks the data files and returns the first screen, with the example typed
/// in and drawn but not yet solved.
pub fn start(strings_json: &str, glossary_md: &str, stage_json: &str) -> String {
    let run = || {
        check_glossary(glossary_md)?;
        let mut state = State {
            function: String::new(),
            solved: false,
            at: 0,
            playing: false,
            slow: false,
            theme: "device".into(),
            why: false,
            small: false,
            look: Look::default(),
            home: 0,
            point: Point::default(),
            strings: parse_strings(strings_json)?,
            stage: parse_stage(stage_json)?,
        };
        let work = show(&mut state, EXAMPLE)?;
        let fixed = Fixed {
            text: state.strings.clone(),
            typed: EXAMPLE,
            notes: notes::notes(&state.strings)?,
            videos: video::VIDEOS
                .iter()
                .map(|(id, typed)| {
                    Ok(Video {
                        id: (*id).into(),
                        heading: video::heading(typed)?,
                    })
                })
                .collect::<Result<_, String>>()?,
            keys: KEYS.to_vec(),
            shapes: SHAPES.to_vec(),
        };
        let mut out = ui(state, &work, Refused::default(), Way::Still, Part::All);
        out.fixed = Some(fixed);
        Ok(out)
    };
    answer(run())
}

/// Whole numbers from the page's raw pixels, with any decimals dropped.
fn pixels(value: &str) -> Result<Vec<i64>, String> {
    let one = |part: &str| {
        let whole = part.split('.').next().unwrap_or(part);
        let whole = if whole == "-" { "0" } else { whole };
        whole.parse::<i64>().ok().filter(|n| n.abs() < 1_000_000)
    };
    value
        .split_whitespace()
        .map(one)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("The place \"{value}\" could not be read."))
}

/// The steps that are about the graph put the point where they speak of it.
fn follow(state: &mut State, work: &Work) {
    let Ok(solution) = &work.solution else { return };
    if matches!(solution.steps[state.at].kind, Kind::WhyMultiply | Kind::Check) {
        let at = solution.checked.at.times(Fraction::whole(PARTS));
        if let Some(x) = at {
            state.point.move_to(x.num() / x.den());
        }
    }
}

/// Applies one named action to the state the page holds. `_glossary` is part
/// of the door the template gives every project; nothing here needs it again.
pub fn act(state_json: &str, _glossary: &str, name: &str, value: &str) -> String {
    let run = || {
        let mut state: State =
            serde_json::from_str(state_json).map_err(|e| format!("The state could not be read: {e}"))?;
        let mut work = Work::of(&state.function, &state.strings)?;
        let last = work.last();
        if state.at > last {
            return Err("The state names a step this solution does not have.".into());
        }
        let unknown = |what: &str| Err(format!("There is no {what} \"{value}\"."));
        let mut refused = Refused::default();
        let mut way = Way::Still;
        let mut part = Part::Screen;
        let mut forward = |state: &mut State| {
            if state.solved && state.at < last {
                state.at += 1;
                way = Way::Forward;
            }
        };
        match name {
            // while typing, a function that is not finished changes nothing
            "function.type" => match Refused::read(value, &state.strings) {
                Ok(f) if f.same(&work.f) => part = Part::Point,
                Ok(_) => {
                    work = show(&mut state, value)?;
                    part = Part::All;
                }
                Err(_) => part = Part::Point,
            },
            "function.solve" => match Refused::read(value, &state.strings) {
                Ok(_) => {
                    work = show(&mut state, value)?;
                    part = Part::All;
                    match &work.solution {
                        Ok(solution) if scene(&solution.steps, &state.stage).is_some() => {
                            state.solved = true;
                            state.at = 1;
                            way = Way::Forward;
                        }
                        Ok(_) => refused = Refused::say(state.strings.message("too_long")),
                        Err(message) => refused = Refused::say(message.clone()),
                    }
                }
                Err(r) => {
                    state.solved = false;
                    state.playing = false;
                    state.at = 0;
                    refused = r;
                }
            },
            "step.next" => {
                state.playing = false;
                forward(&mut state);
            }
            "step.back" => {
                state.playing = false;
                if state.at > 0 {
                    state.at -= 1;
                    way = Way::Backward;
                }
            }
            "step.replay" => {
                state.playing = false;
                way = Way::Again;
            }
            "play.toggle" if state.playing => state.playing = false,
            "play.toggle" => {
                state.playing = state.solved;
                if state.at == last {
                    state.at = 0;
                } else {
                    forward(&mut state);
                }
                state.playing = state.playing && state.at < last;
            }
            "play.tick" => {
                if state.playing {
                    forward(&mut state);
                }
                state.playing = state.playing && state.at < last;
            }
            "layer.toggle" => match value {
                "why" => state.why = !state.why,
                "small" => state.small = !state.small,
                _ => return unknown("layer"),
            },
            "speed.set" => match value {
                "slow" | "normal" => state.slow = value == "slow",
                _ => return unknown("speed"),
            },
            "theme.set" => match value {
                "device" | "light" | "dark" => state.theme = value.into(),
                _ => return unknown("theme"),
            },
            "point.step" => {
                part = Part::Point;
                let by = arrow(&state.stage.graph, state.look.zoom);
                let by = match value {
                    "left" => -by,
                    "right" => by,
                    _ => return unknown("direction"),
                };
                state.point.move_to(state.point.x + by);
            }
            // the pointer, then the graph's left edge and width
            "point.drag" => {
                part = Part::Point;
                let [x, left, width] = pixels(value)?[..] else {
                    return unknown("place");
                };
                let (f, d) = (&work.f, work.derivative());
                let plot = Plot::new(f, d, state.home, state.look, &state.stage.graph);
                if let Some(x) = plot.x_at(x - left, width, state.look.zoom) {
                    state.point.move_to(x);
                }
            }
            "view.zoom" => {
                part = Part::View;
                let by = match value {
                    "in" => 1,
                    "out" => -1,
                    _ => return unknown("zoom"),
                };
                let (f, d) = (&work.f, work.derivative());
                let sizes = &state.stage.graph;
                state.look = zoomed(f, d, state.home, state.look, state.point, sizes, by);
            }
            "view.pan" => {
                part = Part::View;
                let by = PARTS / 2;
                state.look = match value {
                    "left" => panned(state.look, -by, 0, 0),
                    "right" => panned(state.look, by, 0, 0),
                    "up" => panned(state.look, 0, by, by),
                    "down" => panned(state.look, 0, -by, -by),
                    _ => return unknown("direction"),
                };
            }
            "view.reset" => {
                part = Part::View;
                state.look = Look::default();
            }
            // which graph, then the pointer before and after, and the size
            "view.drag" => {
                part = Part::View;
                let (which, rest) = value.split_once(' ').unwrap_or((value, ""));
                let [x0, y0, x1, y1, width, height] = pixels(rest)?[..] else {
                    return unknown("place");
                };
                let right = (x0 - x1) * PARTS * 2 / width.max(1);
                let up = (y1 - y0) * PARTS * 2 / height.max(1);
                state.look = match which {
                    "upper" => panned(state.look, right, up, 0),
                    "lower" => panned(state.look, right, 0, up),
                    _ => return unknown("graph"),
                };
            }
            other => return Err(format!("Unknown action \"{other}\".")),
        }
        if matches!(way, Way::Forward | Way::Again) {
            follow(&mut state, &work);
        }
        Ok(ui(state, &work, refused, way, part))
    };
    answer(run())
}
