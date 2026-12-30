//! Where the phone is, found from the corners of the two wickets.
//!
//! The street: `x` to the right as the umpire sees it, `y` from the bowler's wicket to the
//! batter's, `z` up. All in metres. The bowler's wicket is at `y = 0`.

use crate::math::{M3, V3, least_squares, product, rotation, turn, v3};
use crate::watch::Part;
use serde::{Deserialize, Serialize};

/// Anything that stands at one end: stumps, a chair, a crate, a brick.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Wicket {
    pub width: f64,
    pub height: f64,
}

impl Wicket {
    /// Three stumps with bails, as in the Laws of Cricket.
    pub const STUMPS: Wicket = Wicket {
        width: 0.2286,
        height: 0.711,
    };

    /// Foot left, foot right, top left, top right.
    pub fn corners(&self, y: f64) -> [V3; 4] {
        let side = self.width / 2.0;
        [
            v3(-side, y, 0.0),
            v3(side, y, 0.0),
            v3(-side, y, self.height),
            v3(side, y, self.height),
        ]
    }
}

/// What somebody told the program about the street.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Street {
    /// From wicket to wicket.
    pub length: f64,
    /// How far this may be wrong. Paces are worse than a tape.
    pub length_error: f64,
    pub bowler: Wicket,
    pub batter: Wicket,
    /// Points in the picture, in the order of `Wicket::corners`.
    pub bowler_marks: [[f64; 2]; 4],
    pub batter_marks: [[f64; 2]; 4],
    /// Size of the picture.
    pub wide: f64,
    pub high: f64,
}

/// How exactly a finger sets a corner, in pixels of a picture that is 1920 wide.
const FINGER: f64 = 1.5;
/// Most phones film with a focal length of about 0.72 times the long side of the picture.
const USUAL_ZOOM: f64 = 0.72;
const ZOOM_ERROR: f64 = 0.15;

/// Numbers that say where the camera is: a small turn, its place, its zoom, and the length of the
/// pitch.
pub const SIZE: usize = 8;
pub const STEPS: [f64; SIZE] = [1e-5, 1e-5, 1e-5, 1e-4, 1e-4, 1e-4, 1e-5, 1e-4];

#[derive(Clone, Debug)]
pub struct Camera {
    /// Rows: right, down, forward.
    pub axes: M3,
    pub place: V3,
    /// Focal length in pixels.
    pub zoom: f64,
    pub middle: [f64; 2],
    pub length: f64,
}

impl Camera {
    pub fn looking(from: V3, to: V3, zoom: f64, wide: f64, high: f64, length: f64) -> Self {
        let forward = (to - from).unit();
        let right = forward.cross(v3(0.0, 0.0, 1.0)).unit();
        Self {
            axes: [right, forward.cross(right), forward],
            place: from,
            zoom,
            middle: [wide / 2.0, high / 2.0],
            length,
        }
    }

    /// The same camera, changed a little by the numbers of a search.
    pub fn changed(&self, q: &[f64]) -> Self {
        Self {
            axes: product(&rotation(v3(q[0], q[1], q[2])), &self.axes),
            place: self.place + v3(q[3], q[4], q[5]),
            zoom: self.zoom * q[6].exp(),
            middle: self.middle,
            length: self.length + q[7],
        }
    }

    /// Where a point is in the picture, and how far in front of the camera.
    pub fn see(&self, point: V3) -> (f64, f64, f64) {
        let p = turn(&self.axes, point - self.place);
        let depth = if p.z.abs() < 1e-6 { 1e-6 } else { p.z };
        (
            self.middle[0] + self.zoom * p.x / depth,
            self.middle[1] + self.zoom * p.y / depth,
            p.z,
        )
    }
}

impl Camera {
    /// The part of the picture through which a ball can fly from the hand to the wicket.
    pub fn part(&self) -> Part {
        let [wide, high] = self.middle.map(|half| 2.0 * half);
        let (mut left, mut right, mut top, mut bottom) = (wide, 0.0f64, high, 0.0f64);
        for x in [-1.1, 1.1] {
            for (y, z) in [(1.0, 2.5), (4.5, 0.0), (self.length + 0.6, 0.0), (1.0, 1.2)] {
                let (u, v, _) = self.see(v3(x, y, z));
                (left, right) = (left.min(u), right.max(u));
                (top, bottom) = (top.min(v), bottom.max(v));
            }
        }
        let whole = |value: f64, end: f64| value.clamp(0.0, end) as usize;
        Part {
            left: whole(left, wide - 32.0) & !1,
            top: whole(top, high - 32.0) & !1,
            right: whole(right, wide),
            bottom: whole(bottom, high),
        }
    }
}

impl Street {
    pub fn long_side(&self) -> f64 {
        self.wide.max(self.high)
    }

    /// How wrong the marks are with this camera, and how unusual its zoom and length are.
    pub fn errors(&self, camera: &Camera, out: &mut Vec<f64>) {
        let finger = FINGER * self.long_side() / 1920.0;
        let near = self.bowler.corners(0.0).into_iter().zip(self.bowler_marks);
        let far = (self.batter.corners(camera.length).into_iter()).zip(self.batter_marks);
        for (corner, mark) in near.chain(far) {
            let (u, v, depth) = camera.see(corner);
            // Behind the camera is no place for a wicket.
            let wrong = if depth < 0.1 { 1e4 } else { 0.0 };
            out.push((u - mark[0]) / finger + wrong);
            out.push((v - mark[1]) / finger + wrong);
        }
        out.push((camera.zoom / (USUAL_ZOOM * self.long_side())).ln() / ZOOM_ERROR);
        out.push((camera.length - self.length) / self.length_error.max(0.005));
    }

    /// The camera that fits the marks best, and how many pixels they are off on average.
    pub fn camera(&self) -> Option<(Camera, f64)> {
        let mut best: Option<(f64, Camera)> = None;
        for back in [2.5, 4.0, 7.0] {
            for side in [-1.0, 0.0, 1.0] {
                let from = v3(side, -back, 1.4);
                let to = v3(0.0, self.length, 0.4);
                let zoom = USUAL_ZOOM * self.long_side();
                let mut camera = Camera::looking(from, to, zoom, self.wide, self.high, self.length);
                let mut cost = f64::MAX;
                for _ in 0..2 {
                    let mut q = [0.0; SIZE];
                    let start = camera.clone();
                    let found = least_squares(&mut q, &STEPS, 25, &|q, out| {
                        out.clear();
                        self.errors(&start.changed(q), out);
                    });
                    camera = start.changed(&q);
                    cost = found.cost;
                }
                if cost.is_finite() && best.as_ref().is_none_or(|(least, _)| cost < *least) {
                    best = Some((cost, camera));
                }
            }
        }
        let (_, camera) = best?;
        let mut off = 0.0;
        let near = self.bowler.corners(0.0).into_iter().zip(self.bowler_marks);
        let far = (self.batter.corners(camera.length).into_iter()).zip(self.batter_marks);
        for (corner, mark) in near.chain(far) {
            let (u, v, depth) = camera.see(corner);
            if depth < 0.1 {
                return None;
            }
            off += (u - mark[0]).hypot(v - mark[1]) / 8.0;
        }
        Some((camera, off))
    }
}
