use drs::Kind;
use drs::flight::{Ball, Flight};
use drs::math::{V3, v3};

fn thrown(place: V3, speed: V3) -> Ball {
    Ball {
        place,
        speed,
        swing: 0.0,
        drag: 0.0,
        bounce: 0.0,
        grip: 0.85,
        turn: 0.0,
        looks: 0.85,
    }
}

const HAND: V3 = v3(0.1, 1.3, 2.0);

#[test]
fn without_air_it_falls_as_in_the_school_book() {
    let mut ball = thrown(HAND, v3(0.5, 20.0, 1.0));
    ball.drag = -30.0;
    let mut flight = Flight::new(&ball, &Kind::TENNIS);
    flight.to(0.4);
    assert!((flight.place.x - (0.1 + 0.5 * 0.4)).abs() < 1e-4);
    assert!((flight.place.y - (1.3 + 20.0 * 0.4)).abs() < 1e-4);
    let height = 2.0 + 0.4 - 0.5 * 9.81 * 0.16;
    assert!((flight.place.z - height).abs() < 2e-3, "{}", flight.place.z);
}

#[test]
fn air_slows_a_tennis_ball_more_than_a_cricket_ball() {
    let ball = thrown(HAND, v3(0.0, 28.0, 0.0));
    let after = |kind| {
        let mut flight = Flight::new(&ball, &kind);
        flight.to(0.4);
        flight.speed.y
    };
    let (tennis, cricket) = (after(Kind::TENNIS), after(Kind::CRICKET));
    assert!(tennis < cricket && cricket < 28.0, "{tennis} {cricket}");
}

#[test]
fn it_bounces_lower_each_time_and_never_goes_below_the_ground() {
    let mut flight = Flight::new(&thrown(HAND, v3(0.0, 15.0, 0.0)), &Kind::TAPED);
    let mut top = f64::MAX;
    let mut last = 0;
    let mut highest: f64 = 0.0;
    for i in 1..400 {
        flight.to(f64::from(i) * 0.005);
        assert!(flight.place.z > Kind::TAPED.radius - 1e-3);
        if flight.bounces.len() > last {
            last = flight.bounces.len();
            assert!(highest < top);
            (top, highest) = (highest.max(flight.place.z).max(0.1).max(highest), 0.0);
            if last == 1 {
                top = HAND.z;
            }
        }
        highest = highest.max(flight.place.z);
    }
    assert!(last >= 2);
}

#[test]
fn many_small_steps_are_the_same_as_one_large_one() {
    let mut ball = thrown(HAND, v3(-0.4, 25.0, -1.0));
    (ball.swing, ball.turn) = (1.2, 0.8);
    let mut once = Flight::new(&ball, &Kind::TAPED);
    once.to(0.7);
    let mut often = Flight::new(&ball, &Kind::TAPED);
    for i in 1..=70 {
        often.to(f64::from(i) * 0.01);
    }
    assert!((once.place - often.place).len() < 2e-3);
}

#[test]
fn the_way_back_leads_to_the_hand() {
    let mut there = Flight::new(&thrown(HAND, v3(0.3, 24.0, 0.5)), &Kind::TAPED);
    there.to(0.3);
    let mut back = Flight::new(&thrown(there.place, there.speed), &Kind::TAPED);
    back.to(-0.3);
    assert!((back.place - HAND).len() < 1e-3);
}
