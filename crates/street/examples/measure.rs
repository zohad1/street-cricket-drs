//! Films many made-up deliveries, asks for a verdict on each, and compares it with the truth.
//!
//!     cargo run --release -p street --example measure -- <how many> [part of a name]

use drs::math::Dice;
use drs::watch::{Colour, Part};
use drs::{Answer, Kind, Moment, Report, Said, Watcher, decide, find, judge};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use street::{Film, Look, Plan};

struct Case {
    name: &'static str,
    look: Look,
    kind: Kind,
    finger: f64,
}

struct Result {
    seed: u64,
    seen: usize,
    side: f64,
    up: f64,
    speed: f64,
    hits: bool,
    says: f64,
    answer: Answer,
    seconds: f64,
}

/// Filming takes much longer than searching. With `KEEP` in the environment, the spots of each
/// delivery are kept in `.cache`, for work on the search alone.
fn watch(case: &Case, seed: u64, film: &Film, part: Part) -> (Vec<Moment>, f64) {
    let file = format!(
        ".cache/spots/{}-{seed}.json",
        case.name.replace([' ', ','], "-")
    );
    let keep = std::env::var("KEEP").is_ok();
    if keep && let Ok(text) = std::fs::read_to_string(&file) {
        return (serde_json::from_str(&text).unwrap(), 0.0);
    }
    let ball = Colour::from_rgb(film.look.ball);
    let mut watcher = Watcher::new(film.look.wide, film.look.high, ball, Some(part));
    let mut moments = Vec::new();
    let first = (0.35 * film.look.rate) as usize;
    let mut spent = 0.0;
    for i in 0..film.count() {
        let shot = film.shot(i);
        let clock = std::time::Instant::now();
        let spots = watcher.look(&shot.picture(), shot.time);
        spent += clock.elapsed().as_secs_f64();
        if i >= first {
            moments.push(Moment {
                time: shot.time,
                spots,
            });
        }
    }
    if keep {
        std::fs::create_dir_all(".cache/spots").unwrap();
        std::fs::write(file, serde_json::to_string(&moments).unwrap()).unwrap();
    }
    (moments, spent)
}

fn one(case: &Case, seed: u64) -> (Film, Option<(Report, f64)>) {
    let mut dice = Dice::new(seed);
    let look = Look {
        seed,
        left_handed: seed.is_multiple_of(3),
        ..case.look.clone()
    };
    let (plan, _) = Plan::random(&mut dice, case.kind, look.wide as f64, look.high as f64);
    let scale = look.wide as f64 / 1920.0;
    let street = plan.marked(&mut dice, case.finger * scale, 0.02 * plan.camera.length);
    let film = Film::new(plan, look);
    let Some((camera, _)) = street.camera() else {
        return (film, None);
    };
    let (moments, spent) = watch(case, seed, &film, camera.part());
    if std::env::var("SHOW").is_ok() {
        for moment in &moments {
            if !(film.plan.release..film.plan.met + 0.1).contains(&moment.time) {
                continue;
            }
            let at = film.ball_at(moment.time);
            let (u, v, d) = film.plan.camera.see(at);
            let near = (moment.spots.iter()).min_by(|a, b| {
                (a.u - u)
                    .hypot(a.v - v)
                    .total_cmp(&(b.u - u).hypot(b.v - v))
            });
            let radius = film.plan.camera.zoom * case.kind.radius / d;
            print!(
                "{:.3} y{:5.1} ({u:6.1} {v:6.1} r{radius:4.1}) {:2} spots, ",
                moment.time,
                at.y,
                moment.spots.len()
            );
            match near {
                Some(s) => println!(
                    "off {:5.1} {:5.1} r{:4.1} a{:.1}",
                    s.u - u,
                    s.v - v,
                    s.radius,
                    s.alike
                ),
                None => println!("none"),
            }
        }
    }
    let clock = std::time::Instant::now();
    let report = Some(()).and_then(|()| {
        let track = find(&camera, &case.kind, &moments)?;
        if std::env::var("SHOW").is_ok() {
            for spot in &track.spots {
                let at = film.ball_at(spot.time);
                let (u, v, d) = film.plan.camera.see(at);
                println!(
                    "{:.3} {:7.1} {:7.1} r{:4.1} a{:.1} | true {u:7.1} {v:7.1} r{:4.1} y{:.1}",
                    spot.time,
                    spot.u,
                    spot.v,
                    spot.radius,
                    spot.alike,
                    film.plan.camera.zoom * case.kind.radius / d,
                    at.y
                );
            }
            println!(
                "release {:.3} met {:.3} score {}",
                film.plan.release, film.plan.met, track.score
            );
        }
        judge(&street, &camera, &case.kind, &track, None)
    });
    let judged = clock.elapsed().as_secs_f64();
    if std::env::var("SHOW").is_ok() {
        println!(
            "look {:.1} ms a picture, search {:.0} ms",
            spent * 1e3 / film.count() as f64,
            judged * 1e3
        );
    }
    (film, report.map(|report| (report, judged)))
}

