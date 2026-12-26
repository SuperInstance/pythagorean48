//! Everything here is compared with a slow, obvious way to get the same answer.
use pythagorean48::{pack, quarter_all, unpack, Spot, Trail, Way};

fn all() -> impl Iterator<Item = Way> {
    (0..60).map(|n| Way::new(n).unwrap())
}

/// A small generator, so that the tests need nothing.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn sixty_different_points_exactly_on_the_circle_in_order() {
    let mut before = -1.0;
    for way in all() {
        let (x, y, c) = way.point();
        let (x, y, c) = (i64::from(x), i64::from(y), i64::from(c));
        assert_eq!(x * x + y * y, c * c);
        let angle = (y as f64).atan2(x as f64).to_degrees().rem_euclid(360.0);
        assert!(angle > before);
        before = angle;
    }
    assert_eq!(all().count(), Way::COUNT);
}

#[test]
fn every_code_reads_back() {
    for code in 0..=255 {
        let way = Way::from_code(code);
        assert_eq!(way.is_none(), code & 15 == 15);
        assert_eq!(Way::from_code(way.code()), way);
        assert_eq!(
            way.number().and_then(Way::new),
            (!way.is_none()).then_some(way)
        );
    }
    assert_eq!(Way::new(60), None);
    assert_eq!(Way::NONE.point(), (0, 0, 1));
}

#[test]
fn turned_and_mirrored_points_are_right() {
    for way in all() {
        let (x, y, c) = way.point();
        assert_eq!(way.quarter().point(), (-y, x, c));
        assert_eq!(way.opposite().point(), (-x, -y, c));
        assert_eq!(way.mirror().point(), (x, -y, c));
    }
    assert!(Way::NONE.quarter().is_none() && Way::NONE.mirror().is_none());
}

/// How far along `way` the arrow reaches, times c.
fn along(way: Way, x: i64, y: i64) -> (i64, i64) {
    let (a, b, c) = way.point();
    (x * i64::from(a) + y * i64::from(b), i64::from(c))
}

fn is_nearest(x: i32, y: i32) {
    let (x, y) = (x, y);
    let got = Way::nearest(x, y).unwrap();
    let (gd, gc) = along(got, x.into(), y.into());
    for way in all() {
        let (d, c) = along(way, x.into(), y.into());
        // gd/gc >= d/c, in whole numbers wide enough for any i32
        assert!(
            i128::from(gd) * i128::from(c) >= i128::from(d) * i128::from(gc),
            "({x}, {y}): {got:?} but {way:?} is nearer"
        );
    }
}

#[test]
fn nearest_is_the_nearest() {
    for x in -90..=90 {
        for y in -90..=90 {
            if (x, y) != (0, 0) {
                is_nearest(x, y);
            }
        }
    }
    let mut dice = Dice(48);
    for _ in 0..200_000 {
        let r = dice.roll();
        if r != 0 {
            is_nearest(r as i32, (r >> 32) as i32);
        }
    }
    for x in [i32::MIN, -1, 0, 1, i32::MAX] {
        for y in [i32::MIN, -1, 0, 1, i32::MAX] {
            if (x, y) != (0, 0) {
                is_nearest(x, y);
            }
        }
    }
    assert_eq!(Way::nearest(0, 0), None);
}

#[test]
fn an_exact_point_finds_itself() {
    for way in all() {
        let (x, y, _) = way.point();
        assert_eq!(Way::nearest(x.into(), y.into()), Some(way));
    }
}

#[test]
fn eight_ways_in_six_bytes() {
    let mut dice = Dice(6);
    for _ in 0..50_000 {
        let r = dice.roll().to_le_bytes();
        let ways = r.map(Way::from_code);
        assert_eq!(unpack(pack(ways)), ways);
        assert_eq!(unpack(quarter_all(pack(ways))), ways.map(Way::quarter));
    }
}

/// The table of parts, checked by multiplying the parts out.
#[test]
fn the_parts_multiply_out_to_the_point() {
    let primes = [
        (3i128, 4i128, 5i128),
        (5, 12, 13),
        (15, 8, 17),
        (21, 20, 29),
    ];
    for way in all() {
        let mut trail = Trail::default();
        assert!(trail.turn(way));
        let (parts, quarter) = trail.parts();
        let (mut x, mut y, mut c) = (1i128, 0i128, 1i128);
        for (&n, (a, b, d)) in parts.iter().zip(primes) {
            let b = if n < 0 { -b } else { b };
            for _ in 0..n.abs() {
                (x, y, c) = (x * a - y * b, x * b + y * a, c * d);
            }
        }
        for _ in 0..quarter {
            (x, y) = (-y, x);
        }
        let (a, b, d) = way.point();
        assert_eq!(
            (x * i128::from(d), y * i128::from(d)),
            (i128::from(a) * c, i128::from(b) * c)
        );
    }
}

