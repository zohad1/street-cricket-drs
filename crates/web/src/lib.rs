//! The engine for a web page. Questions and answers are JSON, pictures are plain pixels.

use drs::watch::Part;
use drs::{Colour, Kind, Moment, Picture, Report, Said, Spot, Street, Verdict, Watcher};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::cell::RefCell;
use street::{Bowled, Film, Look, Plan, Truth};

type Failed = Box<dyn std::error::Error>;

#[derive(Default)]
struct Engine {
    eye: Option<Eye>,
    film: Option<Film>,
}

/// Looks at a part of each picture.
struct Eye {
    watcher: Watcher,
    part: Part,
    light: Vec<u8>,
    blue: Vec<u8>,
    red: Vec<u8>,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Ball {
    Tennis,
    #[default]
    Taped,
    Cricket,
}

impl From<Ball> for Kind {
    fn from(ball: Ball) -> Self {
        match ball {
            Ball::Tennis => Kind::TENNIS,
            Ball::Taped => Kind::TAPED,
            Ball::Cricket => Kind::CRICKET,
        }
    }
}

#[derive(Deserialize)]
struct Watch {
    part: Part,
    /// The long side of the whole picture.
    long: f64,
    ball: [u8; 3],
}

#[derive(Deserialize)]
struct Judge {
    street: Street,
    ball: Ball,
    #[serde(default)]
    moments: Vec<Moment>,
    /// The ball, marked by hand. Then the moments do not count.
    #[serde(default)]
    marks: Vec<Spot>,
    met: Option<f64>,
    said: Said,
}

#[derive(Deserialize)]
struct Decide {
    report: Report,
    said: Said,
}

#[derive(Deserialize)]
struct Bowl {
    seed: u64,
    /// Nothing for a ball that nobody knows before.
    bowled: Option<Bowled>,
    #[serde(default)]
    look: Look,
}

#[derive(Serialize)]
struct Judged {
    report: Report,
    verdict: Verdict,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Filmed {
    count: usize,
    release: f64,
    met: f64,
    street: Street,
    truth: Truth,
    bowled: Bowled,
    left_handed: bool,
    /// The colour of the ball.
    ball: [u8; 3],
}

fn read<T: DeserializeOwned>(ask: Value) -> Result<T, Failed> {
    Ok(serde_json::from_value(ask)?)
}

impl Engine {
    fn answer(&mut self, name: &str, ask: Value) -> Result<Value, Failed> {
        match name {
            "camera" => {
                let street: Street = read(ask)?;
                let Some((camera, off)) = street.camera() else {
                    return Ok(Value::Null);
                };
                let see = |corners: [drs::math::V3; 4]| {
                    corners.map(|corner| {
                        let (u, v, _) = camera.see(corner);
                        [u, v]
                    })
                };
                Ok(json!({
                    "place": [camera.place.x, camera.place.y, camera.place.z],
                    "length": camera.length,
                    "zoom": camera.zoom / street.long_side(),
                    "off": off,
                    "part": camera.part(),
                    "bowler": see(street.bowler.corners(0.0)),
                    "batter": see(street.batter.corners(camera.length)),
                }))
            }
            "watch" => {
                let Watch { part, long, ball } = read(ask)?;
                let (wide, high) = (part.right - part.left, part.bottom - part.top);
                if wide < 32 || high < 32 {
                    return Err("The part is too small.".into());
                }
                let half = wide.div_ceil(2) * high.div_ceil(2);
                self.eye = Some(Eye {
                    watcher: Watcher::cropped(wide, high, long, Colour::from_rgb(ball)),
                    part,
                    light: vec![0; wide * high],
                    blue: vec![128; half],
                    red: vec![128; half],
                });
                Ok(Value::Null)
            }
            "judge" => {
                let ask: Judge = read(ask)?;
                let kind = Kind::from(ask.ball);
                let judged = ask.street.camera().and_then(|(camera, _)| {
                    let track = if ask.marks.is_empty() {
                        drs::find(&camera, &kind, &ask.moments)
                    } else {
                        drs::through(&camera, &kind, &ask.marks)
                    }?;
                    drs::judge(&ask.street, &camera, &kind, &track, ask.met)
                });
                let judged = judged.map(|report| Judged {
                    verdict: drs::decide(&report, &ask.said),
                    report,
                });
                Ok(serde_json::to_value(judged)?)
            }
            "decide" => {
                let Decide { report, said } = read(ask)?;
                Ok(serde_json::to_value(drs::decide(&report, &said))?)
            }
            "bowl" => {
                let Bowl { seed, bowled, look } = read(ask)?;
                let look = Look { seed, ..look };
                let filmed = self.bowl(bowled, look);
                Ok(serde_json::to_value(filmed)?)
            }
            _ => Err(format!("There is no question {name:?}.").into()),
        }
    }

