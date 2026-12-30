//! Where the ball would have gone, how sure that is, and what the Laws say about it.

use crate::camera::{self, Camera, Street};
use crate::fit::{Sight, places};
use crate::flight::{Ball, Flight, Kind};
use crate::math::{Dice, V3};
use crate::search::Track;
use crate::watch::Spot;
use serde::{Deserialize, Serialize};

/// How many streets and balls are tried that fit what was seen about as well.
const TRIES: usize = 400;
/// For so many seconds it has to be seen after the bounce.
const SEEN_AFTER: f64 = 0.05;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub time: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// In the picture.
    pub u: f64,
    pub v: f64,
}

/// One of the tries: where it bounced, where it met the batter, and where it passed the wicket.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Try {
    /// Nothing, if it met the batter before the ground.
    pub bounce: Option<f64>,
    pub impact: f64,
    pub end: [f64; 2],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Seen from the hand to the batter.
    pub spots: Vec<Spot>,
    /// The way from the first spot to the wicket.
    pub path: Vec<Point>,
    pub bounce: Option<Point>,
    /// Where it met the batter, or was last seen.
    pub impact: Point,
    /// At the wicket.
    pub end: Point,
    /// It was seen behind the wicket. Nobody stopped it.
    pub passed: bool,
    /// It pitched, but was hardly seen after that. Nobody can say where it went.
    pub lost: bool,
    /// From the hand, km/h.
    pub speed: f64,
    pub tries: Vec<Try>,
    /// How many pixels the way is beside what was seen.
    pub off: f64,
    pub length: f64,
    pub batter: camera::Wicket,
    pub ball_radius: f64,
}

/// Follows a delivery from the first spot to the batter's wicket.
fn follow(camera: &Camera, kind: &Kind, ball: &Ball, times: [f64; 3]) -> Option<Whole> {
    let [first, start, impact] = times;
    let mut flight = Flight::new(ball, kind);
    flight.to(first - start);
    let point = |flight: &Flight| {
        let (u, v, _) = camera.see(flight.place);
        let V3 { x, y, z } = flight.place;
        Point {
            time: start + flight.clock,
            x,
            y,
            z,
            u,
            v,
        }
    };
    let speed = flight.speed.len() * 3.6;
    let mut path = vec![point(&flight)];
    let mut flight_on = flight.clone();
    flight.to(impact - start);
    let before = flight.bounces.first().copied();
    let met = point(&flight);
    while flight_on.place.y < camera.length - 0.3 && path.len() < 400 {
        flight_on.to(flight_on.clock + 1.0 / 120.0);
        path.push(point(&flight_on));
    }
    if !flight_on.until(camera.length) {
        return None;
    }
    let end = point(&flight_on);
    path.push(end);
    let bounce = before.map(|(time, place)| {
        let (u, v, _) = camera.see(place);
        Point {
            time: start + time,
            x: place.x,
            y: place.y,
            z: place.z,
            u,
            v,
        }
    });
    Some(Whole {
        path,
        bounce,
        impact: met,
        end,
        speed,
    })
}

struct Whole {
    path: Vec<Point>,
    bounce: Option<Point>,
    impact: Point,
    end: Point,
    speed: f64,
}

