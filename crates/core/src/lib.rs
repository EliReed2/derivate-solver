//! tool_core: every application rule of the tool.
//!
//! Builder requirement: this crate performs no input or output. It takes
//! values and returns values, so `cargo test` reaches every rule without a
//! browser. `tests/boundary.rs` enforces that, along with the dependency
//! allowlist and the reference ban on floats, hash maps and clocks.
//!
//! In order of use: `parse` reads the typed function into an `expr` tree,
//! `steps` finds the derivative with `rules` and `simplify`, `check` compares
//! the answer with the curve, `story` puts it in words, `layout` places the
//! symbols, `graph` draws the curves, and `api` is the one door.

pub mod api;
pub mod check;
pub mod curve;
pub mod eval;
pub mod expr;
pub mod fraction;
pub mod glossary;
pub mod graph;
pub mod layout;
pub mod links;
pub mod notes;
pub mod num;
pub mod parse;
pub mod rules;
pub mod settings;
pub mod simplify;
pub mod steps;
pub mod story;
pub mod video;
