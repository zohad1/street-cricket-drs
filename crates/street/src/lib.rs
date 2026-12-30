//! A made-up street, in which every ball is known exactly.
//!
//! It draws what a phone behind the bowler would film: people that move, their shadows, a smeared
//! ball, noise, wind at the phone, and the damage that a film file does to a picture.

mod draw;
mod film;
mod people;
mod plan;

pub use film::{Film, Shot};
pub use plan::{Bowled, Look, Plan, Truth};
