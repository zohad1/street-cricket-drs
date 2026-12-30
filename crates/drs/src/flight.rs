//! How a ball flies and bounces.

use crate::math::{V3, v3};
use serde::{Deserialize, Serialize};

const GRAVITY: f64 = 9.81;
const STEP: f64 = 1.0 / 120.0;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Kind {
    /// In metres.
    pub radius: f64,
    /// Air drag for each metre of the way: ½ · density of air · area · drag coefficient / mass.
    pub drag: f64,
    /// How much of its speed downwards it has upwards after the ground.
    pub bounce: f64,
}

impl Kind {
    /// 58 g, 66 mm, drag coefficient 0.55 because of its felt.
    pub const TENNIS: Kind = Kind {
        radius: 0.033,
        drag: 0.0195,
        bounce: 0.68,
    };
    /// A tennis ball in electrical tape: smoother and a little heavier.
    pub const TAPED: Kind = Kind {
        radius: 0.0335,
        drag: 0.0155,
        bounce: 0.62,
    };
    /// 160 g, 72 mm.
    pub const CRICKET: Kind = Kind {
        radius: 0.036,
        drag: 0.0078,
        bounce: 0.52,
    };
}

/// All numbers of one delivery.
pub const SIZE: usize = 12;
pub const STEPS: [f64; SIZE] = [
    1e-4, 1e-4, 1e-4, 1e-3, 1e-3, 1e-3, 1e-3, 1e-3, 1e-4, 1e-4, 1e-3, 1e-4,
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Ball {
    /// Where it is at the start of the clock, and how fast.
    pub place: V3,
    pub speed: V3,
    /// Push to the side in the air, m/s².
    pub swing: f64,
    /// Drag, as the logarithm of its part of the usual one.
    pub drag: f64,
    /// Bounce, as the logarithm of its part of the usual one.
    pub bounce: f64,
    /// What is left of the speed along the ground.
    pub grip: f64,
    /// What the ground adds to the side, m/s.
    pub turn: f64,
    /// How large it looks, as a part of how large it is. Its soft edge is not counted.
    pub looks: f64,
}

/// What is usual for these last six, and how far it is mostly from that.
pub const USUAL: [(f64, f64); 6] = [
    (0.0, 0.8),
    (0.0, 0.15),
    (0.0, 0.16),
    (0.76, 0.09),
    (0.0, 0.6),
    (0.85, 0.09),
];

impl Ball {
    pub fn from(q: &[f64]) -> Self {
        Self {
            place: v3(q[0], q[1], q[2]),
            speed: v3(q[3], q[4], q[5]),
            swing: q[6],
            drag: q[7],
            bounce: q[8],
            grip: q[9],
            turn: q[10],
            looks: q[11],
        }
    }

    pub fn numbers(&self) -> [f64; SIZE] {
        let (p, v) = (self.place, self.speed);
        [
            p.x,
            p.y,
            p.z,
            v.x,
            v.y,
            v.z,
            self.swing,
            self.drag,
            self.bounce,
            self.grip,
            self.turn,
            self.looks,
        ]
    }
}

/// A ball on its way, that is moved in time.
#[derive(Clone, Debug)]
pub struct Flight {
    ball: Ball,
    kind: Kind,
    drag: f64,
    pub clock: f64,
    pub place: V3,
    pub speed: V3,
    /// When and where it touched the ground.
    pub bounces: Vec<(f64, V3)>,
}

impl Flight {
    pub fn new(ball: &Ball, kind: &Kind) -> Self {
        Self {
            ball: *ball,
            kind: *kind,
            drag: kind.drag * ball.drag.exp(),
            clock: 0.0,
            place: ball.place,
            speed: ball.speed,
            bounces: Vec::new(),
        }
    }

    fn pull(&self, v: V3) -> V3 {
        v * (-self.drag * v.len()) + v3(self.ball.swing, 0.0, -GRAVITY)
    }

    fn moved(&self, h: f64) -> (V3, V3) {
        let half = self.speed + self.pull(self.speed) * (h / 2.0);
        (self.place + half * h, self.speed + self.pull(half) * h)
    }

    /// Moves it to another time. Backwards, there is no ground.
    pub fn to(&mut self, time: f64) {
        while (time - self.clock).abs() > 1e-12 {
            let h = (time - self.clock).clamp(-STEP, STEP);
            let (place, speed) = self.moved(h);
            let floor = self.kind.radius;
            if h > 0.0 && place.z < floor && speed.z < 0.0 && self.place.z >= floor - 1e-9 {
                // Within one step the way down is almost a line. Two corrections are plenty.
                let mut part = h * (self.place.z - floor) / (self.place.z - place.z);
                for _ in 0..2 {
                    let (at, v) = self.moved(part);
                    part = (part - (at.z - floor) / v.z).clamp(0.0, h);
                }
                let (at, v) = self.moved(part);
                self.clock += part;
                self.place = v3(at.x, at.y, floor);
                let up = (self.kind.bounce * self.ball.bounce.exp()).min(0.95);
                self.speed = v3(
                    v.x * self.ball.grip + self.ball.turn,
                    v.y * self.ball.grip,
                    -v.z * up,
                );
                self.bounces.push((self.clock, self.place));
                if self.bounces.len() > 6 {
                    // It rolls. Nobody asks for more.
                    self.clock = time;
                    return;
                }
                continue;
            }
            (self.place, self.speed) = (place, speed);
            self.clock += h;
        }
    }

    /// Moves it until it is `y` metres down the pitch, or gives up after two seconds.
    pub fn until(&mut self, y: f64) -> bool {
        let end = self.clock + 2.0;
        while self.place.y < y {
            if self.clock > end || self.speed.y < 1.0 {
                return false;
            }
            let time = ((y - self.place.y) / self.speed.y).clamp(1e-7, STEP);
            self.to(self.clock + time);
            if y - self.place.y < 1e-6 {
                break;
            }
        }
        true
    }
}
