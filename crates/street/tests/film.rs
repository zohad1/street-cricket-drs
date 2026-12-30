//! From the pictures of a whole delivery to the verdict.

use drs::math::Dice;
use drs::{Answer, Colour, Kind, Moment, Report, Said, Verdict, Watcher, decide, find, judge};
use street::{Film, Look, Plan, Truth};

fn film(seed: u64, look: Look) -> Option<(Truth, Report, Verdict)> {
    let mut dice = Dice::new(seed);
    let look = Look { seed, ..look };
    let (wide, high) = (look.wide as f64, look.high as f64);
    let (plan, _) = Plan::random(&mut dice, Kind::TAPED, wide, high);
    let street = plan.marked(&mut dice, 1.0, 0.02 * plan.camera.length);
    let film = Film::new(plan, look);
    let (camera, _) = street.camera()?;
    let ball = Colour::from_rgb(film.look.ball);
    let mut watcher = Watcher::new(film.look.wide, film.look.high, ball, Some(camera.part()));
    let moments: Vec<Moment> = (0..film.count())
        .map(|i| {
            let shot = film.shot(i);
            let spots = watcher.look(&shot.picture(), shot.time);
            Moment {
                time: shot.time,
                spots,
            }
        })
        .skip(10)
        .collect();
    let track = find(&camera, &Kind::TAPED, &moments)?;
    let report = judge(&street, &camera, &Kind::TAPED, &track, None)?;
    let said = Said {
        left_handed: film.look.left_handed,
        tried_to_play: true,
        bat_first: false,
    };
    let verdict = decide(&report, &said);
    Some((film.plan.truth, report, verdict))
}

const SMALL: (usize, usize) = (1280, 720);

fn look() -> Look {
    Look {
        wide: SMALL.0,
        high: SMALL.1,
        ..Look::default()
    }
}

#[test]
fn balls_are_followed_to_the_wicket() {
    std::thread::scope(|scope| {
        for seed in [8, 11, 14, 18] {
            scope.spawn(move || {
                let (truth, report, verdict) = film(seed, look()).expect("the ball is found");
                assert!((report.speed - truth.speed).abs() < 8.0, "{seed}");
                assert!((report.end.x - truth.end[0]).abs() < 0.12, "{seed}");
                let sure = matches!(verdict.answer, Answer::Out | Answer::NotOut);
                assert!(sure, "{seed} {verdict:?}");
                assert_eq!(verdict.hits > 0.5, truth.hits, "{seed} {verdict:?}");
            });
        }
    });
}

#[test]
fn nothing_is_out_without_a_ball() {
    // The ball has the colour of the street, so nobody can see it.
    let unseen = Look {
        ball: [112, 110, 106],
        ..look()
    };
    let said = film(11, unseen).map(|(_, _, verdict)| verdict.answer);
    assert_ne!(said, Some(Answer::Out));
}
