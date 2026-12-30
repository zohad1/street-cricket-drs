//! Bowler, batter, keeper, and somebody who walks by.

use crate::draw::Stick;
use crate::plan::{Look, Plan};
use drs::math::{V3, v3};

const SKIN: [u8; 3] = [146, 102, 74];
const HAIR: [u8; 3] = [34, 28, 26];
const WOOD: [u8; 3] = [214, 178, 118];

fn stick(from: V3, to: V3, a: f64, b: f64, colour: [u8; 3]) -> Stick {
    Stick {
        from,
        to,
        thick: [a, b],
        colour,
    }
}

fn mix(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Somebody who stands, walks or runs. `pace` moves the legs.
fn person(at: V3, size: f64, pace: f64, shirt: [u8; 3], trousers: [u8; 3]) -> Vec<Stick> {
    let up = |x: f64, y: f64, z: f64| at + v3(x, y, z * size);
    let (swing, lift) = (0.28 * pace.sin(), 0.12 * pace.cos().max(0.0));
    let hip = up(0.0, 0.0, 0.92);
    let neck = up(0.0, 0.05, 1.46);
    vec![
        stick(
            up(-0.1, swing, 0.05 + lift),
            hip + v3(-0.09, 0.0, 0.0),
            0.06,
            0.09,
            trousers,
        ),
        stick(
            up(0.1, -swing, 0.05),
            hip + v3(0.09, 0.0, 0.0),
            0.06,
            0.09,
            trousers,
        ),
        stick(hip, neck, 0.15, 0.17, shirt),
        stick(
            neck + v3(-0.2, 0.0, 0.0),
            up(-0.27, -swing, 0.95),
            0.05,
            0.04,
            SKIN,
        ),
        stick(
            neck + v3(0.2, 0.0, 0.0),
            up(0.27, swing, 0.95),
            0.05,
            0.04,
            SKIN,
        ),
        stick(up(0.0, 0.05, 1.62), up(0.0, 0.05, 1.68), 0.1, 0.1, HAIR),
    ]
}

/// Everybody at this time. Who is farther away comes first.
pub fn all(plan: &Plan, look: &Look, time: f64) -> Vec<(f64, Vec<Stick>)> {
    let length = plan.camera.length;
    let mut everybody = Vec::new();

    if look.passers {
        let x = -3.2 + 1.5 * time;
        let walker = person(
            v3(x, length + 4.2, 0.0),
            0.98,
            time * 7.0,
            [176, 60, 58],
            [70, 70, 78],
        );
        everybody.push((length + 4.2, walker));
    }

    // The keeper goes down and to the side.
    let down = ((time - plan.release) / 0.5).clamp(0.0, 1.0);
    let keeper = v3(
        0.55 + 0.15 * (time * 3.0).sin(),
        length + 2.6,
        -0.32 * (1.0 - down * 0.4),
    );
    everybody.push((
        length + 2.6,
        person(keeper, 1.0, 0.4, [120, 122, 60], [54, 56, 64]),
    ));

    everybody.push((plan.met_at.y, batter(plan, look, time)));

    // The bowler runs on and out of the way.
    let side = plan.ball.place.x.signum();
    let run = time - plan.release;
    let at = v3(
        plan.ball.place.x + plan.body + side * (run.max(0.0) * 0.9).min(1.0),
        0.75 + if run < 0.0 {
            run * 4.0
        } else {
            (run * 2.6).min(2.2)
        },
        0.0,
    );
    let mut bowler = person(at, 1.02, 2.0 + time * 11.0, [226, 214, 178], [44, 52, 70]);
    let arm = -plan.body.signum();
    let shoulder = at + v3(arm * 0.2, 0.05, 1.48);
    bowler[if arm < 0.0 { 3 } else { 4 }] = stick(shoulder, hand(plan, time), 0.05, 0.04, SKIN);
    everybody.push((at.y, bowler));
    everybody
}

/// Where the bowling hand is. It lets the ball go at the top of its round.
pub fn hand(plan: &Plan, time: f64) -> V3 {
    let run = time - plan.release;
    let top = plan.ball.place;
    let reach = 0.68;
    let angle = (run * 15.0).clamp(-3.0, 2.2);
    let shoulder = top
        + v3(
            0.0,
            run.clamp(-1.0, 0.0) * 4.0 + run.clamp(0.0, 1.0) * 2.6,
            -reach,
        );
    shoulder + v3(0.0, angle.sin() * reach, angle.cos() * reach)
}

/// The front leg goes to where the ball is, because this is about leg before wicket.
fn batter(plan: &Plan, look: &Look, time: f64) -> Vec<Stick> {
    let length = plan.camera.length;
    let off = if look.left_handed { 1.0 } else { -1.0 };
    let met = plan.met_at;
    let step = ((time - plan.met + 0.34) / 0.3).clamp(0.0, 1.0);
    let step = step * step * (3.0 - 2.0 * step);
    let tap = 0.03 * (time * 5.0).sin();
    // Behind its front there is a leg, so that the ball meets it and does not go into it.
    let front = v3(met.x - off * 0.01, met.y + 0.1, 0.05);
    let foot = mix(v3(-off * 0.28, length - 1.0, 0.05), front, step);
    let back = v3(-off * 0.3, length - 0.45, 0.05);
    let hip = mix(
        v3(-off * 0.3, length - 0.75, 0.92),
        v3(met.x * 0.5 - off * 0.16, met.y + 0.45, 0.88),
        step,
    );
    let knee = mix(foot, hip, 0.52) + v3(0.0, -0.1 * step, 0.0);
    let neck = hip + v3(off * 0.05, -0.1 - 0.12 * step, 0.54);
    let hands = mix(
        v3(-off * 0.12, length - 1.05, 0.88 + tap),
        v3(met.x + off * 0.26, met.y + 0.12, 0.8),
        step,
    );
    let blade = mix(
        hands + v3(off * 0.1, 0.15, -0.72),
        hands + v3(off * 0.14, 0.02, -0.7),
        step,
    );
    vec![
        stick(back, hip + v3(-off * 0.05, 0.0, 0.0), 0.08, 0.1, look.legs),
        stick(hip, neck, 0.15, 0.17, look.shirt),
        stick(
            neck + v3(0.0, -0.05, 0.16),
            neck + v3(0.0, -0.05, 0.22),
            0.11,
            0.11,
            HAIR,
        ),
        stick(knee, hip, 0.09, 0.1, [92, 96, 104]),
        stick(foot, knee, 0.085, 0.1, look.legs),
        stick(neck + v3(off * 0.15, 0.0, -0.05), hands, 0.05, 0.045, SKIN),
        stick(neck + v3(-off * 0.15, 0.0, -0.05), hands, 0.05, 0.045, SKIN),
        stick(hands, mix(hands, blade, 0.3), 0.02, 0.025, WOOD),
        stick(mix(hands, blade, 0.34), blade, 0.05, 0.054, WOOD),
    ]
}
