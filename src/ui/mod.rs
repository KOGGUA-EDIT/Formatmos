//! Public UI surface: Material 3 palette, widget kit, shell and spring motion.

pub mod dynamic_color;
pub mod extra;
pub mod kit;
pub mod m3_shell;
pub mod motion;
pub mod palette;
pub mod widgets;

pub use extra::*;
pub use kit::install_style;
pub use m3_shell::*;
pub use motion::{Spring, SpringSpec, WindowClass, spring, spring_reset};
pub use palette::{Palette, Scheme};
pub use widgets::*;
