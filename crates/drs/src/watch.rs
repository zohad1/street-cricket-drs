//! Finds everything in a picture that could be the ball.
//!
//! The phone stands still, so what is not as it was is worth a look. Small round things are
//! candidates. Which of them is the ball is decided later, by how they move.

use crate::dots::Dots;
use crate::steady::Edges;
use serde::{Deserialize, Serialize};

/// One picture: brightness for each pixel, and two colour planes of half the size.
pub struct Picture<'a> {
    pub wide: usize,
    pub high: usize,
    pub light: &'a [u8],
    pub blue: &'a [u8],
    pub red: &'a [u8],
}

impl Picture<'_> {
    pub fn half(&self) -> (usize, usize) {
        (self.wide.div_ceil(2), self.high.div_ceil(2))
    }
}

/// After so many pictures the street is known.
const LEARNED: usize = 30;

/// Something small that was not there before.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Spot {
    pub time: f64,
    pub u: f64,
    pub v: f64,
    pub radius: f64,
    /// From 0 to 1: how much it has the colour of the ball.
    pub alike: f64,
}

/// Brightness and the two colours of the ball.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Colour {
    pub light: u8,
    pub blue: u8,
    pub red: u8,
}

impl Colour {
    pub fn from_rgb(rgb: [u8; 3]) -> Self {
        let [r, g, b] = rgb.map(f64::from);
        Self {
            light: (0.299 * r + 0.587 * g + 0.114 * b) as u8,
            blue: (128.0 - 0.169 * r - 0.331 * g + 0.5 * b) as u8,
            red: (128.0 + 0.5 * r - 0.419 * g - 0.081 * b) as u8,
        }
    }

    pub fn is_plain(&self) -> bool {
        self.blue.abs_diff(128).max(self.red.abs_diff(128)) < 14
    }
}

/// The part of the picture where a ball can be.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Part {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

pub struct Watcher {
    wide: usize,
    high: usize,
    /// How large the pictures are, as a part of one that is 1920 wide.
    scale: f64,
    /// How the street looked when it was marked, and how many pixels it has moved since then.
    edges: Edges,
    moved_by: f64,
    /// The street without anybody moving in it.
    light: Vec<u8>,
    blue: Vec<u8>,
    red: Vec<u8>,
    seen: usize,
    ball: Colour,
    part: Part,
    /// Which pixels of this part are not as they were.
    moved: Vec<bool>,
    dots: Dots,
    runs: Vec<Run>,
    blobs: Vec<Blob>,
}

#[derive(Clone, Copy)]
struct Run {
    left: u32,
    right: u32,
    blob: u32,
}

#[derive(Clone, Copy, Default)]
struct Blob {
    /// Another blob that it grew together with.
    joined: u32,
    pixels: f64,
    weight: f64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
    left: u32,
    right: u32,
    top: u32,
    bottom: u32,
    alike: f64,
}

const MOST_SPOTS: usize = 40;

impl Watcher {
    pub fn new(wide: usize, high: usize, ball: Colour, part: Option<Part>) -> Self {
        let all = Part {
            left: 0,
            top: 0,
            right: wide,
            bottom: high,
        };
        let half = wide.div_ceil(2) * high.div_ceil(2);
        Self {
            wide,
            high,
            scale: wide.max(high) as f64 / 1920.0,
            edges: Edges::default(),
            moved_by: 0.0,
            light: vec![0; wide * high],
            blue: vec![128; half],
            red: vec![128; half],
            seen: 0,
            ball,
            part: part.unwrap_or(all),
            moved: Vec::new(),
            dots: Dots::default(),
            runs: Vec::new(),
            blobs: Vec::new(),
        }
    }

    /// For pictures that are only a part of what the camera sees. `long` is the long side of all.
    pub fn cropped(wide: usize, high: usize, long: f64, ball: Colour) -> Self {
        let mut watcher = Self::new(wide, high, ball, None);
        watcher.scale = long / 1920.0;
        watcher
    }

    /// The picture in which the wickets were marked. Without it, the phone is only compared with
    /// the first pictures.
    pub fn marked(&mut self, picture: &Picture) {
        self.edges = Edges::new(picture.light, self.wide, self.high);
    }

    /// How many pixels the phone was moved since then.
    pub fn moved_by(&self) -> f64 {
        self.moved_by
    }

    /// The sun behind a cloud, or a camera that changes its exposure: the same for all pixels.
    fn brighter(&self, picture: &Picture) -> (i32, i32) {
        let mut counts = [0u32; 511];
        let mut all = 0;
        for y in (0..self.high).step_by(16) {
            for x in (3..self.wide).step_by(16) {
                let i = y * self.wide + x;
                counts[(255 + picture.light[i] as i32 - self.light[i] as i32) as usize] += 1;
                all += 1;
            }
        }
        let at = |part: f64| {
            let mut sum = 0;
            let count = |c: &u32| {
                sum += c;
                sum as f64 >= part * all as f64
            };
            counts.iter().position(count).unwrap_or(255) as i32 - 255
        };
        let (shift, spread) = (at(0.5), at(0.8) - at(0.2));
        (shift, spread)
    }

