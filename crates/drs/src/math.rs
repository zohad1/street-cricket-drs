//! The little algebra that is needed here.

use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V3 {
        self * (1.0 / self.len())
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

/// Three rows.
pub type M3 = [V3; 3];

pub fn turn(m: &M3, v: V3) -> V3 {
    v3(m[0].dot(v), m[1].dot(v), m[2].dot(v))
}

pub fn product(a: &M3, b: &M3) -> M3 {
    let row = |r: V3| b[0] * r.x + b[1] * r.y + b[2] * r.z;
    [row(a[0]), row(a[1]), row(a[2])]
}

/// The rotation around `w` by its length (Rodrigues).
pub fn rotation(w: V3) -> M3 {
    let angle = w.len();
    if angle < 1e-12 {
        return [v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)];
    }
    let u = w * (1.0 / angle);
    let (s, c) = angle.sin_cos();
    let row = |e: V3| e * c + e.cross(u) * s + u * (u.dot(e) * (1.0 - c));
    [
        row(v3(1.0, 0.0, 0.0)),
        row(v3(0.0, 1.0, 0.0)),
        row(v3(0.0, 0.0, 1.0)),
    ]
}

/// A square matrix, row after row.
#[derive(Clone, Debug)]
pub struct Square {
    pub n: usize,
    pub a: Vec<f64>,
}

impl Square {
    pub fn zero(n: usize) -> Self {
        Self {
            n,
            a: vec![0.0; n * n],
        }
    }
    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.a[i * self.n + j]
    }
    pub fn set(&mut self, i: usize, j: usize, x: f64) {
        self.a[i * self.n + j] = x;
    }

    /// The lower half L with L·Lᵀ = self. Nothing, if it is not positive.
    pub fn cholesky(&self) -> Option<Square> {
        let n = self.n;
        let mut l = Square::zero(n);
        for i in 0..n {
            for j in 0..=i {
                let sum: f64 = (0..j).map(|k| l.at(i, k) * l.at(j, k)).sum();
                let rest = self.at(i, j) - sum;
                if i == j {
                    if rest <= 0.0 || !rest.is_finite() {
                        return None;
                    }
                    l.set(i, i, rest.sqrt());
                } else {
                    l.set(i, j, rest / l.at(j, j));
                }
            }
        }
        Some(l)
    }

    /// With self = L from `cholesky`: the x with L·Lᵀ·x = b.
    pub fn solve_lower_twice(&self, b: &[f64]) -> Vec<f64> {
        let mut x = b.to_vec();
        for i in 0..self.n {
            let sum: f64 = (0..i).map(|k| self.at(i, k) * x[k]).sum();
            x[i] = (x[i] - sum) / self.at(i, i);
        }
        self.solve_upper(x)
    }

    /// With self = L: the x with Lᵀ·x = b. If b is plain noise, x is noise with the covariance
    /// (L·Lᵀ)⁻¹.
    pub fn solve_upper(&self, mut x: Vec<f64>) -> Vec<f64> {
        for i in (0..self.n).rev() {
            let sum: f64 = (i + 1..self.n).map(|k| self.at(k, i) * x[k]).sum();
            x[i] = (x[i] - sum) / self.at(i, i);
        }
        x
    }
}

/// What a least-squares search found.
pub struct Fitted {
    pub cost: f64,
    /// JᵀJ, whose inverse is the covariance.
    pub normal: Square,
}

/// Levenberg and Marquardt: changes `q` until the sum of the squares of `errors` is small.
pub fn least_squares(
    q: &mut [f64],
    steps: &[f64],
    rounds: usize,
    errors: &dyn Fn(&[f64], &mut Vec<f64>),
) -> Fitted {
    let n = q.len();
    let sum = |r: &[f64]| r.iter().map(|e| e * e).sum::<f64>();
    let (mut now, mut next) = (Vec::new(), Vec::new());
    errors(q, &mut now);
    let mut cost = sum(&now);
    let mut damping = 1e-3;
    let mut normal = Square::zero(n);
    let mut columns = vec![Vec::new(); n];
    let mut moved = true;
    for _ in 0..rounds {
        if moved {
            for i in 0..n {
                let before = q[i];
                q[i] += steps[i];
                errors(q, &mut columns[i]);
                q[i] = before;
                for (one, base) in columns[i].iter_mut().zip(&now) {
                    *one = (*one - base) / steps[i];
                }
            }
            for i in 0..n {
                for j in 0..=i {
                    let sum: f64 = columns[i].iter().zip(&columns[j]).map(|(a, b)| a * b).sum();
                    normal.set(i, j, sum);
                    normal.set(j, i, sum);
                }
            }
        }
        let down: Vec<f64> = (columns.iter())
            .map(|c| -c.iter().zip(&now).map(|(a, b)| a * b).sum::<f64>())
            .collect();
        let mut damped = normal.clone();
        for i in 0..n {
            damped.set(i, i, normal.at(i, i) * (1.0 + damping) + 1e-12);
        }
        let Some(l) = damped.cholesky() else {
            damping *= 10.0;
            moved = false;
            continue;
        };
        let change = l.solve_lower_twice(&down);
        let tried: Vec<f64> = q.iter().zip(&change).map(|(a, b)| a + b).collect();
        errors(&tried, &mut next);
        let tried_cost = sum(&next);
        moved = tried_cost < cost;
        if moved {
            q.copy_from_slice(&tried);
            std::mem::swap(&mut now, &mut next);
            let better = cost - tried_cost;
            cost = tried_cost;
            damping = (damping * 0.3).max(1e-9);
            if better < 1e-5 * (1.0 + cost) {
                break;
            }
        } else {
            damping *= 6.0;
            if damping > 1e8 {
                break;
            }
        }
    }
    Fitted { cost, normal }
}

/// Random numbers that are the same each time.
#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xd1b5_4a32_d192_ed03)
    }
    pub fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// From `a` to `b`, all alike.
    pub fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * (self.roll() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Around 0, mostly within 1 (a normal distribution).
    pub fn normal(&mut self) -> f64 {
        let u = self.between(1e-12, 1.0);
        let angle = self.between(0.0, std::f64::consts::TAU);
        (-2.0 * u.ln()).sqrt() * angle.cos()
    }
}
