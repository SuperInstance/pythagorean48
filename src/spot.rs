use crate::Way;

/// An exact place in the plane, reached by steps along the sixty directions.
///
/// All sixty have a denominator that divides 5³ × 13 × 17 × 29 = 801,125. So a
/// step of any whole length ends on a grid of that fineness, and adding up
/// steps is adding whole numbers. Nothing is ever rounded.
///
/// ```
/// use pythagorean48::{Spot, Way};
///
/// let there = Way::nearest(4, 3).unwrap();
/// let mut spot = Spot::default();
/// assert!(spot.step(there, 10));
/// assert_eq!(spot.whole(), Some((8, 6)));
/// assert!(spot.step(there.opposite(), 10));
/// assert_eq!(spot, Spot::default()); // home, exactly
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spot {
    /// To the right, in parts of [`Spot::PARTS`].
    pub x: i64,
    /// Up, in parts of [`Spot::PARTS`].
    pub y: i64,
}

impl Spot {
    /// How many parts there are to one unit of length.
    pub const PARTS: i64 = 801_125;

    /// Go `length` units along `way`; backwards if it is below zero. `false`, and
    /// nothing is changed, for [`Way::NONE`] and beyond about 11 million million
    /// units from the start.
    #[must_use = "false means that the step was not taken"]
    pub fn step(&mut self, way: Way, length: i32) -> bool {
        if way.is_none() {
            return false;
        }
        let (a, b, c) = way.point();
        let units = i64::from(length) * (Spot::PARTS / i64::from(c));
        let x = self.x.checked_add(units * i64::from(a));
        let y = self.y.checked_add(units * i64::from(b));
        match (x, y) {
            (Some(x), Some(y)) => {
                *self = Spot { x, y };
                true
            }
            _ => false,
        }
    }

    /// The place in whole units, if it is on whole units.
    pub fn whole(&self) -> Option<(i64, i64)> {
        let on = self.x % Spot::PARTS == 0 && self.y % Spot::PARTS == 0;
        on.then_some((self.x / Spot::PARTS, self.y / Spot::PARTS))
    }
}
