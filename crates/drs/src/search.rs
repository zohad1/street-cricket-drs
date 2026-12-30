//! Finds the ball among all spots: the ones that move as only a bowled ball does.
//!
//! Three spots are enough to guess a flight. Each guess is asked where the ball has to be in the
//! next picture. If there is a spot, it is added, and the guess becomes better.

use crate::camera::Camera;
use crate::fit::{Sight, hand, places, radius_error, sharp};
use crate::flight::{Ball, Flight, Kind, SIZE, STEPS, USUAL};
use crate::math::{Fitted, Square, V3, v3};
use crate::watch::Spot;
use serde::{Deserialize, Serialize};

/// All spots of one picture. Times are in seconds and in order.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Moment {
    pub time: f64,
    pub spots: Vec<Spot>,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub spots: Vec<Spot>,
    pub ball: Ball,
    /// The clock of the ball starts here.
    pub start: f64,
    pub score: f64,
}

const FIRST_LOOK: usize = 80;
/// So near, in pixels, is a crowd.
const CROWD: f64 = 60.0;
/// Squared distance, in units of what is expected, that is still the same ball.
const NEAR: f64 = 11.0;
/// So many seconds at the end may be from after the batter.
const LAST: f64 = 0.6;
/// How much better all others have to fit for each spot that is left out.
const LEFT_OUT: f64 = 3.0;
/// A ball has at least this score. Arms and shadows that happen to move like one have about 20.
const LEAST: f64 = 32.0;

struct Search<'a> {
    camera: &'a Camera,
    kind: &'a Kind,
    moments: &'a [Moment],
    scale: f64,
}

pub fn find(camera: &Camera, kind: &Kind, moments: &[Moment]) -> Option<Track> {
    let search = Search {
        camera,
        kind,
        moments,
        scale: camera.middle[0].max(camera.middle[1]) / 960.0,
    };
    let mut guesses = search.guesses();
    guesses.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut grown: Vec<Track> = Vec::new();
    let mut tried = 0;
    for (_, spots, ball) in guesses {
        let known = |track: &Track| {
            let has = |spot: &Spot| {
                (track.spots.iter()).any(|one| one.time == spot.time && close(one, spot))
            };
            spots.iter().filter(|spot| has(spot)).count() >= 2
        };
        if grown.iter().any(known) {
            continue;
        }
        grown.extend(search.grow(spots, ball));
        tried += 1;
        if tried >= FIRST_LOOK {
            break;
        }
    }
    grown.retain(|track| track.score > LEAST);
    grown.into_iter().max_by(|a, b| a.score.total_cmp(&b.score))
}

/// The ball that somebody marked with a finger, picture by picture. Nothing, if no ball flies so.
pub fn through(camera: &Camera, kind: &Kind, spots: &[Spot]) -> Option<Track> {
    let search = Search {
        camera,
        kind,
        moments: &[],
        scale: camera.middle[0].max(camera.middle[1]) / 960.0,
    };
    let mut best: Option<(f64, Track)> = None;
    // Three marks begin, and all others make it better. The first three are before the ground.
    for step in 1..=(spots.len().checked_sub(1)? / 2).min(3) {
        let three = [spots[0], spots[step], spots[2 * step]];
        let Some(mut ball) = search.flight_through(&three) else {
            continue;
        };
        let start = three[0].time;
        for many in 2 * step + 1..=spots.len() {
            let sight = search.sight(&spots[..many], start);
            let found = sight.ball(camera, &mut ball, 20);
            if many == spots.len() && best.as_ref().is_none_or(|(cost, _)| found.cost < *cost) {
                let track = Track {
                    spots: spots.to_vec(),
                    ball,
                    start,
                    score: 0.0,
                };
                best = Some((found.cost, track));
            }
        }
    }
    let (_, track) = best?;
    let ends = [track.spots[0].time, track.spots[spots.len() - 1].time];
    let way = places(&track.ball, kind, track.start, &ends);
    (way[1].y - way[0].y > 3.0).then_some(track)
}

fn close(a: &Spot, b: &Spot) -> bool {
    (a.u - b.u).hypot(a.v - b.v) < 2.0 + 0.3 * a.radius.max(b.radius)
}

type Guess = (f64, [Spot; 3], Ball);

