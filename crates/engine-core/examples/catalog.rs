//! Prints the catalog of built-in components as JSON, for the tools that
//! need the engine's defaults without copying them (tools/gen_templates.py).

fn main() {
    println!("{}", engine_core::catalog::to_json());
}
