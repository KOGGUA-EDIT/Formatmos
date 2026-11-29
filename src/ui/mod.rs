//! Public UI surface: Material 3 palette, widget kit and spring motion.

pub mod extra;
pub mod kit;
pub mod motion;
pub mod palette;
pub mod widgets;

pub use extra::*;
pub use kit::install_style;
pub use motion::Spring;
pub use palette::{Palette, Scheme};
pub use widgets::*;

pub mod dynamic_color;
