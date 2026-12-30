//! Leg before wicket with one phone.
//!
//! 1. `camera`: where the phone is, from the corners of the two wickets.
//! 2. `watch`: everything small that moves in a picture.
//! 3. `search`: which of it flies like a bowled ball.
//! 4. `verdict`: where that ball would have gone, how sure that is, and what the Laws say.

pub mod camera;
mod dots;
pub mod fit;
pub mod flight;
pub mod math;
pub mod search;
mod steady;
pub mod verdict;
pub mod watch;

pub use camera::{Camera, Street, Wicket};
pub use flight::Kind;
pub use search::{Moment, find, through};
pub use verdict::{Answer, Report, Said, Verdict, decide, judge};
pub use watch::{Colour, Picture, Spot, Watcher};