impl Search<'_> {
    /// Three spots in neighbouring pictures that could be one ball in the air.
    fn guesses(&self) -> Vec<Guess> {
        let mut found: Vec<Guess> = Vec::new();
        for i in 0..self.moments.len() {
            for a in &self.moments[i].spots {
                for j in i + 1..self.moments.len().min(i + 3) {
                    for b in &self.moments[j].spots {
                        let (du, dv) = (b.u - a.u, b.v - a.v);
                        let gap = du.hypot(dv);
                        let most = 8.0 * a.radius.max(3.0) + 25.0 * self.scale;
                        if gap < 1.5 * self.scale || gap > most * (j - i) as f64 || !alike(a, b) {
                            continue;
                        }
                        let speed = 1.0 / (b.time - a.time);
                        for k in j + 1..self.moments.len().min(j + 3) {
                            let part = (self.moments[k].time - b.time) * speed;
                            let (u, v) = (b.u + du * part, b.v + dv * part);
                            for c in &self.moments[k].spots {
                                let off = (c.u - u).hypot(c.v - v);
                                if off > 6.0 * self.scale + 0.45 * gap * part || !alike(b, c) {
                                    continue;
                                }
                                let three = [*a, *b, *c];
                                if let Some(ball) = self.flight_through(&three) {
                                    let score = self.support(&ball, a.time);
                                    found.push((score, three, ball));
                                }
                            }
                        }
                    }
                }
            }
        }
        found
    }

    /// Without drag, place and speed follow from three spots by solving six equations.
    fn flight_through(&self, spots: &[Spot; 3]) -> Option<Ball> {
        let mut normal = Square::zero(6);
        let mut right = [0.0; 6];
        let mut add = |place: V3, speed: V3, sum: f64, weight: f64| {
            let row = [place.x, place.y, place.z, speed.x, speed.y, speed.z];
            for i in 0..6 {
                for j in 0..6 {
                    let before = normal.at(i, j);
                    normal.set(i, j, before + row[i] * row[j] * weight * weight);
                }
                right[i] += row[i] * sum * weight * weight;
            }
        };
        let [across, down, forward] = self.camera.axes;
        let from = self.camera.place;
        for spot in spots {
            let time = spot.time - spots[0].time;
            let fall = v3(0.0, 0.0, -9.81 * time * time / 2.0);
            let seen = spot.radius > 0.0;
            let depth = if seen {
                USUAL[5].0 * self.camera.zoom * self.kind.radius / spot.radius
            } else {
                12.0
            };
            let error = 1.5 * sharp(spot, self.scale);
            for (axis, at, middle) in [
                (across, spot.u, self.camera.middle[0]),
                (down, spot.v, self.camera.middle[1]),
            ] {
                let n = axis - forward * ((at - middle) / self.camera.zoom);
                let weight = self.camera.zoom / depth.clamp(2.0, 40.0) / error;
                add(n, n * time, n.dot(from) - n.dot(fall), weight);
            }
            if seen {
                let weight = spot.radius / radius_error(spot, self.scale) / depth;
                let sum = forward.dot(from) + depth - forward.dot(fall);
                add(forward, forward * time, sum, weight);
            }
        }
        // What bowlers do: around the middle, from the height of a hand, and not backwards.
        let zero = V3::default();
        let axes = [v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)];
        for (axis, usual, away) in [
            (axes[0], 0.0, 1.0),
            (axes[1], 6.0, 8.0),
            (axes[2], 1.2, 1.0),
        ] {
            add(axis, zero, usual, 1.0 / away);
        }
        for (axis, usual, away) in [
            (axes[0], 0.0, 1.5),
            (axes[1], 22.0, 8.0),
            (axes[2], -1.0, 4.0),
        ] {
            add(zero, axis, usual, 1.0 / away);
        }
        let q = normal.cholesky()?.solve_lower_twice(&right);
        let ball = Ball {
            place: v3(q[0], q[1], q[2]),
            speed: v3(q[3], q[4], q[5]),
            grip: USUAL[3].0,
            looks: USUAL[5].0,
            ..Ball::default()
        };
        let good = (0.0..self.camera.length).contains(&ball.place.y)
            && ball.place.x.abs() < 2.5
            && (0.0..3.5).contains(&ball.place.z)
            && (8.0..50.0).contains(&ball.speed.y)
            && ball.speed.x.abs() < 6.0
            && (-12.0..7.0).contains(&ball.speed.z);
        good.then_some(ball)
    }

    /// How many pictures around have something where this ball would be.
    fn support(&self, ball: &Ball, start: f64) -> f64 {
        let near: Vec<&Moment> = (self.moments.iter())
            .filter(|moment| (-0.2..0.35).contains(&(moment.time - start)))
            .collect();
        let times: Vec<f64> = near.iter().map(|moment| moment.time).collect();
        let mut score = 0.0;
        for (moment, place) in near.iter().zip(places(ball, self.kind, start, &times)) {
            let (u, v, depth) = self.camera.see(place);
            let radius = self.camera.zoom * self.kind.radius / depth.max(0.2);
            let away = 7.0 * self.scale + 60.0 * self.scale * (moment.time - start).abs();
            let hit = |spot: &&Spot| (spot.u - u).hypot(spot.v - v) < away && fits(spot, radius);
            if let Some(spot) = moment.spots.iter().find(hit) {
                let area = std::f64::consts::PI * away * away;
                score += (self.empty(moment, spot) / area).ln().max(0.0) + spot.alike;
            }
        }
        score
    }

    /// How many square pixels there are for each other spot around this one. In a crowd there is
    /// always something in the right place, so that says little.
    fn empty(&self, moment: &Moment, spot: &Spot) -> f64 {
        let near = CROWD * self.scale;
        let crowd = |one: &&Spot| (one.u - spot.u).hypot(one.v - spot.v) < near;
        let others = moment.spots.iter().filter(crowd).count() as f64 - 1.0;
        std::f64::consts::PI * near * near / (others + 0.3)
    }

    fn sight<'b>(&'b self, spots: &'b [Spot], start: f64) -> Sight<'b> {
        Sight {
            spots,
            start,
            kind: self.kind,
            scale: self.scale,
        }
    }

    fn grow(&self, three: [Spot; 3], mut ball: Ball) -> Option<Track> {
        let start = three[0].time;
        let index = |time: f64| self.moments.partition_point(|moment| moment.time < time);
        let mut spots = three.to_vec();
        let mut found = self.sight(&spots, start).ball(self.camera, &mut ball, 12);
        let mut score = 0.0;
        for forward in [true, false] {
            let mut at = index(if forward {
                three[2].time
            } else {
                three[0].time
            });
            let mut missed = 0;
            loop {
                if forward {
                    at += 1;
                } else if at == 0 {
                    break;
                } else {
                    at -= 1;
                }
                let Some(moment) = self.moments.get(at) else {
                    break;
                };
                let edge = spots[if forward { spots.len() - 1 } else { 0 }].time;
                if (moment.time - edge).abs() > 0.13 && missed >= 3 {
                    break;
                }
                let Some((spot, far)) = self.nearest(moment, &ball, start, &found, forward) else {
                    missed += 1;
                    continue;
                };
                if far > NEAR {
                    missed += 1;
                    score -= 1.5;
                    continue;
                }
                missed = 0;
                let place = if forward { spots.len() } else { 0 };
                spots.insert(place, spot);
                found = self.sight(&spots, start).ball(self.camera, &mut ball, 8);
            }
        }
        // What does not fit any more, now that everything is known, was something else.
        for _ in 0..3 {
            let far = self.distances(&spots, &ball, start);
            let worst = (far.iter().enumerate()).max_by(|a, b| a.1.total_cmp(b.1))?;
            if *worst.1 < 14.0 || spots.len() < 6 {
                break;
            }
            spots.remove(worst.0);
            self.sight(&spots, start).ball(self.camera, &mut ball, 12);
        }
        self.stop_at_the_batter(&mut spots, &mut ball, start);
        let far = self.distances(&spots, &ball, start);
        score += (spots.iter().zip(&far))
            .map(|(spot, far)| {
                let moment = &self.moments[index(spot.time)];
                // The area in which a real ball is found.
                let area = std::f64::consts::TAU * sharp(spot, self.scale).powi(2);
                (self.empty(moment, spot) / area).ln().min(6.0) - 1.0 + spot.alike - far / 2.0
            })
            .sum::<f64>();
        let ends = [spots.first()?.time, spots.last()?.time];
        let way = places(&ball, self.kind, start, &ends);
        let hand = hand(&ball);
        score -= (hand[0].powi(2) + hand[1].powi(2)) / 2.0;
        let good = spots.len() >= 6
            && way[1].y - way[0].y > 4.0
            && (0.0..9.0).contains(&way[0].y)
            && (8.0..48.0).contains(&ball.speed.y);
        good.then_some(Track {
            spots,
            ball,
            start,
            score,
        })
    }

    /// After the batter it flies in another way. So the last spots are left out, if all others fit
    /// clearly better without them.
    fn stop_at_the_batter(&self, spots: &mut Vec<Spot>, ball: &mut Ball, start: f64) {
        let last = spots[spots.len() - 1].time;
        let after = (spots.iter()).filter(|spot| spot.time > start.max(last - LAST));
        let most = after.count().min(spots.len().saturating_sub(6));
        let mut best = (f64::MAX, 0, *ball);
        // In slow motion not every picture has to be asked.
        for fewer in (0..=most).step_by(most / 20 + 1) {
            let mut ball = *ball;
            let part = &spots[..spots.len() - fewer];
            let cost = self
                .sight(part, start)
                .ball(self.camera, &mut ball, 12)
                .cost;
            let cost = cost + LEFT_OUT * fewer as f64;
            if cost < best.0 {
                best = (cost, fewer, ball);
            }
        }
        spots.truncate(spots.len() - best.1);
        *ball = best.2;
    }

    fn distances(&self, spots: &[Spot], ball: &Ball, start: f64) -> Vec<f64> {
        let times: Vec<f64> = spots.iter().map(|spot| spot.time).collect();
        let at = places(ball, self.kind, start, &times);
        (spots.iter().zip(at))
            .map(|(spot, place)| {
                let (u, v, depth) = self.camera.see(place);
                let radius = self.camera.zoom * self.kind.radius / depth.max(0.2);
                ((u - spot.u).powi(2) + (v - spot.v).powi(2)) / sharp(spot, self.scale).powi(2)
                    + size(spot, radius)
            })
            .collect()
    }

    /// The spot that fits best, and how far it is, measured by how sure the guess is. Nothing, if
    /// the ball is not in the picture.
    fn nearest(
        &self,
        moment: &Moment,
        ball: &Ball,
        start: f64,
        found: &Fitted,
        forward: bool,
    ) -> Option<(Spot, f64)> {
        let time = moment.time - start;
        let see = |q: &[f64]| {
            let mut flight = Flight::new(&Ball::from(q), self.kind);
            flight.to(time);
            (self.camera.see(flight.place), flight.place)
        };
        let mut q = ball.numbers();
        let ((u, v, depth), place) = see(&q);
        let end = self.camera.length + 1.5;
        if depth < 0.5 || (forward && place.y > end) || (!forward && place.y < 0.3) {
            return None;
        }
        // How far the guess may be off here.
        let (mut du, mut dv) = ([0.0; SIZE], [0.0; SIZE]);
        for i in 0..q.len() {
            let before = q[i];
            q[i] += STEPS[i];
            let ((u2, v2, _), _) = see(&q);
            q[i] = before;
            (du[i], dv[i]) = ((u2 - u) / STEPS[i], (v2 - v) / STEPS[i]);
        }
        let mut normal = found.normal.clone();
        for i in 0..normal.n {
            normal.set(i, i, normal.at(i, i) * 1.000001 + 1e-9);
        }
        let lower = normal.cholesky()?;
        let doubt = |d: &[f64]| {
            let x = lower.solve_lower_twice(d);
            d.iter().zip(&x).map(|(a, b)| a * b).sum::<f64>()
        };
        let most = (40.0 * self.scale).powi(2);
        let (doubt_u, doubt_v) = (doubt(&du).min(most), doubt(&dv).min(most));
        let radius = self.camera.zoom * self.kind.radius / depth;
        (moment.spots.iter())
            .filter(|spot| fits(spot, radius))
            .map(|spot| {
                let error = sharp(spot, self.scale).powi(2);
                let far = (spot.u - u).powi(2) / (error + doubt_u)
                    + (spot.v - v).powi(2) / (error + doubt_v)
                    + size(spot, radius);
                (*spot, far)
            })
            .min_by(|a, b| (a.1 - 3.0 * a.0.alike).total_cmp(&(b.1 - 3.0 * b.0.alike)))
            .or(Some((
                Spot {
                    time: 0.0,
                    u: 0.0,
                    v: 0.0,
                    radius: 0.0,
                    alike: 0.0,
                },
                f64::MAX,
            )))
    }
}

fn alike(a: &Spot, b: &Spot) -> bool {
    let (small, large) = (a.radius.min(b.radius), a.radius.max(b.radius));
    large < 1.7 * small + 1.5
}

/// How unusual its size is. A blurred edge makes it look a little smaller than it is.
fn size(spot: &Spot, radius: f64) -> f64 {
    if spot.radius == 0.0 {
        return 0.0;
    }
    ((spot.radius / (USUAL[5].0 * radius)).ln() / 0.35).powi(2)
}

/// Is this the size of a ball so far away?
fn fits(spot: &Spot, radius: f64) -> bool {
    spot.radius == 0.0 || (spot.radius < 1.8 * radius + 1.5 && spot.radius > 0.45 * radius - 0.8)
}
