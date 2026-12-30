//! What is bowled, and how the street looks.

use drs::camera::{Camera, Street, Wicket};
use drs::flight::{Ball, Flight, Kind};
use drs::math::{Dice, V3, v3};
use serde::{Deserialize, Serialize};

/// A delivery as a bowler thinks of it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Bowled {
    /// From the hand, km/h.
    pub pace: f64,
    /// Where it pitches: metres in front of the batter's wicket, and to the right of the middle.
    pub short: f64,
    pub line: f64,
    /// The ground turns it to the right, m/s.
    pub turn: f64,
    /// The air pushes it to the right, m/s².
    pub swing: f64,
    /// Where the hand is.
    pub hand: f64,
    pub high: f64,
    /// The body is between the hand and the stumps. Usually it is on the other side of the hand.
    pub around: bool,
    /// How far in front of the wicket it meets the batter.
    pub met: f64,
    /// Different from the usual, as parts of it.
    pub bounce: f64,
    pub grip: f64,
}

impl Default for Bowled {
    fn default() -> Self {
        Self {
            pace: 80.0,
            short: 4.5,
            line: 0.0,
            turn: 0.0,
            swing: 0.0,
            hand: -0.45,
            high: 2.1,
            around: false,
            met: 1.3,
            bounce: 0.0,
            grip: 0.76,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    pub wide: usize,
    pub high: usize,
    /// Pictures in a second, and for how much of a second each of them collects light.
    pub rate: f64,
    pub open: f64,
    /// Grain, in steps of brightness out of 255.
    pub grain: f64,
    /// Wind at the phone, in pixels.
    pub wind: f64,
    /// Stored as a film, which rounds away what is small.
    pub packed: bool,
    pub shadows: bool,
    pub passers: bool,
    pub ball: [u8; 3],
    pub shirt: [u8; 3],
    /// Hardly anybody wears pads in the street.
    pub legs: [u8; 3],
    pub left_handed: bool,
    pub seed: u64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            wide: 1920,
            high: 1080,
            rate: 30.0,
            open: 1.0 / 500.0,
            grain: 2.5,
            wind: 0.0,
            packed: true,
            shadows: true,
            passers: false,
            ball: [236, 236, 230],
            shirt: [58, 88, 140],
            legs: [70, 76, 92],
            left_handed: false,
            seed: 1,
        }
    }
}

/// What really happened.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Truth {
    pub speed: f64,
    /// Where it bounced, met the batter, and would have passed the wicket.
    pub bounce: Option<[f64; 3]>,
    pub impact: [f64; 3],
    pub end: [f64; 3],
    pub hits: bool,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub ball: Ball,
    pub kind: Kind,
    pub camera: Camera,
    pub bowler: Wicket,
    pub batter: Wicket,
    /// When it leaves the hand and when it meets the batter, in seconds of the film.
    pub release: f64,
    pub met: f64,
    /// When it was on the ground before that.
    pub pitched: Option<f64>,
    pub met_at: V3,
    /// How far the body of the bowler is to the right of the hand.
    pub body: f64,
    pub truth: Truth,
}

const RELEASE: f64 = 1.0;

