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
/// It is about where you *face*, not where you *are*. Someone who walks ten
/// steps east and one step in each of the other three directions faces east
/// again, far from home. For the place, use [`Spot`](crate::Spot).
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

    /// Do all the turns together come to nothing, so that you face as at the
    /// start? Exact, without a tolerance.
    ///
    /// Whole turns are not counted: once around is nothing.
    pub fn closed(&self) -> bool {
        *self == Trail::default()
    }

    /// The one of the sixty that this faces, if it is one of them. Counted from
    /// [`Way::new(0)`](Way::new), the direction (1, 0). After several turns it
    /// mostly is none.
    pub fn way(&self) -> Option<Way> {
        let mut all = (0..60).filter_map(Way::new);
        all.find(|&way| {
            let mut one = Trail::default();
            one.turn(way) && one == *self
        })
    }

    /// The four counters, and the quarter turns left over (0 to 3).
    ///
    /// The counters say how often the turns by (3, 4, 5), (5, 12, 13), (15, 8, 17)
    /// and (21, 20, 29) are in the sum, in this order. Below zero means turned
    /// back. So (4, 3, 5) is `([-1, 0, 0, 0], 1)`: a quarter turn, and (3, 4, 5)
    /// back.
    pub fn parts(&self) -> ([i64; 4], u8) {
        (self.parts, self.quarter)
    }
}