    fn bowl(&mut self, bowled: Option<Bowled>, look: Look) -> Option<Filmed> {
        let mut dice = drs::math::Dice::new(look.seed);
        let (wide, high) = (look.wide as f64, look.high as f64);
        let (mut plan, mut thrown) = Plan::random(&mut dice, Kind::TAPED, wide, high);
        if let Some(bowled) = bowled {
            // The same street and phone, another ball.
            plan = Plan::new(&bowled, Kind::TAPED, plan.camera, plan.batter)?;
            thrown = bowled;
        }
        let street = plan.marked(&mut dice, 1.2 * wide / 1920.0, 0.02 * plan.camera.length);
        let film = Film::new(plan, look);
        let filmed = Filmed {
            count: film.count(),
            release: film.plan.release,
            met: film.plan.met,
            street,
            truth: film.plan.truth,
            bowled: thrown,
            left_handed: film.look.left_handed,
            ball: film.look.ball,
        };
        self.film = Some(film);
        Some(filmed)
    }
}

impl Eye {
    /// Brightness and colour of pixels that are red, green, blue and nothing.
    fn take(&mut self, pixels: &[u8]) {
        let wide = self.part.right - self.part.left;
        for (light, p) in self.light.iter_mut().zip(pixels.as_chunks::<4>().0) {
            let sum = 77 * p[0] as u32 + 150 * p[1] as u32 + 29 * p[2] as u32;
            *light = (sum >> 8) as u8;
        }
        let rows = pixels.chunks(wide * 8);
        let half = wide.div_ceil(2);
        let planes = (self.blue.chunks_mut(half)).zip(self.red.chunks_mut(half));
        for (two, (blue, red)) in rows.zip(planes) {
            let (one, other) = two.split_at(wide * 4);
            let other = if other.is_empty() { one } else { other };
            let cells = one.chunks(8).zip(other.chunks(8));
            for ((a, b), (blue, red)) in cells.zip(blue.iter_mut().zip(red)) {
                let last = a.len() - 4;
                let sum =
                    |i: usize| a[i] as i32 + a[last + i] as i32 + b[i] as i32 + b[last + i] as i32;
                let (r, g, b) = (sum(0), sum(1), sum(2));
                *blue = (128 + ((-43 * r - 85 * g + 128 * b) >> 10)).clamp(0, 255) as u8;
                *red = (128 + ((128 * r - 107 * g - 21 * b) >> 10)).clamp(0, 255) as u8;
            }
        }
    }

    /// Compares all that comes later with this picture, to notice that the phone was moved.
    fn mark(&mut self, pixels: &[u8]) {
        self.take(pixels);
        let picture = picture(&self.part, &self.light, &self.blue, &self.red);
        self.watcher.marked(&picture);
    }

    fn look(&mut self, pixels: &[u8], time: f64) -> Value {
        self.take(pixels);
        let picture = picture(&self.part, &self.light, &self.blue, &self.red);
        let mut spots = self.watcher.look(&picture, time);
        for spot in &mut spots {
            spot.u += self.part.left as f64;
            spot.v += self.part.top as f64;
        }
        json!({ "spots": spots, "moved": self.watcher.moved_by() })
    }
}

fn picture<'a>(part: &Part, light: &'a [u8], blue: &'a [u8], red: &'a [u8]) -> Picture<'a> {
    Picture {
        wide: part.right - part.left,
        high: part.bottom - part.top,
        light,
        blue,
        red,
    }
}

