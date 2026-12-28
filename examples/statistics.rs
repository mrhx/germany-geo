//! Shows how to look up districts by name and report population, density, and city counts.
//!
//! Run with `cargo run --example statistics`.

use germany_geo::District;

fn main() {
    for district in District::by_name("München") {
        println!(
            "{} ({}) has {} residents, {:.1} residents/km² and {} cities",
            district,
            district.code,
            district.population(),
            district.population_density(),
            district.cities().count()
        );
    }
}
