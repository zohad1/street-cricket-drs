//! Finds dots: small places that have more of the colour of the ball than what is left, right,
//! above and below of them. An edge or a line is no dot. So the ball is also found in front of a
//! person who moves.

use crate::watch::{Colour, Part, Picture, Spot};

#[derive(Default)]
pub struct Dots {
    left: usize,
    top: usize,
    wide: usize,
    high: usize,
    /// How much of the colour of the ball each pixel has.
    much: Vec<i16>,
    /// The sum of everything above and to the left, so that any rectangle needs four numbers.
    sums: Vec<i32>,
}

/// Radius in pixels of a picture that is 1920 wide.
const SIZES: [f64; 5] = [1.7, 2.4, 3.5, 5.0, 7.2];

impl Dots {
    pub fn fill(&mut self, picture: &Picture, ball: &Colour, part: Part) {
        (self.left, self.top) = (part.left, part.top);
        (self.wide, self.high) = (part.right - part.left, part.bottom - part.top);
        self.much.clear();
        let half = picture.wide.div_ceil(2);
        let (blue, red) = (ball.blue as f32 - 128.0, ball.red as f32 - 128.0);
        let long = blue.hypot(red).max(1.0);
        // Two steps of colour are worth one more step of brightness than one.
        let (blue, red) = ((blue / long * 512.0) as i32, (red / long * 512.0) as i32);
        for y in part.top..part.bottom {
            if ball.is_plain() {
                let row = y * picture.wide;
                let line = &picture.light[row + part.left..row + part.right];
                let sign = if ball.light > 90 { 1 } else { -1 };
                self.much
                    .extend(line.iter().map(|&light| light as i16 * sign));
            } else {
                let row = y / 2 * half;
                self.much.extend((part.left..part.right).map(|x| {
                    let i = row + x / 2;
                    let (b, r) = (picture.blue[i] as i32 - 128, picture.red[i] as i32 - 128);
                    ((b * blue + r * red) >> 8) as i16
                }));
            }
        }
        self.sums.clear();
        self.sums.resize((self.wide + 1) * (self.high + 1), 0);
        for y in 0..self.high {
            let (above, line) = self.sums.split_at_mut((y + 1) * (self.wide + 1));
            let above = &above[y * (self.wide + 1)..];
            let mut sum = 0;
            let much = &self.much[y * self.wide..(y + 1) * self.wide];
            for ((to, above), one) in line[1..].iter_mut().zip(&above[1..]).zip(much) {
                sum += *one as i32;
                *to = above + sum;
            }
        }
    }

    /// The middle value of a square around a pixel.
    fn square(&self, x: usize, y: usize, half: usize) -> i32 {
        let line = self.wide + 1;
        let (left, right) = (x - half, x + half + 1);
        let (top, bottom) = ((y - half) * line, (y + half + 1) * line);
        let sum = self.sums[bottom + right] - self.sums[bottom + left] - self.sums[top + right]
            + self.sums[top + left];
        // Sixteenths, because small numbers are divided.
        sum * 16 / ((2 * half + 1) * (2 * half + 1)) as i32
    }

    /// How much more it is than the least different of its four neighbours, in sixteenths.
    fn dot(&self, x: usize, y: usize, half: usize, gap: usize) -> i32 {
        let middle = self.square(x, y, half);
        let sides = [(x - gap, y), (x + gap, y), (x, y - gap), (x, y + gap)];
        let most = sides.map(|(x, y)| self.square(x, y, half));
        middle - most.into_iter().max().unwrap_or(middle)
    }

    fn shape(radius: f64) -> (usize, usize) {
        let half = (0.7 * radius).floor().max(1.0) as usize;
        (half, (radius + half as f64 + 1.5).round() as usize)
    }