impl Plan {
    /// Nothing, if this delivery does not arrive.
    pub fn new(bowled: &Bowled, kind: Kind, camera: Camera, batter: Wicket) -> Option<Self> {
        let length = camera.length;
        let from = v3(bowled.hand, 1.4, bowled.high);
        let goal = v3(bowled.line, length - bowled.short, kind.radius);
        let pace = bowled.pace / 3.6;
        let mut ball = Ball {
            place: from,
            speed: v3(0.0, pace, 0.0),
            swing: bowled.swing,
            drag: 0.0,
            bounce: bowled.bounce,
            grip: bowled.grip,
            turn: bowled.turn,
            looks: 1.0,
        };
        // Aims again and again until it pitches where it should.
        let (mut aim_x, mut aim_z) = (0.0, -1.0);
        for _ in 0..40 {
            let along = pace * pace - aim_x * aim_x - aim_z * aim_z;
            if along <= 25.0 {
                return None;
            }
            ball.speed = v3(aim_x, along.sqrt(), aim_z);
            let mut flight = Flight::new(&ball, &kind);
            flight.to(2.5);
            let (time, place) = *flight.bounces.first()?;
            aim_x += 0.8 * (goal.x - place.x) / time;
            // Farther away needs less of a push down.
            aim_z += 0.5 * (goal.y - place.y) / time * (2.3 / place.y.max(1.0));
        }
        let mut flight = Flight::new(&ball, &kind);
        if !flight.until(length - bowled.met) {
            return None;
        }
        let (met, met_at) = (flight.clock, flight.place);
        let pitched = flight.bounces.first().map(|(time, _)| RELEASE + time);
        let bounce = flight.bounces.first().map(|(_, p)| [p.x, p.y, p.z]);
        if !flight.until(length) {
            return None;
        }
        let end = flight.place;
        let hits =
            end.x.abs() < batter.width / 2.0 + kind.radius && end.z < batter.height + kind.radius;
        Some(Self {
            ball,
            kind,
            camera,
            bowler: Wicket::STUMPS,
            batter,
            release: RELEASE,
            met: RELEASE + met,
            pitched,
            met_at,
            body: bowled.hand.signum() * if bowled.around { -0.36 } else { 0.36 },
            truth: Truth {
                speed: bowled.pace,
                bounce,
                impact: [met_at.x, met_at.y, met_at.z],
                end: [end.x, end.y, end.z],
                hits,
            },
        })
    }

    /// A ball that meets the legs, by somebody who plays in the street.
    pub fn random(dice: &mut Dice, kind: Kind, wide: f64, high: f64) -> (Self, Bowled) {
        loop {
            let length = dice.between(15.0, 20.2);
            let place = v3(
                dice.between(-0.6, 0.6),
                -dice.between(3.4, 5.5),
                dice.between(1.2, 1.7),
            );
            let goal = v3(
                dice.between(-0.2, 0.2),
                length * 0.55,
                dice.between(0.2, 0.7),
            );
            let zoom = 0.72 * wide.max(high) * dice.between(0.88, 1.12);
            let camera = Camera::looking(place, goal, zoom, wide, high, length);
            let around = dice.between(0.0, 1.0) < 0.2;
            let hand = if around {
                dice.between(0.6, 0.95)
            } else {
                dice.between(0.15, 0.5)
            };
            let hand = hand
                * if dice.between(0.0, 1.0) < 0.5 {
                    1.0
                } else {
                    -1.0
                };
            let bowled = Bowled {
                pace: dice.between(55.0, 115.0),
                short: dice.between(2.4, 7.5),
                line: dice.normal() * 0.16,
                turn: dice.normal() * 0.6,
                swing: dice.normal() * 0.7,
                hand,
                high: dice.between(1.85, 2.25),
                around,
                met: dice.between(0.6, 1.9),
                bounce: dice.normal() * 0.14,
                grip: 0.76 + dice.normal() * 0.07,
            };
            let batter = Wicket::STUMPS;
            let Some(plan) = Self::new(&bowled, kind, camera, batter) else {
                continue;
            };
            let all_seen = (plan.bowler.corners(0.0).iter())
                .chain(&plan.batter.corners(length))
                .chain(&[v3(hand, 1.4, 2.3)])
                .all(|corner| {
                    let (u, v, depth) = plan.camera.see(*corner);
                    depth > 0.5 && (8.0..wide - 8.0).contains(&u) && (8.0..high - 8.0).contains(&v)
                });
            if all_seen && plan.met_at.z < 0.85 && plan.met_at.x.abs() < 0.32 {
                return (plan, bowled);
            }
        }
    }

    /// The street as somebody marks it with a finger that is a little off.
    pub fn marked(&self, dice: &mut Dice, finger: f64, length_error: f64) -> Street {
        let [wide, high] = [2.0 * self.camera.middle[0], 2.0 * self.camera.middle[1]];
        let length = self.camera.length;
        let mut mark = |corner: V3| {
            let (u, v, _) = self.camera.see(corner);
            [u + dice.normal() * finger, v + dice.normal() * finger]
        };
        let bowler_marks = self.bowler.corners(0.0).map(&mut mark);
        let batter_marks = self.batter.corners(length).map(&mut mark);
        Street {
            length: length + dice.normal() * length_error,
            length_error: length_error.max(0.02),
            bowler: self.bowler,
            batter: self.batter,
            bowler_marks,
            batter_marks,
            wide,
            high,
        }
    }
}
