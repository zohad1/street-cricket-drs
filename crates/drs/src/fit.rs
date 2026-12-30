//! Changes the numbers of a delivery until it fits what was seen.

use crate::camera::{self, Camera, Street};
use crate::flight::{self, Ball, Flight, Kind, USUAL};
use crate::math::{Fitted, V3, least_squares};
use crate::watch::Spot;

/// How exactly the middle of a ball is found, in pixels of a picture that is 1920 wide.
const SHARP: f64 = 0.8;

/// Where the ball was seen, and how much that may be wrong.
pub struct Sight<'a> {
    pub spots: &'a [Spot],
    /// The clock of the ball starts here.
    pub start: f64,
    pub kind: &'a Kind,
    pub scale: f64,
}

pub fn sharp(spot: &Spot, scale: f64) -> f64 {
    // A large or smeared ball has a less certain middle.
    SHARP * scale + 0.06 * spot.radius
}

pub fn radius_error(spot: &Spot, scale: f64) -> f64 {
    0.7 * scale + 0.16 * spot.radius
}

/// Where the ball is at some times, which are in order.
pub fn places(ball: &Ball, kind: &Kind, start: f64, times: &[f64]) -> Vec<V3> {
    let mut places = vec![V3::default(); times.len()];
    let split = times.partition_point(|&time| time < start);
    let mut back = Flight::new(ball, kind);
    for i in (0..split).rev() {
        back.to(times[i] - start);
        places[i] = back.place;
    }
    let mut on = Flight::new(ball, kind);
    for i in split..times.len() {
        on.to(times[i] - start);
        places[i] = on.place;
    }
    places
}

/// Every ball comes from a hand near the bowler's wicket. How far is this one from that?
pub fn hand(ball: &Ball) -> [f64; 2] {
    let time = (1.3 - ball.place.y) / ball.speed.y.max(5.0);
    let x = ball.place.x + ball.speed.x * time;
    let z = ball.place.z + ball.speed.z * time - 4.9 * time * time;
    [x / 0.6, (z - 1.95) / 0.3]
}

impl Sight<'_> {
    fn errors(&self, camera: &Camera, q: &[f64], times: &[f64], out: &mut Vec<f64>) {
        let ball = Ball::from(q);
        let at = places(&ball, self.kind, self.start, times);
        for (spot, place) in self.spots.iter().zip(at) {
            let (u, v, depth) = camera.see(place);
            let error = sharp(spot, self.scale);
            let behind = if depth < 0.2 { 1e3 } else { 0.0 };
            out.push((u - spot.u) / error + behind);
            out.push((v - spot.v) / error + behind);
            if spot.radius > 0.0 {
                let radius = ball.looks * camera.zoom * self.kind.radius / depth.max(0.2);
                out.push((radius - spot.radius) / radius_error(spot, self.scale));
            }
        }
        // What no bowler does: throw it far beside the pitch, or with the speed of a train.
        out.extend([q[3] / 2.0, (q[4] - 22.0) / 9.0, q[5] / 6.0]);
        out.extend(hand(&ball));
        for (value, (usual, away)) in q[6..].iter().zip(USUAL) {
            out.push((value - usual) / away);
        }
    }

    /// The ball alone. The camera stays as it is.
    pub fn ball(&self, camera: &Camera, ball: &mut Ball, rounds: usize) -> Fitted {
        let times: Vec<f64> = self.spots.iter().map(|spot| spot.time).collect();
        let mut q = ball.numbers();
        let found = least_squares(&mut q, &flight::STEPS, rounds, &|q, out| {
            out.clear();
            self.errors(camera, q, &times, out);
        });
        *ball = Ball::from(&q);
        found
    }

    /// The ball and the camera together. So a doubt about the corners of the wickets becomes a
    /// doubt about the ball. The first numbers are those of the camera.
    pub fn both(&self, street: &Street, camera: &Camera, ball: &Ball) -> (Vec<f64>, Fitted) {
        let times: Vec<f64> = self.spots.iter().map(|spot| spot.time).collect();
        let mut q = vec![0.0; camera::SIZE];
        q.extend(ball.numbers());
        let steps: Vec<f64> = (camera::STEPS.iter().chain(&flight::STEPS))
            .copied()
            .collect();
        let found = least_squares(&mut q, &steps, 30, &|q, out| {
            out.clear();
            let camera = camera.changed(&q[..camera::SIZE]);
            street.errors(&camera, out);
            self.errors(&camera, &q[camera::SIZE..], &times, out);
        });
        (q, found)
    }
}