/// `met` is the time at which it met the batter, if somebody said so.
pub fn judge(
    street: &Street,
    camera: &Camera,
    kind: &Kind,
    track: &Track,
    met: Option<f64>,
) -> Option<Report> {
    let mut spots = track.spots.clone();
    if let Some(met) = met {
        spots.retain(|spot| spot.time <= met + 1e-6);
    }
    let (first, last) = (spots.first()?.time, spots.last()?.time);
    let start = track.start.clamp(first, last);
    let mut ball = track.ball;
    if start != track.start {
        let mut flight = Flight::new(&track.ball, kind);
        flight.to(start - track.start);
        (ball.place, ball.speed) = (flight.place, flight.speed);
    }
    let sight = Sight {
        spots: &spots,
        start,
        kind,
        scale: street.long_side() / 1920.0,
    };
    let (q, found) = sight.both(street, camera, &ball);
    let split = |q: &[f64]| {
        (
            camera.changed(&q[..camera::SIZE]),
            Ball::from(&q[camera::SIZE..]),
        )
    };
    let (best_camera, best_ball) = split(&q);
    // Between the last picture with the ball and the next one, it met the batter.
    let gap = (last - first) / (spots.len().max(2) - 1) as f64;
    let middle = met.unwrap_or(last + gap / 2.0);
    let whole = follow(&best_camera, kind, &best_ball, [first, start, middle])?;

    let times: Vec<f64> = spots.iter().map(|spot| spot.time).collect();
    let at = places(&best_ball, kind, start, &times);
    let off = (spots.iter().zip(&at))
        .map(|(spot, place)| {
            let (u, v, _) = best_camera.see(*place);
            (u - spot.u).powi(2) + (v - spot.v).powi(2)
        })
        .sum::<f64>();
    let off = (off / spots.len() as f64).sqrt();

    // If it fits worse than expected, everything is less sure.
    let more = (found.cost / (3 * spots.len()) as f64).max(1.0).sqrt();
    let mut normal = found.normal;
    for i in 0..normal.n {
        normal.set(i, i, normal.at(i, i) * 1.000001 + 1e-9);
    }
    let lower = normal.cholesky()?;
    let mut dice = Dice::new(7);
    let mut tries = Vec::with_capacity(TRIES);
    for _ in 0..TRIES {
        let noise = (0..q.len()).map(|_| dice.normal() * more).collect();
        let change = lower.solve_upper(noise);
        let other: Vec<f64> = q.iter().zip(change).map(|(a, b)| a + b).collect();
        let (camera, ball) = split(&other);
        let when = met.unwrap_or(last + dice.between(0.0, gap));
        if let Some(whole) = follow(&camera, kind, &ball, [first, start, when]) {
            tries.push(Try {
                bounce: whole.bounce.map(|point| point.x),
                impact: whole.impact.x,
                end: [whole.end.x, whole.end.z],
            });
        }
    }
    if tries.len() < TRIES / 2 {
        return None;
    }
    let length = best_camera.length;
    // The bounce changes its way, so what counts is what was seen after it. If somebody said when
    // it met the batter, and that was before the ground, there is no bounce.
    let mut on = Flight::new(&best_ball, kind);
    on.until(length);
    let pitched = on.bounces.first().map(|(time, _)| start + time);
    let after = |time: f64| spots.iter().filter(|spot| spot.time > time).count();
    let lost = pitched.is_some_and(|time| {
        met.is_none_or(|met| met > time) && (after(time) < 2 || last - time < SEEN_AFTER)
    });
    let mut path = whole.path;
    if path.len() > 90 {
        let (step, end) = (path.len().div_ceil(90), path[path.len() - 1]);
        path = path.into_iter().step_by(step).collect();
        path.push(end);
    }
    Some(Report {
        path,
        bounce: whole.bounce,
        impact: whole.impact,
        end: whole.end,
        passed: at.last()?.y > length + 0.1,
        lost,
        speed: whole.speed,
        tries,
        off,
        length,
        batter: street.batter,
        ball_radius: kind.radius,
        spots,
    })
}

/// What only somebody who was there can say.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Said {
    pub left_handed: bool,
    pub tried_to_play: bool,
    pub bat_first: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Answer {
    Out,
    NotOut,
    TooClose,
    /// The ball was not seen after it pitched.
    NotSeen,
}

/// How many of a hundred tries say so.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub answer: Answer,
    pub out: f64,
    /// It would have hit the wicket.
    pub hits: f64,
    /// It pitched outside leg stump.
    pub pitched_outside_leg: f64,
    /// It met the batter outside off stump, or outside leg stump.
    pub met_outside_off: f64,
    pub met_outside_leg: f64,
}

/// From here on it is said as if it were certain.
pub const SURE: f64 = 0.85;

/// Law 36, leg before wicket.
pub fn decide(report: &Report, said: &Said) -> Verdict {
    // Seen by the umpire, the off side of a right-handed batter is on the left.
    let off = if said.left_handed { 1.0 } else { -1.0 };
    let half = report.batter.width / 2.0;
    let radius = report.ball_radius;
    let (mut out, mut hits, mut leg, mut met_off, mut met_leg) = (0, 0, 0, 0, 0);
    for one in &report.tries {
        let [x, z] = one.end;
        let hit = x.abs() < half + radius && z < report.batter.height + radius;
        let pitched_leg = one.bounce.is_some_and(|x| x * off < -half);
        let outside_off = one.impact * off > half;
        let outside_leg = one.impact * off < -half;
        hits += hit as usize;
        leg += pitched_leg as usize;
        met_off += outside_off as usize;
        met_leg += outside_leg as usize;
        let in_line = !outside_leg && (!outside_off || !said.tried_to_play);
        out += (hit && !pitched_leg && in_line && !said.bat_first && !report.passed) as usize;
    }
    let part = |count: usize| count as f64 / report.tries.len().max(1) as f64;
    let out = part(out);
    Verdict {
        answer: match out {
            // For this nobody has to know where it went.
            _ if said.bat_first => Answer::NotOut,
            _ if report.lost => Answer::NotSeen,
            _ if out >= SURE => Answer::Out,
            _ if out <= 1.0 - SURE => Answer::NotOut,
            _ => Answer::TooClose,
        },
        out,
        hits: part(hits),
        pitched_outside_leg: part(leg),
        met_outside_off: part(met_off),
        met_outside_leg: part(met_leg),
    }
}
