//! Validates latitude and longitude and calculates distances between coordinates.

use core::fmt;

/// Indicates whether latitude or longitude failed validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateError {
    InvalidLatitude,
    InvalidLongitude,
}
impl fmt::Display for CoordinateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLatitude => "latitude must be between -90 and 90 degrees",
            Self::InvalidLongitude => "longitude must be between -180 and 180 degrees",
        })
    }
}
impl core::error::Error for CoordinateError {}

/// A validated point in decimal degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Coordinates {
    pub(crate) latitude: f64,
    pub(crate) longitude: f64,
}
impl TryFrom<(f64, f64)> for Coordinates {
    type Error = CoordinateError;
    fn try_from((lat, lon): (f64, f64)) -> Result<Self, Self::Error> {
        Self::new(lat, lon)
    }
}
impl Coordinates {
    /// Accepts finite latitude in [-90, 90] and longitude in [-180, 180].
    pub const fn new(latitude: f64, longitude: f64) -> Result<Self, CoordinateError> {
        if !(latitude >= -90.0 && latitude <= 90.0) {
            return Err(CoordinateError::InvalidLatitude);
        }
        if !(longitude >= -180.0 && longitude <= 180.0) {
            return Err(CoordinateError::InvalidLongitude);
        }
        Ok(Self {
            latitude,
            longitude,
        })
    }
    /// Latitude in decimal degrees, positive north.
    pub fn latitude(self) -> f64 {
        self.latitude
    }
    /// Longitude in decimal degrees, positive east.
    pub fn longitude(self) -> f64 {
        self.longitude
    }
    /// Great-circle distance in kilometres on a spherical Earth.
    pub fn distance(self, other: Self) -> f64 {
        const EARTH_RADIUS_KM: f64 = 6371.0088;
        let radians = core::f64::consts::PI / 180.0;
        let lat1 = self.latitude * radians;
        let lat2 = other.latitude * radians;
        let dlat = (other.latitude - self.latitude) * radians;
        let dlon = (other.longitude - self.longitude) * radians;
        let sin_lat = libm::sin(dlat / 2.0);
        let sin_lon = libm::sin(dlon / 2.0);
        let haversine = (sin_lat * sin_lat + libm::cos(lat1) * libm::cos(lat2) * sin_lon * sin_lon)
            .clamp(0.0, 1.0);
        2.0 * EARTH_RADIUS_KM * libm::atan2(libm::sqrt(haversine), libm::sqrt(1.0 - haversine))
    }
}
