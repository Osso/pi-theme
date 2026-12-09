//! pi's shared look for GPUI apps (pi-desktop, enpass, file-manager).
//!
//! - `assets/theme.json`: the "pi Dark" gpui-kit theme (DM Sans 20 px,
//!   Liberation Mono 18 px, neutral greys, blue primary).
//! - `assets/fonts`: DM Sans (SIL OFL 1.1, `assets/fonts/OFL.txt`); it is not
//!   installed system-wide, so apps register the bundled files.
//! - [`colors`]: the same palette as plain `0xRRGGBB` / `0xRRGGBBAA` values for
//!   code that draws outside gpui-kit's theme slots. It builds without gpui
//!   (`default-features = false`).

pub mod colors;

#[cfg(feature = "gpui")]
mod gpui_theme;
#[cfg(feature = "gpui")]
pub use gpui_theme::*;
