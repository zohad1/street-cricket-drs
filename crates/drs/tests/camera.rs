use drs::math::{Dice, v3};
use drs::{Camera, Street, Wicket};

const WIDE: f64 = 1920.0;
const HIGH: f64 = 1080.0;

fn phone() -> Camera {
    let (from, to) = (v3(0.4, -4.0, 1.4), v3(0.0, 18.0, 0.6));
    Camera::looking(from, to, 1500.0, WIDE, HIGH, 18.0)
}

/// The street as somebody marks it whose finger is wrong by about `finger` pixels.
fn marked(camera: &Camera, bowler: Wicket, batter: Wicket, finger: f64) -> Street {
    let mut dice = Dice::new(7);
    let mut marks = |wicket: Wicket, y: f64| {
        wicket.corners(y).map(|corner| {
            let (u, v, _) = camera.see(corner);
            [u + finger * dice.normal(), v + finger * dice.normal()]
        })
    };
    Street {
        length: camera.length,
        length_error: 0.05,
        bowler_marks: marks(bowler, 0.0),
        batter_marks: marks(batter, camera.length),
        bowler,
        batter,
        wide: WIDE,
        high: HIGH,
    }
}

#[test]
fn exact_marks_give_the_place_of_the_phone() {
    let phone = phone();
    let (found, off) = marked(&phone, Wicket::STUMPS, Wicket::STUMPS, 0.0)
        .camera()
        .unwrap();
    assert!(
        (found.place - phone.place).len() < 0.02,
        "{:?}",
        found.place
    );
    assert!((found.zoom / phone.zoom - 1.0).abs() < 0.01);
    assert!(off < 0.1);
}

#[test]
fn a_chair_and_a_brick_are_wickets_too() {
    let [chair, brick] =
        [[0.55, 0.8], [0.11, 0.22]].map(|[width, height]| Wicket { width, height });
    let phone = phone();
    let (found, _) = marked(&phone, brick, chair, 0.0).camera().unwrap();
    assert!(
        (found.place - phone.place).len() < 0.05,
        "{:?}",
        found.place
    );
}

#[test]
fn a_shaking_finger_moves_the_ball_by_a_few_centimetres_only() {
    let phone = phone();
    let street = marked(&phone, Wicket::STUMPS, Wicket::STUMPS, 1.5);
    let (found, _) = street.camera().unwrap();
    for point in [v3(0.1, 9.0, 0.5), v3(-0.1, 16.0, 0.6)] {
        let (u, v, depth) = phone.see(point);
        let (u2, v2, _) = found.see(point);
        let metres = (u - u2).hypot(v - v2) * depth / phone.zoom;
        assert!(metres < 0.06, "{metres}");
    }
}

#[test]
fn marks_that_no_camera_can_see_are_noticed() {
    let mut street = marked(&phone(), Wicket::STUMPS, Wicket::STUMPS, 0.0);
    street.batter_marks.swap(0, 3);
    let noticed = street.camera().is_none_or(|(_, off)| off > 0.006 * WIDE);
    assert!(noticed);
}

#[test]
fn the_ball_flies_in_the_part_that_is_looked_at() {
    let phone = phone();
    let part = phone.part();
    for point in [v3(0.0, 2.0, 2.2), v3(0.4, 10.0, 0.0), v3(-0.3, 18.0, 1.0)] {
        let (u, v, _) = phone.see(point);
        assert!((part.left..part.right).contains(&(u as usize)));
        assert!((part.top..part.bottom).contains(&(v as usize)));
    }
}
