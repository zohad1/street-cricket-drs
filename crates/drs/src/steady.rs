//! Notices that the phone was moved. The marks of the wickets are wrong after that.

use crate::watch::Picture;

/// Looks for edges so many pixels around their place.
const REACH: i32 = 12;
/// The picture is cut into so many fields, and each gives one upright and one level edge.
const FIELDS: [usize; 2] = [22, 14];
/// Weaker edges are only grain.
const EDGE: i32 = 18;
/// A person in front of an edge must not count more than this.
const MOST: i32 = 36;
/// If the edges fit worse than this on average, they are somewhere else.
const LOST: f64 = 20.0;

/// Sharp edges of the street, and how bright they were.
#[derive(Clone, Debug, Default)]
pub struct Edges(Vec<(i32, i32, i32)>);

impl Edges {
    pub fn new(light: &[u8], wide: usize, high: usize) -> Self {
        let border = REACH as usize + 2;
        let mut edges = Vec::new();
        if wide <= 2 * border || high <= 2 * border {
            return Self(edges);
        }
        let at = |x: usize, y: usize| light[y * wide + x] as i32;
        let [across, down] = FIELDS;
        let (field_wide, field_high) = (wide - 2 * border, high - 2 * border);
        for field in 0..across * down {
            let (i, j) = (field % across, field / across);
            let mut best = [(EDGE, 0, 0); 2];
            for y in border + j * field_high / down..border + (j + 1) * field_high / down {
                for x in border + i * field_wide / across..border + (i + 1) * field_wide / across {
                    let upright = (at(x + 1, y) - at(x - 1, y)).abs();
                    let level = (at(x, y + 1) - at(x, y - 1)).abs();
                    for (best, strength) in best.iter_mut().zip([upright, level]) {
                        if strength > best.0 {
                            *best = (strength, x, y);
                        }
                    }
                }
            }
            for (_, x, y) in best.into_iter().filter(|best| best.0 > EDGE) {
                edges.push((x as i32, y as i32, at(x, y)));
            }
        }
        Self(edges)
    }

    pub fn are_known(&self) -> bool {
        !self.0.is_empty()
    }

    /// How many pixels the picture is beside its old place.
    pub fn moved(&self, picture: &Picture) -> f64 {
        // A wall without edges says nothing.
        if self.0.len() < 20 {
            return 0.0;
        }
        let now = |x: i32, y: i32| picture.light[y as usize * picture.wide + x as usize] as i32;
        // The sun may be brighter now. That is the same for all of the picture.
        let mut brighter: Vec<i32> = (self.0.iter())
            .map(|&(x, y, was)| now(x, y) - was)
            .collect();
        brighter.sort_unstable();
        let brighter = brighter[brighter.len() / 2];
        let wrong = |dx: i32, dy: i32| {
            let one = |&(x, y, was): &(i32, i32, i32)| {
                (now(x + dx, y + dy) - was - brighter).abs().min(MOST)
            };
            self.0.iter().map(one).sum::<i32>() as f64 / self.0.len() as f64
        };
        let here = wrong(0, 0);
        let mut best = (here, 0, 0);
        for dy in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let now = wrong(dx, dy);
                if now < best.0 {
                    best = (now, dx, dy);
                }
            }
        }
        if best.0 > LOST {
            return f64::from(2 * REACH);
        }
        // Somebody who walks by makes other places a little better, but never much.
        if best.0 > 0.75 * here {
            return 0.0;
        }
        f64::from(best.1).hypot(f64::from(best.2))
    }
}
