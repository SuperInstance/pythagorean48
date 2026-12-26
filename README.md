# pythagorean48

[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE) [![CI](https://github.com/SuperInstance/pythagorean48/actions/workflows/ci.yml/badge.svg)](https://github.com/SuperInstance/pythagorean48/actions/workflows/ci.yml)

## Install

```sh
cargo add pythagorean48
```

or in Cargo.toml:

```toml
[dependencies]
pythagorean48 = "0.3.0"
```

Latest release: **0.3.0** — [docs.rs](https://docs.rs/pythagorean48) · [source](https://github.com/SuperInstance/pythagorean48) · [version history](#version-history)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.3.0 | see crates.io | `Spot`: exact places. `Trail::closed` is about facing, not place, and the docs say so. |
| 0.2.1 | 2026-12-25 | README only. |
| 0.2.0 | 2026-12-25 | Released 2026-12-25. |


**Sixty exact directions in six bits. Eight of them fill 48.**

A compass with sixty points, each exactly on the circle: a direction is a Pythagorean triple such as (4/5, 3/5), so there is nothing to round. Whole numbers only. It runs on a chip without a floating-point unit, and needs no allocation.

```rust
use pythagorean48::{Trail, Way};

let way = Way::nearest(800, 610).unwrap(); // any whole-number vector
assert_eq!(way.point(), (4, 3, 5));        // exactly (4/5, 3/5)

let mut trail = Trail::default();
assert!(trail.turn(way));
assert!(trail.back(way));
assert!(trail.closed());                   // no tolerance
```

```toml
[dependencies]
pythagorean48 = { git = "https://github.com/SuperInstance/pythagorean48", default-features = false }
```

## What is in it

| | |
|---|---|
| `Way` | One of sixty directions in six bits, or "no direction", which a sensor that saw nothing can send. Quarter turns, half turns and mirrors are exact and stay among the sixty |
| `Way::nearest(x, y)` | The true nearest, by asking on which side of fifteen lines the arrow lies. No division, no trigonometry |
| `pack`, `unpack`, `quarter_all` | Eight directions in six bytes, and all eight turned at once |
| `Trail` | The exact sum of any number of turns, in 40 bytes, however many there were. It says where you **face**, not where you are |
| `Spot` | An exact place, reached by steps along the sixty directions. All of them fit one grid of 801,125 parts to a unit, so a walk is adding whole numbers |
| `fractions` | The first version of this crate, 128 directions as big fractions. On by default so that older programs still build |

## Why sixty, and why these

Six bits have 64 codes. Four quarters of sixteen make a quarter turn a single addition. One code in each quarter means "no direction", which leaves 4 × 15.

The triples are the best seven that can be made with c up to 200 from the primes 5, 13, 17 and 29 alone (every choice was tried). Four primes means that `Trail` needs four counters.

| | Largest error | Typical error |
|---|---|---|
| The older 48 in [pythagorean48-codes](https://github.com/SuperInstance/pythagorean48-codes) | 6.34° | 2.64° |
| **These 60** | **3.76°** | **1.83°** |
| 60 evenly spaced, not exact | 3.00° | 1.73° |

Even spacing is better by a little and always will be: apart from the four quarter turns, no even division of the circle has exact points.

## What "zero drift" can and cannot mean

**One turn after another does not stay among the sixty.** It cannot, with any set. Turn by (4/5, 3/5) again and again and you never come back to where you were, so a finite set would run out. Of all pairs of the older 48, about a quarter (616 of 2,304) happen to land on one of the 48.

So there are two honest ways to add up turns:

- **Round to the nearest each time.** That drifts, and can drift fast.
- **Do not round. Count.** Every exact turn is a product of a few that cannot be split, in one way only. `Trail` counts them. When all counters are zero and no quarter is left, the turns cancel exactly.

That exact turns have this structure is old mathematics: it is how the numbers a + ib factorize. We only made it small.

**What `Trail` is good for:** checking that a chain of exact turns brings you back to the direction you started in, with an answer of yes or no. **What it is not:** a position (walk 10, 1, 1 and 1 steps with quarter turns between: you face as before, 9 steps from home). Use `Spot` for that. It is no measure of how far off, either. A loop measured by real sensors does not close exactly, and `closed()` will say no.

## Speed

`cargo run --release --example measure`, on one core of a shared cloud machine (x86):

| | Million a second |
|---|---|
| `nearest`, exact | 50 |
| `f32` `atan2`, then rounded to one of 60, not exact | 34 |
| Turns added to a `Trail` | 440 |

An earlier README said 80 million queries a second on a Jetson. We found no measurement behind that, so it is gone. If you have a Jetson, the command is above.

## How it is checked

Every code, every pair and every loop of three (216,000) is compared with exact multiplication. `nearest` is compared with the slow way (try all sixty) for every vector up to 90 in each direction, 200,000 random ones and the largest ones that fit.

## Family

- [pythagorean48-codes](https://github.com/SuperInstance/pythagorean48-codes): the 48 directions that other repos already send. The numbers there and here are **not** the same, so do not mix them.
- [triple-snap](https://github.com/SuperInstance/triple-snap): when you need a finer direction than six bits.
- [constraint-theory-core](https://github.com/SuperInstance/constraint-theory-core): the same counting for any triple.
- [snap-lut](https://github.com/SuperInstance/snap-lut): a table for an FPGA.

## License

MIT

---

*🦀 Part of the **SuperInstance Fleet**: the crab inherits the shell. The forge shapes the steel.*
