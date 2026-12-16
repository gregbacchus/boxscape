//! boxscape CLI: thin adapter over `boxscape-core`.

#![allow(clippy::print_stdout)] // The CLI's result payload goes to stdout (INV-I1).

fn main() {
    println!("boxscape {}", boxscape_core::version());
}
