//! The search gets spots only, so these tests need no pictures.

use drs::flight::{Ball, Flight};
use drs::math::{Dice, v3};
use drs::{Camera, Kind, Moment, Spot, find, through};

const RELEASE: f64 = 1.0;
const MET: f64 = 0.6;

fn phone() -> Camera {
    let (from, to) = (v3(0.4, -4.0, 1.4), v3(0.0, 18.0, 0.6));
    Camera::looking(from, to, 1500.0, 1920.0, 1080.0, 18.0)
}

fn bowled() -> Flight {
    let ball = Ball {
        place: v3(0.3, 1.3, 2.0),
        speed: v3(-0.4, 26.0, -1.0),
        swing: 0.3,
        drag: 0.0,
        bounce: 0.0,
        grip: 0.85,
        turn: 0.2,
        looks: 0.85,
    };
    Flight::new(&ball, &Kind::TAPED)
}

/// Thirty pictures a second. In each of them is the ball, if it flies, and `false_ones` others.
fn seen(ball: bool, false_ones: usize) -> Vec<Moment> {
    let (camera, mut dice) = (phone(), Dice::new(3));
    (0..60)
        .map(|i| {
            let time = f64::from(i) / 30.0;
            let mut spots: Vec<Spot> = (0..false_ones)
                .map(|_| Spot {
                    time,
                    u: dice.between(700.0, 1250.0),
                    v: dice.between(300.0, 700.0),
                    radius: dice.between(2.0, 7.0),
                    alike: dice.between(0.4, 1.0),
                })
                .collect();
            if ball && (0.0..MET).contains(&(time - RELEASE)) {
                let mut flight = bowled();
                flight.to(time - RELEASE);
                let (u, v, depth) = camera.see(flight.place);
                spots.push(Spot {
                    time,
                    u: u + 0.5 * dice.normal(),
                    v: v + 0.5 * dice.normal(),
                    radius: 0.85 * camera.zoom * Kind::TAPED.radius / depth,
                    alike: 0.9,
                });
            }
            Moment { time, spots }
        })
        .collect()
}

#[test]
fn the_ball_is_found_among_other_spots() {
    let track = find(&phone(), &Kind::TAPED, &seen(true, 6)).expect("the ball is there");
    let mut truth = bowled();
    let first = track.spots.first().unwrap().time;
    truth.to(first - RELEASE);
    assert!(track.spots.len() >= 14, "{}", track.spots.len());
    assert!((track.ball.speed.len() - 26.0).abs() < 3.0);
}

#[test]
fn spots_that_do_not_fly_are_no_ball() {
    assert!(find(&phone(), &Kind::TAPED, &seen(false, 6)).is_none());
    assert!(find(&phone(), &Kind::TAPED, &[]).is_none());
}

#[test]
fn marks_of_a_finger_have_no_size_and_are_enough() {
    let mut marks: Vec<Spot> = (seen(true, 0).into_iter())
        .flat_map(|moment| moment.spots)
        .collect();
    for mark in &mut marks {
        mark.radius = 0.0;
    }
    let track = through(&phone(), &Kind::TAPED, &marks).expect("marks lie on a way");
    assert!((track.ball.speed.len() - 26.0).abs() < 4.0);
}