fn measure(case: &Case, count: usize) {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= count {
                        return;
                    }
                    let (film, report) = one(case, i as u64 + 1);
                    let result = report.map(|(report, seconds)| {
                        let truth = film.plan.truth;
                        // Batters always try to play, and never touch it with the bat.
                        let said = Said {
                            tried_to_play: true,
                            left_handed: film.look.left_handed,
                            bat_first: false,
                        };
                        let verdict = decide(&report, &said);
                        Result {
                            seed: i as u64 + 1,
                            seen: report.spots.len(),
                            side: (report.end.x - truth.end[0]).abs() * 100.0,
                            up: (report.end.z - truth.end[2]).abs() * 100.0,
                            speed: (report.speed - truth.speed).abs(),
                            hits: truth.hits,
                            says: verdict.hits,
                            answer: verdict.answer,
                            seconds,
                        }
                    });
                    results.lock().unwrap().push(result);
                }
            });
        }
    });
    let all = results.into_inner().unwrap();
    let found: Vec<&Result> = all.iter().flatten().collect();
    let n = found.len().max(1) as f64;
    let at = |part: f64, value: &dyn Fn(&Result) -> f64| {
        let mut values: Vec<f64> = found.iter().map(|r| value(r)).collect();
        values.sort_by(f64::total_cmp);
        values.get((part * n) as usize).copied().unwrap_or(f64::NAN)
    };
    let sure: Vec<&&Result> = (found.iter())
        .filter(|r| r.answer != Answer::NotSeen && !(0.15..=0.85).contains(&r.says))
        .collect();
    let wrong: Vec<u64> = sure
        .iter()
        .filter(|r| (r.says > 0.5) != r.hits)
        .map(|r| r.seed)
        .collect();
    let how_many = |answer: Answer| found.iter().filter(|r| r.answer == answer).count() as f64;
    println!(
        "{:26} found {:3.0}% | side {:4.1} (90%: {:5.1}) cm, height {:4.1} ({:5.1}) cm, speed {:.1} km/h | sure {:3.0}%, of them wrong {:4.1}% {:?} | too close {:2.0}%, lost {:2.0}% | seen {:.0} | {:.2} s",
        case.name,
        100.0 * n / count as f64,
        at(0.5, &|r| r.side),
        at(0.9, &|r| r.side),
        at(0.5, &|r| r.up),
        at(0.9, &|r| r.up),
        at(0.5, &|r| r.speed),
        100.0 * sure.len() as f64 / n,
        100.0 * wrong.len() as f64 / sure.len().max(1) as f64,
        &wrong[..wrong.len().min(8)],
        100.0 * how_many(Answer::TooClose) / n,
        100.0 * how_many(Answer::NotSeen) / n,
        at(0.5, &|r| r.seen as f64),
        at(0.5, &|r| r.seconds),
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().map_or(60, |n| n.parse().unwrap());
    let only = args.next().unwrap_or_default();
    let look = Look::default();
    let case = |name, look: Look| Case {
        name,
        look,
        kind: Kind::TAPED,
        finger: 1.5,
    };
    let cases = [
        case("30 pictures a second", look.clone()),
        case(
            "60 pictures a second",
            Look {
                rate: 60.0,
                open: 1.0 / 800.0,
                ..look.clone()
            },
        ),
        case(
            "120 pictures a second",
            Look {
                rate: 120.0,
                open: 1.0 / 1000.0,
                ..look.clone()
            },
        ),
        case(
            "smaller picture, 1280",
            Look {
                wide: 1280,
                high: 720,
                ..look.clone()
            },
        ),
        case(
            "evening, much grain",
            Look {
                grain: 6.0,
                open: 1.0 / 120.0,
                ..look.clone()
            },
        ),
        case(
            "wind at the phone",
            Look {
                wind: 1.0,
                ..look.clone()
            },
        ),
        case(
            "somebody walks by",
            Look {
                passers: true,
                ..look.clone()
            },
        ),
        case(
            "white pads, white ball",
            Look {
                legs: [232, 232, 226],
                ..look.clone()
            },
        ),
        case(
            "shirt like the ball",
            Look {
                shirt: [226, 226, 220],
                passers: true,
                ..look.clone()
            },
        ),
        Case {
            kind: Kind::TENNIS,
            ..case(
                "green tennis ball",
                Look {
                    ball: [200, 222, 60],
                    ..look.clone()
                },
            )
        },
        Case {
            kind: Kind::CRICKET,
            ..case(
                "red cricket ball",
                Look {
                    ball: [150, 34, 36],
                    ..look.clone()
                },
            )
        },
        Case {
            finger: 3.0,
            ..case("corners set badly", look)
        },
    ];
    if let Ok(seed) = std::env::var("SHOW") {
        let case = cases.iter().find(|case| case.name.contains(&only)).unwrap();
        let (film, report) = one(case, seed.parse().unwrap());
        println!("{:?}", film.plan.truth);
        if let Some((report, _)) = report {
            println!(
                "speed {:.1} bounce {:?}\nend {:?} off {:.2}",
                report.speed, report.bounce, report.end, report.off
            );
            println!("{:?}", decide(&report, &Said::default()));
        }
        return;
    }
    for case in cases.iter().filter(|case| case.name.contains(&only)) {
        measure(case, count);
    }
}
