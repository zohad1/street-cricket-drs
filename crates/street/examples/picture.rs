//! Saves some pictures of a random delivery, to look at them.
//!
//!     cargo run --release -p street --example picture -- <folder> <seed>

use drs::Kind;
use drs::math::Dice;
use std::io::Write;
use street::{Film, Look, Plan};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let seed: u64 = std::env::args().nth(2).map_or(1, |s| s.parse().unwrap());
    let look = Look {
        passers: true,
        seed,
        ..Look::default()
    };
    let (plan, bowled) = Plan::random(&mut Dice::new(seed), Kind::TAPED, 1920.0, 1080.0);
    println!("{bowled:?}\n{:?}", plan.truth);
    let film = Film::new(plan, look);
    let first = (film.plan.release * film.look.rate) as usize;
    let last = (film.plan.met * film.look.rate) as usize;
    for (name, i) in [("a", first), ("b", first + 5), ("c", last - 3), ("d", last)] {
        let shot = film.shot(i);
        let mut out = format!("P6 {} {} 255\n", shot.wide, shot.high).into_bytes();
        for y in 0..shot.high {
            for x in 0..shot.wide {
                let half = y / 2 * shot.wide.div_ceil(2) + x / 2;
                let l = shot.light[y * shot.wide + x] as f32;
                let (b, r) = (
                    shot.blue[half] as f32 - 128.0,
                    shot.red[half] as f32 - 128.0,
                );
                out.extend(
                    [l + 1.402 * r, l - 0.344 * b - 0.714 * r, l + 1.772 * b].map(|c| c as u8),
                );
            }
        }
        std::fs::File::create(format!("{folder}/{name}.ppm"))
            .unwrap()
            .write_all(&out)
            .unwrap();
    }
}
