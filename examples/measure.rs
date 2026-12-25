//! The numbers in the README. `cargo run --release --example measure`
use pythagorean48::{Trail, Way};
use std::hint::black_box;
use std::time::Instant;

fn worst(points: &[(i32, i32)]) -> (f64, f64) {
    let mut angles: Vec<f64> = points
        .iter()
        .map(|&(x, y)| {
            f64::from(y)
                .atan2(f64::from(x))
                .to_degrees()
                .rem_euclid(360.0)
        })
        .collect();
    angles.sort_by(f64::total_cmp);
    let gaps =
        (0..angles.len()).map(|i| (angles[(i + 1) % angles.len()] - angles[i]).rem_euclid(360.0));
    let (big, cubes) = gaps.fold((0.0f64, 0.0), |(b, s), g| (b.max(g), s + g * g * g));
    (big / 2.0, (cubes / 12.0 / 360.0).sqrt())
}

fn main() {
    let sixty: Vec<_> = (0..60)
        .map(|n| Way::new(n).unwrap().point())
        .map(|(x, y, _)| (i32::from(x), i32::from(y)))
        .collect();
    let mut old = vec![(1, 0), (-1, 0), (0, 1), (0, -1)];
    for (a, b) in [
        (3, 4),
        (4, 3),
        (5, 12),
        (12, 5),
        (7, 24),
        (24, 7),
        (8, 15),
        (15, 8),
        (9, 40),
        (40, 9),
        (21, 20),
    ] {
        old.extend([(a, b), (-a, b), (a, -b), (-a, -b)]);
    }
    println!("directions            worst error   typical error (root mean square)");
    for (name, set) in [("the older 48", &old), ("these 60", &sixty)] {
        let (w, r) = worst(set);
        println!("{name:<20} {w:>7.2} deg {r:>10.2} deg");
    }
    println!(
        "60 evenly spaced     {:>7.2} deg {:>10.2} deg   (not exact)",
        3.0,
        3.0 / 3f64.sqrt()
    );

    let mut s = 1u64;
    let arrows: Vec<(i32, i32)> = (0..1 << 16)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s as i16 as i32, (s >> 16) as i16 as i32 | 1)
        })
        .collect();
    let time = |name: &str, f: &dyn Fn() -> u64| {
        let best = (0..30)
            .map(|_| {
                let t = Instant::now();
                black_box(f());
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min);
        println!(
            "{name:<44}{:>7.1} million a second",
            arrows.len() as f64 / best / 1e6
        );
    };
    time("nearest, whole numbers, exact", &|| {
        arrows
            .iter()
            .map(|&(x, y)| u64::from(Way::nearest(x, y).unwrap().code()))
            .sum()
    });
    time("f32 atan2, rounded to one of 60, not exact", &|| {
        let per = 60.0 / std::f32::consts::TAU;
        arrows
            .iter()
            .map(|&(x, y)| ((y as f32).atan2(x as f32) * per).round() as i64 as u64 % 60)
            .fold(0, u64::wrapping_add)
    });
    let ways: Vec<Way> = arrows
        .iter()
        .map(|&(x, y)| Way::nearest(x, y).unwrap())
        .collect();
    time("turns added to a trail", &|| {
        let mut trail = Trail::default();
        ways.iter().filter(|&&w| trail.turn(w)).count() as u64 + trail.parts().0[0] as u64
    });
}
