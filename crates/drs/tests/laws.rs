//! Law 36, one condition after another, with balls whose way is given.

use drs::verdict::{Point, Try};
use drs::{Answer, Report, Said, Wicket, decide};

/// A ball at the middle of the wicket, half as high as the stumps, in line all the way.
struct Way {
    bounce: Option<f64>,
    impact: f64,
    end: [f64; 2],
}

const PLUMB: Way = Way {
    bounce: Some(0.0),
    impact: 0.0,
    end: [0.0, 0.35],
};

const PLAYED: Said = Said {
    left_handed: false,
    tried_to_play: true,
    bat_first: false,
};

/// So far beside the middle that no part of the ball is in line.
const WIDE: f64 = 0.3;

fn point(x: f64, y: f64, z: f64) -> Point {
    let (time, u, v) = (y / 25.0, 0.0, 0.0);
    Point {
        time,
        x,
        y,
        z,
        u,
        v,
    }
}

fn report(ways: &[Way]) -> Report {
    let way = &ways[0];
    Report {
        spots: Vec::new(),
        path: Vec::new(),
        bounce: way.bounce.map(|x| point(x, 14.0, 0.0)),
        impact: point(way.impact, 18.0, 0.4),
        end: point(way.end[0], 20.0, way.end[1]),
        passed: false,
        lost: false,
        speed: 90.0,
        tries: (ways.iter())
            .map(|way| Try {
                bounce: way.bounce,
                impact: way.impact,
                end: way.end,
            })
            .collect(),
        off: 0.5,
        length: 20.0,
        batter: Wicket::STUMPS,
        ball_radius: 0.033,
    }
}

fn answer(way: Way, said: &Said) -> Answer {
    decide(&report(&[way]), said).answer
}

#[test]
fn in_line_and_hitting_is_out() {
    assert_eq!(answer(PLUMB, &PLAYED), Answer::Out);
}

#[test]
fn the_bat_first_is_never_out() {
    let said = Said {
        bat_first: true,
        ..PLAYED
    };
    assert_eq!(answer(PLUMB, &said), Answer::NotOut);
}

#[test]
fn missing_the_wicket_is_not_out() {
    for end in [[WIDE, 0.35], [-WIDE, 0.35], [0.0, 0.9]] {
        assert_eq!(answer(Way { end, ..PLUMB }, &PLAYED), Answer::NotOut);
    }
}

#[test]
fn a_ball_that_only_brushes_the_wicket_hits_it() {
    // The middle of the ball is beside the stump, but its side is not.
    let end = [Wicket::STUMPS.width / 2.0 + 0.02, 0.35];
    assert_eq!(answer(Way { end, ..PLUMB }, &PLAYED), Answer::Out);
}

#[test]
fn pitched_outside_leg_is_not_out_for_both_hands() {
    let leg = |x| Way {
        bounce: Some(x),
        ..PLUMB
    };
    let left = Said {
        left_handed: true,
        ..PLAYED
    };
    assert_eq!(answer(leg(WIDE), &PLAYED), Answer::NotOut);
    assert_eq!(answer(leg(-WIDE), &PLAYED), Answer::Out);
    assert_eq!(answer(leg(WIDE), &left), Answer::Out);
    assert_eq!(answer(leg(-WIDE), &left), Answer::NotOut);
}

#[test]
fn met_outside_off_is_out_only_without_a_shot() {
    let off = || Way {
        bounce: Some(-WIDE),
        impact: -WIDE,
        ..PLUMB
    };
    let padded_up = Said {
        tried_to_play: false,
        ..PLAYED
    };
    assert_eq!(answer(off(), &PLAYED), Answer::NotOut);
    assert_eq!(answer(off(), &padded_up), Answer::Out);
}

#[test]
fn met_outside_leg_is_not_out() {
    let way = Way {
        impact: WIDE,
        ..PLUMB
    };
    assert_eq!(answer(way, &PLAYED), Answer::NotOut);
}

#[test]
fn a_ball_that_did_not_pitch_can_be_out() {
    let way = Way {
        bounce: None,
        ..PLUMB
    };
    assert_eq!(answer(way, &PLAYED), Answer::Out);
}

#[test]
fn half_of_the_ways_is_too_close() {
    let ways = [
        PLUMB,
        Way {
            end: [WIDE, 0.35],
            ..PLUMB
        },
    ];
    let verdict = decide(&report(&ways), &PLAYED);
    assert_eq!(verdict.answer, Answer::TooClose);
    assert!((verdict.hits - 0.5).abs() < 1e-9);
}

#[test]
fn nobody_knows_where_a_lost_ball_went() {
    let mut lost = report(&[PLUMB]);
    lost.lost = true;
    assert_eq!(decide(&lost, &PLAYED).answer, Answer::NotSeen);
    let said = Said {
        bat_first: true,
        ..PLAYED
    };
    assert_eq!(decide(&lost, &said).answer, Answer::NotOut);
}

#[test]
fn a_ball_that_went_past_everything_is_not_out() {
    let mut passed = report(&[PLUMB]);
    passed.passed = true;
    assert_eq!(decide(&passed, &PLAYED).answer, Answer::NotOut);
}
