//! pi's shared look for GPUI apps (pi-desktop, enpass, file-manager).
//!
//! - `assets/theme.json`: the "pi Dark" gpui-kit theme (DM Sans 20 px,
//!   Liberation Mono 18 px, neutral greys, blue primary).
//! - `assets/fonts`: DM Sans (SIL OFL 1.1, `assets/fonts/OFL.txt`); it is not
//!   installed system-wide, so apps register the bundled files.
//! - [`colors`]: the same palette as plain `0xRRGGBB` / `0xRRGGBBAA` values for
//!   code that draws outside gpui-kit's theme slots. It builds without gpui
//!   (`default-features = false`).
//! - [`noctalia`]: the Noctalia shell's accent colour, which [`init`] uses in
//!   place of pi Dark's blue and follows as it changes.

pub mod colors;
pub mod noctalia;

pub const FONT_FAMILY: &str = "DM Sans";
pub const MONO_FONT_FAMILY: &str = "Liberation Mono";
/// Base text sizes of pi Dark. One rem equals the base text size.
pub const FONT_SIZE: f32 = 20.;
pub const MONO_FONT_SIZE: f32 = 18.;

/// DM Sans faces for clients with their own font registration API.
#[cfg(feature = "fonts")]
pub const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/DMSans-Regular.ttf"),
    include_bytes!("../assets/fonts/DMSans-Medium.ttf"),
    include_bytes!("../assets/fonts/DMSans-SemiBold.ttf"),
    include_bytes!("../assets/fonts/DMSans-Bold.ttf"),
    include_bytes!("../assets/fonts/DMSans-Italic.ttf"),
];

#[cfg(feature = "gpui")]
mod gpui_theme;
#[cfg(feature = "gpui")]
pub use gpui_theme::*;
