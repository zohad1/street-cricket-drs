//! Takes the pictures.

use crate::draw::{Canvas, Rgb, Stick, street};
use crate::people;
use crate::plan::{Look, Plan};
use drs::Picture;
use drs::flight::Flight;
use drs::math::{Dice, V3, v3};

/// One picture, as a phone gives it: brightness, and two colour planes of half the size.
#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub time: f64,
    pub wide: usize,
    pub high: usize,
    pub light: Vec<u8>,
    pub blue: Vec<u8>,
    pub red: Vec<u8>,
}

impl Shot {
    pub fn picture(&self) -> Picture<'_> {
        Picture {
            wide: self.wide,
            high: self.high,
            light: &self.light,
            blue: &self.blue,
            red: &self.red,
        }
    }
}

pub struct Film {
    pub plan: Plan,
    pub look: Look,
    empty: Vec<Rgb>,
    sun: V3,
    /// What the ball does after it met the batter.
    away: V3,
    start: f64,
}

impl Film {
    pub fn new(plan: Plan, look: Look) -> Self {
        let mut dice = Dice::new(look.seed ^ 0x51ee7);
        let wickets = [(0.0, plan.bowler), (plan.camera.length, plan.batter)];
        let empty = street(&plan.camera, wickets, look.wide, look.high, look.seed);
        let side = if dice.between(0.0, 1.0) < 0.5 {
            1.0
        } else {
            -1.0
        };
        Self {
            sun: v3(side * dice.between(0.3, 0.9), dice.between(-0.5, 0.5), -1.0),
            away: v3(
                dice.normal() * 1.5,
                -dice.between(0.5, 3.0),
                dice.between(0.0, 2.0),
            ),
            start: dice.between(0.0, 1.0 / look.rate),
            empty,
            plan,
            look,
        }
    }

    /// Until the ball lies somewhere in front of the batter.
    pub fn count(&self) -> usize {
        ((self.plan.met + 0.45) * self.look.rate) as usize
    }

    pub fn time(&self, i: usize) -> f64 {
        self.start + i as f64 / self.look.rate
    }

    pub fn ball_at(&self, time: f64) -> V3 {
        let plan = &self.plan;
        if time < plan.release {
            return people::hand(plan, time);
        }
        if time < plan.met {
            let mut flight = Flight::new(&plan.ball, &plan.kind);
            flight.to(time - plan.release);
            return flight.place;
        }
        let t = time - plan.met;
        let mut at = plan.met_at + self.away * t + v3(0.0, 0.0, -4.9 * t * t);
        at.z = at.z.max(plan.kind.radius);
        at
    }

    fn colours(&self, i: usize) -> Vec<Rgb> {
        let Look {
            wide, high, wind, ..
        } = self.look;
        let time = self.time(i);
        let blow = [
            wind * (time * 9.1).sin(),
            wind * 0.7 * (time * 13.7 + 1.0).sin(),
        ];
        let mut pixels = if wind > 0.0 {
            moved(&self.empty, wide, high, blow)
        } else {
            self.empty.clone()
        };
        let mut canvas = Canvas {
            wide,
            high,
            pixels: &mut pixels,
        };
        let camera = &self.plan.camera;
        let mut everybody = people::all(&self.plan, &self.look, time);
        let ball = self.ball_at(time);
        if self.look.shadows {
            for stick in everybody.iter().flat_map(|(_, sticks)| sticks) {
                canvas.shadow(camera, blow, self.sun, stick);
            }
            let radius = self.plan.kind.radius;
            let dot = Stick {
                from: ball,
                to: ball,
                thick: [radius; 2],
                colour: [0; 3],
            };
            canvas.shadow(camera, blow, self.sun, &dot);
        }
        everybody.sort_by(|a, b| b.0.total_cmp(&a.0));
        // At the same distance as the leg, the ball is in front of it.
        let mut waiting = true;
        for (y, sticks) in &everybody {
            if waiting && *y < ball.y - 0.02 {
                self.throw(&mut canvas, time, blow);
                waiting = false;
            }
            for stick in sticks {
                canvas.stick(camera, blow, stick);
            }
        }
        if waiting {
            self.throw(&mut canvas, time, blow);
        }
        pixels
    }

    fn throw(&self, canvas: &mut Canvas, time: f64, blow: [f64; 2]) {
        let parts = 9;
        let places: Vec<[f64; 3]> = (0..parts)
            .filter_map(|k| {
                let when = time + self.look.open * (k as f64 / (parts - 1) as f64 - 0.5);
                let (u, v, depth) = self.plan.camera.see(self.ball_at(when));
                let radius = self.plan.camera.zoom * self.plan.kind.radius / depth;
                (depth > 0.5).then_some([u + blow[0], v + blow[1], radius])
            })
            .collect();
        canvas.ball(&places, self.look.ball);
    }

