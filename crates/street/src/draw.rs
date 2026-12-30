//! Paints round things and lines into a picture.

use drs::camera::Camera;
use drs::math::V3;

pub type Rgb = [f32; 3];

pub struct Canvas<'a> {
    pub wide: usize,
    pub high: usize,
    pub pixels: &'a mut [Rgb],
}

/// A stick with round ends: arms, legs, bodies, bats.
#[derive(Clone, Copy, Debug)]
pub struct Stick {
    pub from: V3,
    pub to: V3,
    pub thick: [f64; 2],
    pub colour: [u8; 3],
}

fn rgb(colour: [u8; 3]) -> Rgb {
    colour.map(f32::from)
}

impl Canvas<'_> {
    /// A stick in the picture. `strength` below 1 lets the street shine through.
    fn line(&mut self, ends: [[f64; 3]; 2], strength: f32, paint: &dyn Fn(Rgb, f64) -> Rgb) {
        let [[ax, ay, ar], [bx, by, br]] = ends;
        let most = ar.max(br) + 1.0;
        let span = |a: f64, b: f64, end: usize| {
            let low = (a.min(b) - most).floor().clamp(0.0, end as f64) as usize;
            let high = (a.max(b) + most).ceil().clamp(0.0, end as f64) as usize;
            low..high
        };
        let (dx, dy) = (bx - ax, by - ay);
        let long = (dx * dx + dy * dy).max(1e-9);
        for y in span(ay, by, self.high) {
            for x in span(ax, bx, self.wide) {
                let (px, py) = (x as f64 + 0.5 - ax, y as f64 + 0.5 - ay);
                let t = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
                let away = (px - dx * t).hypot(py - dy * t);
                let radius = ar + (br - ar) * t;
                let cover = (radius - away + 0.5).clamp(0.0, 1.0) as f32 * strength;
                if cover > 0.0 {
                    let pixel = &mut self.pixels[y * self.wide + x];
                    // Which side of the middle line, for light from one side.
                    let side = (px * dy - py * dx) / long.sqrt() / radius.max(0.5);
                    let new = paint(*pixel, side);
                    for i in 0..3 {
                        pixel[i] += (new[i] - pixel[i]) * cover;
                    }
                }
            }
        }
    }

    pub fn stick(&mut self, camera: &Camera, move_by: [f64; 2], stick: &Stick) {
        let colour = rgb(stick.colour);
        let Some(ends) = ends(camera, move_by, stick.from, stick.to, stick.thick) else {
            return;
        };
        self.line(ends, 1.0, &|_, side| {
            colour.map(|c| c * (0.86 - 0.22 * side as f32))
        });
    }

    /// Where the sun does not reach the ground.
    pub fn shadow(&mut self, camera: &Camera, move_by: [f64; 2], sun: V3, stick: &Stick) {
        let down = |p: V3| {
            let mut on = p + sun * (p.z / -sun.z);
            on.z = 0.0;
            on
        };
        let (from, to) = (down(stick.from), down(stick.to));
        if let Some(mut ends) = ends(camera, move_by, from, to, stick.thick) {
            // Seen from the side, a shadow on the ground is flat.
            ends[0][2] *= 0.55;
            ends[1][2] *= 0.55;
            self.line(ends, 0.42, &|old, _| old.map(|c| c * 0.25));
        }
    }

    /// A ball at some places while the picture is taken.
    pub fn ball(&mut self, places: &[[f64; 3]], colour: [u8; 3]) {
        let Some([_, y0, radius]) = places.first().copied() else {
            return;
        };
        let n = places.len();
        let span = |i: usize, end: usize| {
            let low = places.iter().map(|p| p[i]).fold(f64::MAX, f64::min) - radius - 1.5;
            let high = places.iter().map(|p| p[i]).fold(f64::MIN, f64::max) + radius + 1.5;
            low.floor().clamp(0.0, end as f64) as usize..high.ceil().clamp(0.0, end as f64) as usize
        };
        let colour = rgb(colour);
        let _ = y0;
        for y in span(1, self.high) {
            for x in span(0, self.wide) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let (mut cover, mut light) = (0.0, 0.0);
                for [bx, by, r] in places {
                    let away = (px - bx).hypot(py - by);
                    let part = (r - away + 0.5).clamp(0.0, 1.0);
                    cover += part;
                    // Lit from above.
                    light += part * (0.86 - 0.24 * (py - by) / r.max(0.5));
                }
                if cover > 0.0 {
                    let light = (light / cover) as f32;
                    let cover = (cover / n as f64) as f32;
                    let pixel = &mut self.pixels[y * self.wide + x];
                    for i in 0..3 {
                        pixel[i] += (colour[i] * light - pixel[i]) * cover;
                    }
                }
            }
        }
    }
}