    /// All that could be the ball in this picture. The street is learned on the way.
    pub fn look(&mut self, picture: &Picture, time: f64) -> Vec<Spot> {
        assert!(picture.light.len() >= self.wide * self.high);
        if self.seen == 0 {
            let copy = |to: &mut [u8], from: &[u8]| to.copy_from_slice(&from[..to.len()]);
            copy(&mut self.light, picture.light);
            copy(&mut self.blue, picture.blue);
            copy(&mut self.red, picture.red);
        }
        self.seen += 1;
        let (shift, spread) = self.brighter(picture);
        if self.seen == LEARNED && !self.edges.are_known() {
            self.edges = Edges::new(&self.light, self.wide, self.high);
        } else if self.seen > LEARNED && self.seen.is_multiple_of(5) {
            self.moved_by = self.edges.moved(picture);
        }
        // `spread` is 1.7 times the usual noise.
        let limit = (spread as f64 * 2.7).clamp(11.0, 40.0) as i32;
        let mut found: Vec<(f64, Spot)> = Vec::new();
        self.dots.fill(picture, &self.ball, self.part);
        self.find(picture, time, shift, limit, false, &mut found);
        self.find(picture, time, shift, limit, true, &mut found);
        let scale = self.scale;
        self.dots.find(
            picture,
            &self.ball,
            &self.moved,
            time,
            limit,
            scale,
            &mut found,
        );
        // The clearest first. What is found twice counts once.
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut best: Vec<Spot> = Vec::with_capacity(MOST_SPOTS);
        for (_, spot) in found {
            let same = |one: &Spot| (one.u - spot.u).hypot(one.v - spot.v) < 1.5 * scale;
            if best.len() < MOST_SPOTS && !best.iter().any(same) {
                best.push(spot);
            }
        }
        self.forget_slowly(picture);
        best
    }

    /// Each pixel goes one step to what is there now. What stays becomes part of the street.
    fn forget_slowly(&mut self, picture: &Picture) {
        let step = |street: &mut [u8], now: &[u8]| {
            for (old, new) in street.iter_mut().zip(now) {
                *old = *old + (*new > *old) as u8 - (*new < *old) as u8;
            }
        };
        // Quickly at first, then every fourth picture.
        if self.seen < LEARNED || self.seen.is_multiple_of(4) {
            step(&mut self.light, picture.light);
            step(&mut self.blue, picture.blue);
            step(&mut self.red, picture.red);
        }
    }

    fn find(
        &mut self,
        picture: &Picture,
        time: f64,
        shift: i32,
        limit: i32,
        by_colour: bool,
        spots: &mut Vec<(f64, Spot)>,
    ) {
        let half = self.wide.div_ceil(2);
        let ball = self.ball;
        let plain = ball.is_plain();
        self.runs.clear();
        self.blobs.clear();
        let mut above = 0..0;
        let Part {
            left,
            top,
            right,
            bottom,
        } = self.part;
        if !by_colour {
            self.moved.clear();
        }
        let mut weights = vec![0u8; right - left];
        let mut alikes = vec![0u8; right - left];
        for y in top..bottom {
            let row = y * self.wide;
            let (now, was) = (
                &picture.light[row + left..row + right],
                &self.light[row + left..row + right],
            );
            // Without a branch, so that the computer can take many pixels at once.
            for ((weight, now), was) in weights.iter_mut().zip(now).zip(was) {
                let change = (*now as i32 - *was as i32 - shift).abs();
                *weight = if change > limit { change as u8 } else { 0 };
            }
            let row = y / 2 * half;
            for x in left..right {
                let i = row + x / 2;
                let (blue, red) = (picture.blue[i] as i32, picture.red[i] as i32);
                let other = (blue - self.blue[i] as i32).abs() + (red - self.red[i] as i32).abs();
                let weight = &mut weights[x - left];
                if other > 18 {
                    *weight = (*weight).max((2 * other).min(255) as u8);
                }
                if *weight == 0 {
                    continue;
                }
                let far = (blue - ball.blue as i32).abs() + (red - ball.red as i32).abs();
                let light = now[x - left] as i32;
                let alike = if plain {
                    let brighter = light - (was[x - left] as i32 + shift);
                    far < 16 && (brighter > limit) == (ball.light > 90)
                } else {
                    far < 26 && (light - ball.light as i32).abs() < 90
                };
                alikes[x - left] = alike as u8;
                if by_colour && !alike {
                    *weight = 0;
                }
            }
            if !by_colour {
                self.moved.extend(weights.iter().map(|weight| *weight > 0));
            }
            // Pixels side by side are a run. A run that touches one of the row above is the same
            // blob.
            let first = self.runs.len();
            let mut x = 0;
            let mut over = above.start;
            while x < weights.len() {
                if weights[x] == 0 {
                    x += 1;
                    continue;
                }
                let from = x;
                let mut blob = Blob::default();
                while x < weights.len() && weights[x] > 0 {
                    // A bright side of the ball is not more of a ball than its dark side.
                    let w = (weights[x] as f64).min(1.5 * limit as f64);
                    let px = (x + left) as f64;
                    blob.pixels += 1.0;
                    blob.weight += w;
                    blob.x += w * px;
                    blob.xx += w * px * px;
                    blob.alike += alikes[x] as f64;
                    x += 1;
                }
                let (w, py) = (blob.weight, y as f64);
                blob.y = w * py;
                blob.yy = w * py * py;
                blob.xy = blob.x * py;
                (blob.left, blob.right) = ((from + left) as u32, (x + left) as u32);
                (blob.top, blob.bottom) = (y as u32, y as u32 + 1);
                let mut mine = None;
                while over < above.end && self.runs[over].right < blob.left {
                    over += 1;
                }
                let mut at = over;
                while at < above.end && self.runs[at].left <= blob.right {
                    let other = self.root(self.runs[at].blob);
                    mine = Some(match mine {
                        None => other,
                        Some(first) => self.join(first, other),
                    });
                    at += 1;
                }
                let blob_at = match mine {
                    Some(old) => {
                        self.add(old, &blob);
                        old
                    }
                    None => {
                        blob.joined = self.blobs.len() as u32;
                        self.blobs.push(blob);
                        blob.joined
                    }
                };
                self.runs.push(Run {
                    left: blob.left,
                    right: blob.right,
                    blob: blob_at,
                });
            }
            above = first..self.runs.len();
        }
        for (i, blob) in self.blobs.iter().enumerate() {
            if blob.joined as usize == i {
                let found = spot(blob, time, limit, by_colour, self.scale);
                // An edge of an arm is no dot.
                spots.extend(found.and_then(|(clear, spot)| {
                    let strong = self.dots.strength(spot.u, spot.v, spot.radius.min(9.0));
                    let strong = strong / limit as f64;
                    (strong > 0.45).then_some((clear + strong.min(3.0), spot))
                }));
            }
        }
    }