    pub fn shot(&self, i: usize) -> Shot {
        let Look {
            wide,
            high,
            grain,
            packed,
            seed,
            ..
        } = self.look;
        let pixels = self.colours(i);
        let mut dice = Dice::new(seed.wrapping_mul(7919) + i as u64);
        let light: Vec<f32> = pixels
            .iter()
            .map(|[r, g, b]| 0.299 * r + 0.587 * g + 0.114 * b)
            .collect();
        let (half_wide, half_high) = (wide.div_ceil(2), high.div_ceil(2));
        let mut blue = vec![0.0; half_wide * half_high];
        let mut red = blue.clone();
        for y in 0..half_high {
            for x in 0..half_wide {
                let mut sum = [0.0; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (px, py) = ((2 * x + dx).min(wide - 1), (2 * y + dy).min(high - 1));
                    for (total, one) in sum.iter_mut().zip(pixels[py * wide + px]) {
                        *total += one / 4.0;
                    }
                }
                let [r, g, b] = sum;
                let at = y * half_wide + x;
                blue[at] = 128.0 - 0.169 * r - 0.331 * g + 0.5 * b;
                red[at] = 128.0 + 0.5 * r - 0.419 * g - 0.081 * b;
            }
        }
        let mut noisy = |plane: Vec<f32>, grain: f64| -> Vec<f32> {
            // One throw of the dice for two pixels: quick, and nobody can see it.
            let mut spare = None;
            plane
                .into_iter()
                .map(|value| {
                    let noise = spare.take().unwrap_or_else(|| {
                        let (a, b) = pair(&mut dice);
                        spare = Some(b);
                        a
                    });
                    value + noise * grain as f32
                })
                .collect()
        };
        let mut planes = [
            (noisy(light, grain), wide, high, 1.0),
            (noisy(blue, grain * 0.6), half_wide, half_high, 1.4),
            (noisy(red, grain * 0.6), half_wide, half_high, 1.4),
        ];
        if packed {
            for (plane, wide, high, coarse) in &mut planes {
                pack(plane, *wide, *high, *coarse);
            }
        }
        let [light, blue, red] =
            planes.map(|(plane, ..)| plane.into_iter().map(|v| v.round() as u8).collect());
        Shot {
            time: self.time(i),
            wide,
            high,
            light,
            blue,
            red,
        }
    }
}

fn pair(dice: &mut Dice) -> (f32, f32) {
    let radius = (-2.0 * dice.between(1e-9, 1.0).ln()).sqrt();
    let (sin, cos) = dice.between(0.0, std::f64::consts::TAU).sin_cos();
    ((radius * cos) as f32, (radius * sin) as f32)
}

/// The whole picture a part of a pixel to the side.
fn moved(from: &[Rgb], wide: usize, high: usize, by: [f64; 2]) -> Vec<Rgb> {
    let split = |x: f64| (x.floor() as isize, (x - x.floor()) as f32);
    let ((ix, fx), (iy, fy)) = (split(-by[0]), split(-by[1]));
    let get = |x: isize, y: isize| {
        let x = x.clamp(0, wide as isize - 1) as usize;
        from[y.clamp(0, high as isize - 1) as usize * wide + x]
    };
    let mut out = Vec::with_capacity(from.len());
    for y in 0..high as isize {
        for x in 0..wide as isize {
            let (a, b) = (get(x + ix, y + iy), get(x + ix + 1, y + iy));
            let (c, d) = (get(x + ix, y + iy + 1), get(x + ix + 1, y + iy + 1));
            let mut pixel = [0.0; 3];
            for i in 0..3 {
                let top = a[i] + (b[i] - a[i]) * fx;
                let low = c[i] + (d[i] - c[i]) * fx;
                pixel[i] = top + (low - top) * fy;
            }
            out.push(pixel);
        }
    }
    out
}

/// What film files do: squares of 8 by 8 are taken as waves, and weak waves are rounded away.
fn pack(plane: &mut [f32], wide: usize, high: usize, coarse: f32) {
    let mut wave = [[0.0f32; 8]; 8];
    for (k, row) in wave.iter_mut().enumerate() {
        let scale = if k == 0 { (1.0f32 / 8.0).sqrt() } else { 0.5 };
        for (n, value) in row.iter_mut().enumerate() {
            let angle = std::f32::consts::PI * (2 * n + 1) as f32 * k as f32 / 16.0;
            *value = scale * angle.cos();
        }
    }
    for top in (0..high.saturating_sub(7)).step_by(8) {
        for left in (0..wide.saturating_sub(7)).step_by(8) {
            let mut block = [[0.0f32; 8]; 8];
            for (y, row) in block.iter_mut().enumerate() {
                let at = (top + y) * wide + left;
                row.copy_from_slice(&plane[at..at + 8]);
            }
            let mut half = [[0.0f32; 8]; 8];
            for k in 0..8 {
                for y in 0..8 {
                    half[y][k] = (0..8).map(|n| wave[k][n] * block[y][n]).sum();
                }
            }
            for k in 0..8 {
                for x in 0..8 {
                    let sum: f32 = (0..8).map(|n| wave[k][n] * half[n][x]).sum();
                    let step = coarse * (4.0 + 2.2 * (k + x) as f32);
                    block[k][x] = (sum / step).round() * step;
                }
            }
            for x in 0..8 {
                for y in 0..8 {
                    half[y][x] = (0..8).map(|k| wave[k][y] * block[k][x]).sum();
                }
            }
            for y in 0..8 {
                for x in 0..8 {
                    plane[(top + y) * wide + left + x] =
                        (0..8).map(|k| wave[k][x] * half[y][k]).sum();
                }
            }
        }
    }
}
