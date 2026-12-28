//! Shows how to find the most populous city in each state and count cities nationwide.
//!
//! Run with `cargo run --example cities`.

use germany_geo::{Place, State};

fn main() {
    for state in State::all() {
        if let Some(city) = state.cities().max_by_key(|city| city.population) {
            println!("{state} — {city} ({} residents)", city.population);
        }
    }
    println!("{} cities across Germany", Place::cities().count());
}
