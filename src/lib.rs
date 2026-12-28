#![no_std]
#![forbid(unsafe_code)]

//! Geographic data for Germany, available offline without allocation.
//!
//! By default, [`Place::all`] and place lookups cover only cities. Enable the
//! `full` Cargo feature to include other municipalities and unincorporated
//! areas. Both builds include all states, districts and statewide totals.
//!
//! Codes are strings to preserve leading zeroes. See the README for data sources,
//! coverage and the meaning of state coordinates and totals.
//!
//! ```
//! use germany_geo::{State, Place};
//! let bavaria = State::by_name("Bayern").unwrap();
//! let munich = bavaria.capital();
//! assert_eq!(munich.state(), bavaria);
//! assert_eq!(Place::search("Muenchen").next(), Some(munich));
//! assert!(bavaria.cities().any(|city| city.name == "München"));
//! ```

mod coordinates;
mod district;
mod place;
mod search;
mod state;
pub use coordinates::{CoordinateError, Coordinates};
pub use district::District;
pub use place::Place;
pub use state::State;

// Measured areas can coincidentally resemble mathematical constants.
#[rustfmt::skip]
#[allow(clippy::approx_constant)]
mod data;