/// One picture of the made-up street, as red, green, blue and full.
fn pixels(film: &Film, i: usize) -> (f64, Vec<u8>) {
    let shot = film.shot(i);
    let half = shot.wide.div_ceil(2);
    let mut out = Vec::with_capacity(shot.wide * shot.high * 4);
    for (y, line) in shot.light.chunks(shot.wide).enumerate() {
        for (x, light) in line.iter().enumerate() {
            let at = y / 2 * half + x / 2;
            let light = *light as f32;
            let (b, r) = (shot.blue[at] as f32 - 128.0, shot.red[at] as f32 - 128.0);
            let green = light - 0.344 * b - 0.714 * r;
            out.extend([
                (light + 1.402 * r) as u8,
                green as u8,
                (light + 1.772 * b) as u8,
                255,
            ]);
        }
    }
    (shot.time, out)
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::default();
}

const DONE: u8 = 0;
const ERROR: u8 = 1;

/// Four bytes for the length, one for whether it went well, and the answer.
fn give(kind: u8, bytes: &[u8]) -> *mut u8 {
    let mut all = Vec::with_capacity(bytes.len() + 5);
    all.extend((bytes.len() as u32).to_le_bytes());
    all.push(kind);
    all.extend(bytes);
    Box::into_raw(all.into_boxed_slice()).cast()
}

/// Room for a question or a picture of the page.
#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; len].into_boxed_slice()).cast()
}

/// Gives room back.
///
/// # Safety
/// `at` and `len` have to be from [`room`] or from an answer, and may be given back only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn give_back(at: *mut u8, len: usize) {
    // SAFETY: the page gives back what it got, as said above.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)) });
}

/// Answers a question that lies in a room, and gives the room back.
///
/// # Safety
/// `at` and `len` have to be from [`room`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn answer(at: *mut u8, len: usize) -> *mut u8 {
    // SAFETY: as said above.
    let ask = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)) };
    let mut ask: Value = serde_json::from_slice(&ask).unwrap_or_default();
    let name = ask["name"].as_str().unwrap_or_default().to_owned();
    let ask = ask["ask"].take();
    match ENGINE.with_borrow_mut(|engine| engine.answer(&name, ask)) {
        Ok(value) => give(DONE, value.to_string().as_bytes()),
        Err(error) => give(ERROR, error.to_string().as_bytes()),
    }
}

/// Looks at a picture that lies in a room. The room stays, for the next picture.
///
/// # Safety
/// `at` and `len` have to be from [`room`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn look(at: *const u8, len: usize, time: f64) -> *mut u8 {
    // SAFETY: as said above.
    let pixels = unsafe { std::slice::from_raw_parts(at, len) };
    ENGINE.with_borrow_mut(|engine| match &mut engine.eye {
        Some(eye) if len == eye.light.len() * 4 => {
            give(DONE, eye.look(pixels, time).to_string().as_bytes())
        }
        _ => give(ERROR, b"The picture has another size."),
    })
}

/// Like [`look`], for the picture in which the wickets were marked.
///
/// # Safety
/// `at` and `len` have to be from [`room`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mark(at: *const u8, len: usize) -> *mut u8 {
    // SAFETY: as said above.
    let pixels = unsafe { std::slice::from_raw_parts(at, len) };
    ENGINE.with_borrow_mut(|engine| match &mut engine.eye {
        Some(eye) if len == eye.light.len() * 4 => {
            eye.mark(pixels);
            give(DONE, b"null")
        }
        _ => give(ERROR, b"The picture has another size."),
    })
}

/// A picture of the made-up street: eight bytes for its time, and then its pixels.
#[unsafe(no_mangle)]
pub extern "C" fn shot(i: usize) -> *mut u8 {
    ENGINE.with_borrow(|engine| match &engine.film {
        Some(film) if i < film.count() => {
            let (time, pixels) = pixels(film, i);
            let mut all = time.to_le_bytes().to_vec();
            all.extend(pixels);
            give(DONE, &all)
        }
        _ => give(ERROR, b"There is no such picture."),
    })
}