    fn root(&self, mut i: u32) -> u32 {
        while self.blobs[i as usize].joined != i {
            i = self.blobs[i as usize].joined;
        }
        i
    }

    fn join(&mut self, a: u32, b: u32) -> u32 {
        if a != b {
            let other = self.blobs[b as usize];
            self.add(a, &other);
            self.blobs[b as usize].joined = a;
        }
        a
    }

    fn add(&mut self, to: u32, more: &Blob) {
        let blob = &mut self.blobs[to as usize];
        blob.pixels += more.pixels;
        blob.weight += more.weight;
        blob.x += more.x;
        blob.y += more.y;
        blob.xx += more.xx;
        blob.yy += more.yy;
        blob.xy += more.xy;
        blob.alike += more.alike;
        blob.left = blob.left.min(more.left);
        blob.right = blob.right.max(more.right);
        blob.top = blob.top.min(more.top);
        blob.bottom = blob.bottom.max(more.bottom);
    }
}

/// Small, whole and round, or a short line if it moved while the picture was taken.
fn spot(blob: &Blob, time: f64, limit: i32, by_colour: bool, scale: f64) -> Option<(f64, Spot)> {
    let largest = 44.0 * scale;
    let (across, down) = (
        (blob.right - blob.left) as f64,
        (blob.bottom - blob.top) as f64,
    );
    if blob.pixels < (6.0 * scale * scale).max(4.0) || across.max(down) > 2.5 * largest {
        return None;
    }
    let (x, y) = (blob.x / blob.weight, blob.y / blob.weight);
    // One pixel is a square and no point: it has a twelfth of its own.
    let xx = blob.xx / blob.weight - x * x + 1.0 / 12.0;
    let yy = blob.yy / blob.weight - y * y + 1.0 / 12.0;
    let xy = blob.xy / blob.weight - x * y;
    let half = (xx + yy) / 2.0;
    let wide_part = ((xx - yy) / 2.0).hypot(xy);
    let (long, short) = (
        (half + wide_part).sqrt(),
        (half - wide_part).max(0.01).sqrt(),
    );
    // A full circle has a spread of half its radius.
    let radius = 2.0 * short;
    if long > 4.0 * short + 1.0 || radius > largest {
        return None;
    }
    let oval = std::f64::consts::PI * 4.0 * long * short;
    let full = blob.pixels / oval;
    if !(0.45..1.7).contains(&full) {
        return None;
    }
    // The same thing found by its colour is better, because its edge is cleaner.
    let alike = if by_colour {
        1.0
    } else {
        0.9 * blob.alike / blob.pixels
    };
    let strong = blob.weight / blob.pixels / limit as f64;
    let clear =
        strong.min(4.0) + blob.pixels.min(12.0) / 6.0 - 1.5 * (1.0 - full).abs() + 1.5 * alike;
    let spot = Spot {
        time,
        u: x + 0.5,
        v: y + 0.5,
        radius,
        alike,
    };
    Some((clear, spot))
}
