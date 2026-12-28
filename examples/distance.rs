//! Shows how to find a nearest city, measure distance, and search within a radius.
//!
//! Run with `cargo run --example distance`.

use germany_geo::{Coordinates, Place, State};

fn main() {
    let point = Coordinates::new(48.14, 11.58).expect("hardcoded coordinates are valid");
    if let Some(city) = Place::nearest_city(point) {
        let berlin = State::by_name("Berlin").unwrap().capital();
        if let Some(km) = city.distance(berlin) {
            println!("{city} to {berlin} is {km:.1} km");
        }
    }
    println!(
        "{} places within 25 km",
        Place::within_radius(point, 25.0).count()
    );
}
