//! Registering the bundled fonts and themes and selecting one.

use std::borrow::Cow;

use anyhow::{Context as _, Result};
use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};

/// The gpui-kit theme set (`assets/theme.json`).
pub const THEME_JSON: &str = include_str!("../assets/theme.json");
/// The dark theme's name in [`THEME_JSON`].
pub const DARK: &str = "pi Dark";
pub const FONT_FAMILY: &str = "DM Sans";
pub const MONO_FONT_FAMILY: &str = "Liberation Mono";
/// Base text sizes of [`DARK`]; the rem size follows `font_size`.
pub const FONT_SIZE: f32 = 20.;
pub const MONO_FONT_SIZE: f32 = 18.;

const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/DMSans-Regular.ttf"),
    include_bytes!("../assets/fonts/DMSans-Medium.ttf"),
    include_bytes!("../assets/fonts/DMSans-SemiBold.ttf"),
    include_bytes!("../assets/fonts/DMSans-Bold.ttf"),
    include_bytes!("../assets/fonts/DMSans-Italic.ttf"),
];

/// Register the bundled DM Sans with the text system.
pub fn register_fonts(cx: &mut App) -> Result<()> {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
        .context("load the bundled DM Sans")
}

/// Register the fonts and themes, and switch to [`DARK`]. Call after
/// `gpui_kit::init`.
pub fn init(cx: &mut App) -> Result<()> {
    register_fonts(cx)?;
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(THEME_JSON)
        .context("parse pi-theme's theme.json")?;
    select(DARK, cx)
}

/// Switch to the registered theme `name`.
///
/// `Theme::change` loads whichever theme is installed for the mode, so the
/// registry entry is installed as that mode's theme first.
pub fn select(name: &str, cx: &mut App) -> Result<()> {
    let theme = ThemeRegistry::global(cx)
        .themes()
        .get(name)
        .cloned()
        .with_context(|| format!("no registered theme named {name:?}"))?;
    let mode = theme.mode;
    match mode {
        ThemeMode::Light => Theme::global_mut(cx).light_theme = theme,
        ThemeMode::Dark => Theme::global_mut(cx).dark_theme = theme,
    }
    Theme::change(mode, None, cx);
    Ok(())
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::ActiveTheme as _;

    #[gpui_kit::test]
    fn init_selects_pi_dark_in_dm_sans(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            super::init(cx).unwrap();
            let theme = cx.theme();
            assert_eq!(theme.font_family.as_ref(), super::FONT_FAMILY);
            assert_eq!(theme.mono_font_family.as_ref(), super::MONO_FONT_FAMILY);
            assert_eq!(f32::from(theme.font_size), super::FONT_SIZE);
            assert_eq!(
                theme.background,
                gpui_kit::rgb(crate::colors::BACKGROUND).into()
            );
            assert_eq!(theme.primary, gpui_kit::rgb(crate::colors::PRIMARY).into());
        });
    }

    #[gpui_kit::test]
    fn selecting_an_unknown_theme_is_an_error(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            super::init(cx).unwrap();
            assert!(super::select("pi Neon", cx).is_err());
        });
    }
}
