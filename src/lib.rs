//! Sixty exact directions in six bits. Eight of them fill 48 bits.
//!
//! ```
//! use pythagorean48::{Trail, Way};
//!
//! let way = Way::nearest(800, 610).unwrap(); // any whole-number vector
//! assert_eq!(way.point(), (4, 3, 5));        // exactly (4/5, 3/5)
//! assert_eq!(way.quarter().point(), (-3, 4, 5));
//!
//! // Turn by it, then by others, then back again in any order.
//! let mut trail = Trail::default();
//! let other = Way::nearest(-5, 1).unwrap();
//! assert!(trail.turn(way) && trail.turn(other) && trail.back(way));
//! assert!(!trail.closed());
//! assert!(trail.back(other));
//! assert!(trail.closed()); // no tolerance
//! ```
//!
//! No floats, no allocation, no dependencies with `default-features = false`.
#![cfg_attr(not(any(feature = "fractions", test)), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "fractions")]
#[allow(missing_docs)]
pub mod fractions;
mod pack;
mod spot;
mod trail;
mod way;

#[cfg(feature = "fractions")]
pub use fractions::{DriftReport, Fraction, MseResult, Pythagorean48, PythagoreanTriple};
pub use pack::{pack, quarter_all, unpack};
pub use spot::Spot;
pub use trail::Trail;
pub use way::Way;