/// Every pair and every loop of three or four, against exact multiplication.
#[test]
fn closed_means_closed() {
    let ways: Vec<Way> = all().collect();
    let point = |w: Way| {
        let (x, y, c) = w.point();
        (i64::from(x), i64::from(y), i64::from(c))
    };
    let mut loops = 0;
    for &p in &ways {
        for &q in &ways {
            for &r in &ways {
                let mut trail = Trail::default();
                assert!(trail.turn(p) && trail.turn(q) && trail.turn(r));
                let (mut x, mut y, mut c) = (1, 0, 1);
                for (a, b, d) in [point(p), point(q), point(r)] {
                    (x, y, c) = (x * a - y * b, x * b + y * a, c * d);
                }
                assert_eq!(trail.closed(), (x, y) == (c, 0), "{p:?} {q:?} {r:?}");
                loops += u32::from(trail.closed());
            }
        }
    }
    assert!(loops > 60);
}

#[test]
fn a_million_turns_and_back_in_another_order() {
    let mut dice = Dice(1_000_003);
    let mut turns: Vec<Way> = (0..1_000_000)
        .map(|_| Way::new((dice.roll() % 60) as u8).unwrap())
        .collect();
    let mut trail = Trail::default();
    assert!(turns.iter().all(|&w| trail.turn(w)));
    turns.sort_by_key(|w| w.code());
    let last = turns.pop().unwrap();
    assert!(turns.iter().all(|&w| trail.back(w)));
    assert!(!trail.closed() || last == Way::new(0).unwrap());
    assert!(trail.back(last));
    assert!(trail.closed());
}

#[test]
fn join_is_the_same_as_one_trail() {
    let mut dice = Dice(77);
    let (mut a, mut b, mut whole) = (Trail::default(), Trail::default(), Trail::default());
    for i in 0..1000 {
        let way = Way::new((dice.roll() % 60) as u8).unwrap();
        assert!(whole.turn(way) && if i < 300 { a.turn(way) } else { b.turn(way) });
    }
    a.join(&b);
    assert_eq!(a, whole);
}

#[test]
fn no_direction_is_not_a_turn() {
    let mut trail = Trail::default();
    assert!(!trail.turn(Way::NONE) && !trail.back(Way::NONE));
    assert!(trail.closed());
}

/// Places against exact fractions: x/c added up as whole numbers over a common
/// denominator that is worked out here on its own.
#[test]
fn a_walk_is_exact() {
    let mut dice = Dice(2026);
    for _ in 0..200 {
        let mut spot = Spot::default();
        let (mut x, mut y, mut under) = (0i128, 0i128, 1i128);
        let mut steps = vec![];
        for _ in 0..50 {
            let way = Way::new((dice.roll() % 60) as u8).unwrap();
            let length = (dice.roll() % 2001) as i32 - 1000;
            assert!(spot.step(way, length));
            let (a, b, c) = way.point();
            let (a, b, c, l) = (
                i128::from(a),
                i128::from(b),
                i128::from(c),
                i128::from(length),
            );
            (x, y, under) = (x * c + a * l * under, y * c + b * l * under, under * c);
            let g = gcd(gcd(x.abs(), y.abs()), under);
            (x, y, under) = (x / g, y / g, under / g);
            assert_eq!(i128::from(spot.x) * under, x * i128::from(Spot::PARTS));
            assert_eq!(i128::from(spot.y) * under, y * i128::from(Spot::PARTS));
            steps.push((way, length));
        }
        // Back in another order: home.
        steps.sort_by_key(|s| s.0.code());
        assert!(steps.iter().all(|&(way, length)| spot.step(way, -length)));
        assert_eq!(spot, Spot::default());
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.max(1)
    } else {
        gcd(b, a % b)
    }
}

#[test]
fn a_step_that_cannot_be_taken_changes_nothing() {
    let far = Spot {
        x: i64::MAX - 5,
        y: 3,
    };
    let mut spot = far;
    assert!(!spot.step(Way::new(0).unwrap(), 1));
    assert!(!spot.step(Way::NONE, 1));
    assert_eq!(spot, far);
    assert!(spot.step(Way::new(30).unwrap(), i32::MAX));
}

/// A closed trail does not mean that you are home.
#[test]
fn facing_is_not_being() {
    let mut trail = Trail::default();
    let mut spot = Spot::default();
    let mut way = Way::new(0).unwrap();
    for length in [10, 1, 1, 1] {
        assert!(spot.step(way, length) && trail.turn(Way::new(15).unwrap()));
        way = way.quarter();
    }
    assert!(trail.closed());
    assert_eq!(spot.whole(), Some((9, 0)));
}

#[test]
fn a_trail_knows_its_way() {
    for n in 0..60 {
        let way = Way::new(n).unwrap();
        let mut trail = Trail::default();
        assert!(trail.turn(way));
        assert_eq!(trail.way(), Some(way));
    }
    let mut trail = Trail::default();
    let way = Way::nearest(4, 3).unwrap();
    assert!(trail.turn(way) && trail.turn(way));
    assert_eq!(trail.way(), None);
    assert_eq!(trail.parts(), ([-2, 0, 0, 0], 2));
}
