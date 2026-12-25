use crate::Way;

/// For each direction of the first quarter: quarter turns, then how often the
/// turn by (3+4i)/5, (5+12i)/13, (15+8i)/17 and (21+20i)/29 is in it. There is
/// one way only to write it so.
pub(crate) const PARTS: [(u8, [i8; 4]); 15] = [
    (0, [0, 0, 0, 0]),
    (3, [1, 0, 0, 1]),
    (0, [-1, 1, 0, 0]),
    (2, [-3, 0, 0, 0]),
    (0, [1, 0, -1, 0]),
    (3, [1, 1, 0, 0]),
    (1, [-1, 0, 0, 0]),
    (0, [0, 0, 0, 1]),
    (1, [0, 0, 0, -1]),
    (0, [1, 0, 0, 0]),
    (2, [-1, -1, 0, 0]),
    (1, [-1, 0, 1, 0]),
    (3, [3, 0, 0, 0]),
    (1, [1, -1, 0, 0]),
    (2, [-1, 0, 0, -1]),
];

/// The exact sum of any number of turns, in a fixed 40 bytes.
///
/// Turning by two of the sixty almost never lands on one of the sixty, and no
/// finite set of exact directions could do that (only the four quarter turns
/// can). So the sum is not a [`Way`]. It is four counters and a quarter.
///
/// Two trails are equal exactly when they end up facing the same way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Trail {
    parts: [i64; 4],
    quarter: u8,
}

impl Trail {
    fn add(&mut self, way: Way, sign: i64) -> bool {
        if way.is_none() {
            return false;
        }
        let (quarter, parts) = PARTS[(way.code() & 15) as usize];
        let quarter = quarter + (way.code() >> 4);
        for (sum, part) in self.parts.iter_mut().zip(parts) {
            *sum += sign * i64::from(part);
        }
        let quarter = if sign < 0 { 8 - quarter } else { quarter };
        self.quarter = (self.quarter + quarter) & 3;
        true
    }

    /// Turn by the angle of `way`, against the clock. `false`, and nothing is
    /// changed, for [`Way::NONE`].
    #[must_use = "false means that there was no direction to turn by"]
    pub fn turn(&mut self, way: Way) -> bool {
        self.add(way, 1)
    }

    /// Turn back by the angle of `way`. `false`, and nothing is changed, for
    /// [`Way::NONE`].
    #[must_use = "false means that there was no direction to turn by"]
    pub fn back(&mut self, way: Way) -> bool {
        self.add(way, -1)
    }

    /// Put another trail after this one.
    pub fn join(&mut self, other: &Trail) {
        for (sum, part) in self.parts.iter_mut().zip(other.parts) {
            *sum += part;
        }
        self.quarter = (self.quarter + other.quarter) & 3;
    }

    /// Do all the turns together come to nothing? Exact, without a tolerance.
    ///
    /// Whole turns are not counted: once around is nothing.
    pub fn closed(&self) -> bool {
        *self == Trail::default()
    }

    /// The four counters and the quarter turns left over.
    pub fn parts(&self) -> ([i64; 4], u8) {
        (self.parts, self.quarter)
    }
}
