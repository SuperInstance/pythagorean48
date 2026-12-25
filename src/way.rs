/// The fifteen directions of the first quarter, as (a, b, c) with
/// a² + b² = c². The other three quarters are these, turned.
///
/// Every c is a product of 5, 13, 17 and 29 only. That is what lets
/// [`Trail`](crate::Trail) do with four counters.
pub(crate) const FIRST: [(i16, i16, i16); 15] = [
    (1, 0, 1),
    (144, 17, 145),
    (63, 16, 65),
    (117, 44, 125),
    (77, 36, 85),
    (56, 33, 65),
    (4, 3, 5),
    (21, 20, 29),
    (20, 21, 29),
    (3, 4, 5),
    (33, 56, 65),
    (36, 77, 85),
    (44, 117, 125),
    (16, 63, 65),
    (17, 144, 145),
];

/// The line exactly halfway between each direction and the next. The sum of two
/// arrows of length 1 lies halfway, so these are whole numbers too.
pub(crate) const HALFWAY: [(i64, i64); 15] = [
    (17, 1),
    (27, 5),
    (86, 27),
    (19, 8),
    (93, 49),
    (3, 2),
    (13, 11),
    (1, 1),
    (11, 13),
    (2, 3),
    (49, 93),
    (8, 19),
    (27, 86),
    (5, 27),
    (1, 17),
];

/// One of sixty exact directions, or none. Six bits.
///
/// Bits 4 and 5 say which quarter, bits 0 to 3 which of its fifteen directions,
/// counted against the clock. The sixteenth means "no direction", so a sensor
/// that saw nothing can say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Way(u8);

impl Way {
    /// How many directions there are.
    pub const COUNT: usize = 60;
    /// No direction.
    pub const NONE: Way = Way(15);

    /// The direction with this number, 0 to 59, counted against the clock from
    /// (1, 0). `None` above 59.
    pub const fn new(number: u8) -> Option<Way> {
        if number < 60 {
            Some(Way(number / 15 * 16 + number % 15))
        } else {
            None
        }
    }

    /// The number of this direction, 0 to 59, or nothing for [`Way::NONE`].
    pub const fn number(self) -> Option<u8> {
        if self.is_none() {
            None
        } else {
            Some((self.0 >> 4) * 15 + (self.0 & 15))
        }
    }

    /// The six bits.
    pub const fn code(self) -> u8 {
        self.0
    }

    /// From six bits. The two upper bits are ignored, and all four ways to
    /// write "no direction" become [`Way::NONE`].
    pub const fn from_code(code: u8) -> Way {
        if code & 15 == 15 {
            Way::NONE
        } else {
            Way(code & 63)
        }
    }

    /// Is this [`Way::NONE`]?
    pub const fn is_none(self) -> bool {
        self.0 & 15 == 15
    }

    /// The direction as (x, y, c): exactly (x/c, y/c), with x² + y² = c².
    /// (0, 0, 1) for [`Way::NONE`].
    pub const fn point(self) -> (i16, i16, i16) {
        if self.is_none() {
            return (0, 0, 1);
        }
        let (a, b, c) = FIRST[(self.0 & 15) as usize];
        match self.0 >> 4 {
            0 => (a, b, c),
            1 => (-b, a, c),
            2 => (-a, -b, c),
            _ => (b, -a, c),
        }
    }

    /// A quarter turn against the clock. Exact.
    pub const fn quarter(self) -> Way {
        Way::from_code(self.0.wrapping_add(16))
    }

    /// The opposite direction. Exact.
    pub const fn opposite(self) -> Way {
        Way::from_code(self.0.wrapping_add(32))
    }

    /// The same direction in a mirror along the x axis. Exact.
    pub const fn mirror(self) -> Way {
        match self.number() {
            Some(n) => Way::new_or_none((60 - n) % 60),
            None => Way::NONE,
        }
    }

    const fn new_or_none(n: u8) -> Way {
        match Way::new(n) {
            Some(w) => w,
            None => Way::NONE,
        }
    }

    /// The nearest of the sixty to the arrow (x, y). `None` for (0, 0).
    ///
    /// This is the true nearest, not an estimate: it asks on which side of
    /// fifteen halfway lines the arrow lies. On a line exactly, the direction
    /// further against the clock wins. No division, no trigonometry.
    pub fn nearest(x: i32, y: i32) -> Option<Way> {
        let (x, y) = (i64::from(x), i64::from(y));
        // Turn the arrow into the first quarter: x > 0, y >= 0.
        let (quarter, x, y) = if x > 0 && y >= 0 {
            (0, x, y)
        } else if x <= 0 && y > 0 {
            (1, y, -x)
        } else if x < 0 {
            (2, -x, -y)
        } else if y < 0 {
            (3, -y, x)
        } else {
            return None;
        };
        let past: u8 = HALFWAY
            .iter()
            .map(|&(hx, hy)| u8::from(hx * y - hy * x >= 0))
            .sum();
        // Past all fifteen lines means the first direction of the next quarter.
        let code = quarter * 16 + past;
        Some(Way(if past == 15 { (code + 1) & 63 } else { code }))
    }
}