    /// The same for a place that was found in another way.
    pub fn strength(&self, u: f64, v: f64, radius: f64) -> f64 {
        let (half, gap) = Self::shape(radius);
        let edge = half + gap + 1;
        let (x, y) = (u as usize, v as usize);
        let inside = x >= self.left + edge
            && y >= self.top + edge
            && x + edge < self.left + self.wide
            && y + edge < self.top + self.high;
        if !inside {
            return 0.0;
        }
        self.dot(x - self.left, y - self.top, half, gap) as f64 / 16.0
    }

    #[allow(clippy::too_many_arguments)]
    pub fn find(
        &self,
        picture: &Picture,
        ball: &Colour,
        moved: &[bool],
        time: f64,
        limit: i32,
        scale: f64,
        spots: &mut Vec<(f64, Spot)>,
    ) {
        let mut found: Vec<(i32, usize, usize, f64)> = Vec::new();
        let least = limit * 16 * 7 / 10;
        for size in SIZES {
            let radius = size * scale;
            let (half, gap) = Self::shape(radius);
            let edge = half + gap + 1;
            if self.wide <= 2 * edge || self.high <= 2 * edge {
                continue;
            }
            for y in edge..self.high - edge {
                let line = y * self.wide;
                for x in edge..self.wide - edge {
                    if !moved[line + x] {
                        continue;
                    }
                    let strong = self.dot(x, y, half, gap);
                    if strong > least {
                        found.push((strong, x, y, radius));
                    }
                }
            }
        }
        found.sort_unstable_by_key(|dot| -dot.0);
        let mut kept: Vec<(usize, usize, f64)> = Vec::new();
        for (strong, x, y, radius) in found {
            let near = |one: &(usize, usize, f64)| {
                let away = (one.0 as f64 - x as f64).hypot(one.1 as f64 - y as f64);
                away < 1.6 * one.2.max(radius) + 1.0
            };
            if kept.len() >= 40 {
                break;
            }
            if kept.iter().any(near) {
                continue;
            }
            kept.push((x, y, radius));
            if let Some(spot) = self.measure(picture, ball, x, y, radius, time) {
                let clear = (strong as f64 / 16.0 / limit as f64).min(3.0) + 1.0 + 1.5 * spot.alike;
                spots.push((clear, spot));
            }
        }
    }

    /// Its exact middle and size: all around that is more than halfway between the dot and what
    /// is beside it.
    fn measure(
        &self,
        picture: &Picture,
        ball: &Colour,
        x: usize,
        y: usize,
        radius: f64,
        time: f64,
    ) -> Option<Spot> {
        let (half, gap) = Self::shape(radius);
        let middle = self.square(x, y, half);
        let sides = [(x - gap, y), (x + gap, y), (x, y - gap), (x, y + gap)];
        let beside = sides
            .map(|(x, y)| self.square(x, y, half))
            .iter()
            .sum::<i32>()
            / 4;
        let (low, full) = ((middle + beside) / 32, (middle - beside) as f64 / 32.0);
        let reach = gap.min((1.7 * radius).ceil() as usize + 1);
        let (mut sum, mut sx, mut sy) = (0.0, 0.0, 0.0);
        for py in y - reach..=y + reach {
            for px in x - reach..=x + reach {
                let more = self.much[py * self.wide + px] as f64 - low as f64;
                let weight = (more / full.max(1.0)).clamp(0.0, 1.0);
                sum += weight;
                sx += weight * px as f64;
                sy += weight * py as f64;
            }
        }
        if sum < 3.0 {
            return None;
        }
        let (u, v) = (sx / sum, sy / sum);
        let at =
            (v as usize + self.top) / 2 * picture.wide.div_ceil(2) + (u as usize + self.left) / 2;
        let far =
            picture.blue[at].abs_diff(ball.blue) as f64 + picture.red[at].abs_diff(ball.red) as f64;
        Some(Spot {
            time,
            u: u + self.left as f64 + 0.5,
            v: v + self.top as f64 + 0.5,
            // Half of the soft edge is left out above.
            radius: 1.1 * (sum / std::f64::consts::PI).sqrt(),
            alike: (1.4 - far / 40.0).clamp(0.0, 1.0),
        })
    }
}
