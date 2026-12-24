//! Writes the three videos' scene files from the core's frames. The core does
//! no input or output, so this program does it, and decides nothing.
//!
//!     cargo run -p export

use std::error::Error;
use std::fs;
use std::path::Path;

use tool_core::video::{scene_file, VIDEOS};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let strings = fs::read_to_string(root.join("data/strings.json"))?;
    let stage = fs::read_to_string(root.join("data/stage.json"))?;
    for (id, typed) in VIDEOS {
        let path = root.join("deck/scenes").join(format!("{id}.json"));
        fs::write(&path, scene_file(id, typed, &strings, &stage)?)?;
        println!("wrote {id}.json");
    }
    Ok(())
}
