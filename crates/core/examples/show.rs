//! Prints every step of a function, for reading: cargo run --example show -- "x^2"
use tool_core::{parse::parse, steps::solve};
fn main() {
    for typed in std::env::args().skip(1) {
        println!("=== {typed}");
        match parse(&typed) {
            Err(r) => println!("  {r:?}"),
            Ok(f) => match solve(&f) {
                Err(t) => println!("  {t:?}"),
                Ok(s) => {
                    for p in &s.steps {
                        println!("  {:<24} {}", format!("{:?}", p.kind), p.tree.text());
                        for l in &p.small {
                            let v: Vec<String> = l.parts.iter().map(|e| e.text()).collect();
                            println!("      {}: {}", l.key, v.join("  =  "));
                        }
                    }
                    println!("  {:?}", s.checked);
                }
            },
        }
    }
}