fn ends(
    camera: &Camera,
    move_by: [f64; 2],
    from: V3,
    to: V3,
    thick: [f64; 2],
) -> Option<[[f64; 3]; 2]> {
    let end = |p: V3, thick: f64| {
        let (u, v, depth) = camera.see(p);
        (depth > 0.4).then_some([u + move_by[0], v + move_by[1], camera.zoom * thick / depth])
    };
    Some([end(from, thick[0])?, end(to, thick[1])?])
}

/// The same number for the same place, from 0 to 1.
fn chance(x: i64, y: i64, salt: u64) -> f64 {
    let mut z = (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ salt.wrapping_mul(0x1656_67b1_9e37_79f9);
    z = (z ^ (z >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    ((z ^ (z >> 32)) & 0xffff_ffff) as f64 / 4_294_967_296.0
}

/// Soft spots of about size 1.
pub fn spots(x: f64, y: f64, salt: u64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (a, b) = (smooth(x - i), smooth(y - j));
    let (i, j) = (i as i64, j as i64);
    let mix = |p: f64, q: f64, t: f64| p + (q - p) * t;
    mix(
        mix(chance(i, j, salt), chance(i + 1, j, salt), a),
        mix(chance(i, j + 1, salt), chance(i + 1, j + 1, salt), a),
        b,
    )
}

/// The street without anybody in it.
pub fn street(
    camera: &Camera,
    wickets: [(f64, drs::Wicket); 2],
    wide: usize,
    high: usize,
    salt: u64,
) -> Vec<Rgb> {
    let mut pixels = vec![[0.0; 3]; wide * high];
    let [right, down, forward] = camera.axes;
    let from = camera.place;
    let (end, side) = (camera.length + 5.5, 3.6);
    let creases = [1.22, camera.length - 1.22];
    for y in 0..high {
        for x in 0..wide {
            let mut sum = [0.0f32; 3];
            for (sx, sy) in [(0.25, 0.25), (0.75, 0.75)] {
                let a = (x as f64 + sx - camera.middle[0]) / camera.zoom;
                let b = (y as f64 + sy - camera.middle[1]) / camera.zoom;
                let ray = right * a + down * b + forward;
                let to = |gap: f64, speed: f64| if gap * speed > 0.0 { gap / speed } else { 1e9 };
                let ground = to(-from.z, ray.z);
                let wall = to(end - from.y, ray.y);
                let left = to(ray.x.signum() * side - from.x, ray.x);
                let far = ground.min(wall).min(left);
                let at = from + ray * far;
                let colour = if far == ground {
                    let rough = spots(at.x * 9.0, at.y * 9.0, salt) * 14.0
                        + spots(at.x * 45.0, at.y * 45.0, salt + 1) * 16.0
                        + spots(at.x * 0.9, at.y * 0.7, salt + 2) * 22.0;
                    let line = creases.iter().any(|c| (at.y - c).abs() < 0.03) && at.x.abs() < 1.3;
                    if line {
                        [205.0, 205.0, 198.0]
                    } else {
                        let g = 92.0 + rough;
                        [g + 6.0, g + 2.0, g - 6.0]
                    }
                } else if at.z > 4.2 {
                    [168.0, 190.0, 214.0]
                } else {
                    let along = if far == wall { at.x } else { at.y };
                    // Bricks at the end of the street, plaster and doors along its sides.
                    let row = (at.z / 0.09).floor();
                    let seam = (at.z / 0.09).fract() < 0.14
                        || ((along / 0.24) + 0.5 * (row % 2.0)).rem_euclid(1.0) < 0.05;
                    let old = spots(along * 1.3, at.z * 1.3, salt + 3) * 26.0
                        + spots(along * 21.0, at.z * 21.0, salt + 4) * 12.0;
                    if far == wall {
                        if seam {
                            [150.0, 140.0, 128.0]
                        } else {
                            [150.0 + old, 92.0 + old, 74.0 + old]
                        }
                    } else if along.rem_euclid(6.0) < 1.1 && at.z < 2.1 {
                        [52.0 + old, 84.0 + old, 78.0 + old]
                    } else {
                        [172.0 + old, 164.0 + old, 146.0 + old]
                    }
                };
                for i in 0..3 {
                    sum[i] += colour[i] as f32 / 2.0;
                }
            }
            pixels[y * wide + x] = sum;
        }
    }
    let mut canvas = Canvas {
        wide,
        high,
        pixels: &mut pixels,
    };
    for (y, wicket) in wickets.into_iter().rev() {
        for i in [-1.0, 0.0, 1.0] {
            let x = i * (wicket.width / 2.0 - 0.019);
            let foot = drs::math::v3(x, y, 0.0);
            let top = drs::math::v3(x, y, wicket.height - 0.019);
            canvas.stick(
                camera,
                [0.0; 2],
                &Stick {
                    from: foot,
                    to: top,
                    thick: [0.019; 2],
                    colour: [222, 186, 120],
                },
            );
        }
    }
    pixels
}
