use drs::math::Dice;
use drs::{Colour, Picture, Watcher};

const WIDE: usize = 320;
const HIGH: usize = 200;

struct Shot {
    light: Vec<u8>,
    colour: Vec<u8>,
}

impl Shot {
    /// A wall with stains, grain, and a white ball.
    fn new(dice: &mut Dice, moved: usize, ball: Option<(f64, f64)>) -> Self {
        let mut light = Vec::new();
        for y in 0..HIGH {
            for x in 0..WIDE {
                let stain = ((x + moved) / 23 * 37 + y / 17 * 29) % 50;
                let mut value = 80.0 + stain as f64 + 2.0 * dice.normal();
                if let Some((u, v)) = ball {
                    let near = (x as f64 + 0.5 - u).hypot(y as f64 + 0.5 - v);
                    value += (225.0 - value) * (4.5 - near).clamp(0.0, 1.0);
                }
                light.push(value as u8);
            }
        }
        let colour = vec![128; WIDE.div_ceil(2) * HIGH.div_ceil(2)];
        Self { light, colour }
    }

    fn picture(&self) -> Picture<'_> {
        Picture {
            wide: WIDE,
            high: HIGH,
            light: &self.light,
            blue: &self.colour,
            red: &self.colour,
        }
    }
}

fn watcher(dice: &mut Dice) -> Watcher {
    let ball = Colour::from_rgb([236, 236, 224]);
    let mut watcher = Watcher::cropped(WIDE, HIGH, 1920.0, ball);
    for i in 0..12 {
        watcher.look(&Shot::new(dice, 0, None).picture(), f64::from(i) / 30.0);
    }
    watcher
}

#[test]
fn a_ball_in_flight_is_seen_at_its_place() {
    let mut dice = Dice::new(5);
    let mut watcher = watcher(&mut dice);
    for i in 0..8 {
        let at = (60.0 + 22.0 * f64::from(i), 50.0 + 9.0 * f64::from(i));
        let shot = Shot::new(&mut dice, 0, Some(at));
        let spots = watcher.look(&shot.picture(), 1.0 + f64::from(i) / 30.0);
        let near = (spots.iter()).any(|spot| (spot.u - at.0).hypot(spot.v - at.1) < 1.5);
        assert!(near, "{at:?} {spots:?}");
    }
}

#[test]
fn an_empty_street_has_hardly_any_spots() {
    let mut dice = Dice::new(6);
    let mut watcher = watcher(&mut dice);
    let spots = watcher.look(&Shot::new(&mut dice, 0, None).picture(), 1.0);
    assert!(spots.len() < 4, "{spots:?}");
}

#[test]
fn a_moved_phone_is_noticed() {
    let mut dice = Dice::new(7);
    for (pixels, noticed) in [(0, 0.0), (3, 3.0), (8, 8.0)] {
        let mut watcher = watcher(&mut dice);
        watcher.marked(&Shot::new(&mut dice, 0, None).picture());
        for i in 0..30 {
            let shot = Shot::new(&mut dice, pixels, None);
            watcher.look(&shot.picture(), 1.0 + f64::from(i) / 30.0);
        }
        assert_eq!(watcher.moved_by(), noticed);
    }
}
