//! Shows how to look up a state by code and find its capital and district.
//!
//! Run with `cargo run --example basic`.

use germany_geo::{Place, State};

fn main() {
    let bavaria = State::by_code("09").unwrap();
    let munich = bavaria.capital();
    assert_eq!(munich.state(), bavaria);
    assert_eq!(Place::by_code("091620000000"), Some(munich));
    println!("{munich} is the capital of {bavaria}");
    println!(
        "District {} ({})",
        munich.district(),
        munich.district_code()
    );
}
