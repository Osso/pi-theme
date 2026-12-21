//! Registering the bundled fonts and themes and selecting one.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use anyhow::{Context as _, Result};
use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode, ThemeRegistry};
use serde_json::Value;

use crate::colors::{PRIMARY, PRIMARY_ACTIVE, PRIMARY_HOVER};
use crate::noctalia::{self, Accent};

/// How often [`follow_accent`] looks for a new Noctalia accent.
const ACCENT_POLL: Duration = Duration::from_secs(1);

/// The gpui-kit theme set (`assets/theme.json`).
pub const THEME_JSON: &str = include_str!("../assets/theme.json");
/// The dark theme's name in [`THEME_JSON`].
pub const DARK: &str = "pi Dark";

/// Register the bundled DM Sans with the text system.
pub fn register_fonts(cx: &mut App) -> Result<()> {
    cx.text_system()
        .add_fonts(
            crate::FONTS
                .iter()
                .map(|font| Cow::Borrowed(*font))
                .collect(),
        )
        .context("load the bundled DM Sans")
}

/// Register the fonts and themes, and switch to [`DARK`] in Noctalia's accent,
/// following it as it changes. Call after `gpui_kit::init`.
pub fn init(cx: &mut App) -> Result<()> {
    register_fonts(cx)?;
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(THEME_JSON)
        .context("parse pi-theme's theme.json")?;
    follow_accent(noctalia::colors_path(), cx, |accent| {
        let mut set = theme_set();
        if let Some(accent) = accent {
            apply_accent(&mut set["themes"][0], accent);
        }
        set
    })
}

/// [`THEME_JSON`] as JSON, to change before [`install`]ing it.
pub fn theme_set() -> Value {
    serde_json::from_str(THEME_JSON).expect("pi-theme's theme.json is JSON")
}

/// Puts `accent` in place of pi Dark's primary blues in `theme` (one theme of a
/// set), keeping their alpha, and its foreground on them.
pub fn apply_accent(theme: &mut Value, accent: Accent) {
    replace_colors(
        theme,
        &[
            (PRIMARY, accent.color),
            (PRIMARY_HOVER, mix(accent.color, 0xffffff, 0.1)),
            (PRIMARY_ACTIVE, mix(accent.color, 0x000000, 0.1)),
        ],
    );
    for key in ["primary.foreground", "sidebar.primary.foreground"] {
        theme["colors"][key] = format!("#{:06x}", accent.foreground).into();
    }
}

/// Replaces each `#rrggbb` or `#rrggbbaa` colour of `theme` (one theme of a
/// set) whose `0xRRGGBB` is listed in `replacements`, keeping its alpha.
pub fn replace_colors(theme: &mut Value, replacements: &[(u32, u32)]) {
    for section in ["colors", "highlight"] {
        let Some(colors) = theme[section].as_object_mut() else {
            continue;
        };
        for value in colors.values_mut() {
            let Some(hex) = value.as_str().and_then(|value| value.strip_prefix('#')) else {
                continue;
            };
            let Some(rgb) = hex
                .get(..6)
                .and_then(|rgb| u32::from_str_radix(rgb, 16).ok())
            else {
                continue;
            };
            if let Some((_, new)) = replacements.iter().find(|(old, _)| *old == rgb) {
                *value = format!("#{new:06x}{}", &hex[6..]).into();
            }
        }
    }
}

/// `t` of the way from `a` to `b`, each `0xRRGGBB`.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, shift| {
        let (a, b) = ((a >> shift & 0xff) as f32, (b >> shift & 0xff) as f32);
        out | ((a + (b - a) * t).round() as u32) << shift
    })
}

/// Installs the theme `build` makes from Noctalia's accent in `colors` (see
/// [`noctalia::colors_path`]), and installs it again whenever that file
/// changes. With no `colors`, `build` gets no accent and nothing is followed.
/// An unreadable accent is logged and the theme keeps its own.
pub fn follow_accent(
    colors: Option<PathBuf>,
    cx: &mut App,
    build: impl Fn(Option<Accent>) -> Value + 'static,
) -> Result<()> {
    let Some(colors) = colors else {
        return install(&build(None), cx);
    };
    let mut seen = modified(&colors);
    install(&build(accent_in(&colors)), cx)?;
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(ACCENT_POLL).await;
            let now = modified(&colors);
            if now == seen {
                continue;
            }
            seen = now;
            let set = build(accent_in(&colors));
            if let Err(error) = cx.update(|cx| install(&set, cx)) {
                log::error!("install the theme in Noctalia's new accent: {error:#}");
            }
        }
    })
    .detach();
    Ok(())
}

fn accent_in(colors: &Path) -> Option<Accent> {
    noctalia::read_accent(colors)
        .inspect_err(|error| log::error!("Noctalia's accent: {error:#}"))
        .ok()
        .flatten()
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

/// Installs the first theme of `set` (a gpui-kit theme set) as the theme of
/// its mode, and switches to it.
pub fn install(set: &Value, cx: &mut App) -> Result<()> {
    let theme: ThemeConfig =
        serde_json::from_value(set["themes"][0].clone()).context("parse the theme")?;
    use_theme(Rc::new(theme), cx);
    Ok(())
}

fn use_theme(theme: Rc<ThemeConfig>, cx: &mut App) {
    let mode = theme.mode;
    match mode {
        ThemeMode::Light => Theme::global_mut(cx).light_theme = theme,
        ThemeMode::Dark => Theme::global_mut(cx).dark_theme = theme,
    }
    Theme::change(mode, None, cx);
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
    use_theme(theme, cx);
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
            assert_eq!(theme.font_family.as_ref(), crate::FONT_FAMILY);
            assert_eq!(theme.mono_font_family.as_ref(), crate::MONO_FONT_FAMILY);
            assert_eq!(f32::from(theme.font_size), crate::FONT_SIZE);
            assert_eq!(
                theme.background,
                gpui_kit::rgb(crate::colors::BACKGROUND).into()
            );
        });
    }

    fn follow(colors: Option<std::path::PathBuf>, cx: &mut gpui_kit::App) {
        gpui_kit::init(cx);
        super::follow_accent(colors, cx, |accent| {
            let mut set = super::theme_set();
            if let Some(accent) = accent {
                super::apply_accent(&mut set["themes"][0], accent);
            }
            set
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn noctalias_accent_replaces_the_blue(cx: &mut gpui_kit::TestAppContext) {
        let directory = tempfile::tempdir().unwrap();
        let colors = directory.path().join("colors.json");
        std::fs::write(
            &colors,
            r##"{"mPrimary": "#e6b450", "mOnPrimary": "#0b0e14"}"##,
        )
        .unwrap();
        cx.update(|cx| {
            follow(Some(colors), cx);
            let theme = cx.theme();
            assert_eq!(theme.primary, gpui_kit::rgb(0xe6b450).into());
            assert_eq!(theme.primary_foreground, gpui_kit::rgb(0x0b0e14).into());
            // pi Dark's 0x366ffb38, in the accent.
            assert_eq!(theme.list_active.h, theme.primary.h);
            assert_eq!(theme.ring, theme.primary);
        });
    }

    #[gpui_kit::test]
    fn without_noctalia_the_blue_stays(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            follow(None, cx);
            let theme = cx.theme();
            assert_eq!(theme.primary, gpui_kit::rgb(crate::colors::PRIMARY).into());
            assert_eq!(
                theme.primary_foreground,
                gpui_kit::rgb(crate::colors::PRIMARY_FOREGROUND).into()
            );
        });
    }

    #[gpui_kit::test]
    fn a_new_accent_is_followed(cx: &mut gpui_kit::TestAppContext) {
        let directory = tempfile::tempdir().unwrap();
        let colors = directory.path().join("colors.json");
        let write = |primary: &str| {
            let text = format!(r##"{{"mPrimary": "{primary}", "mOnPrimary": "#0b0e14"}}"##);
            std::fs::write(&colors, text).unwrap();
        };
        write("#e6b450");
        cx.update(|cx| follow(Some(colors.clone()), cx));
        // A different modification time, as Noctalia's next write has.
        write("#aad94c");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        std::fs::File::options()
            .write(true)
            .open(&colors)
            .unwrap()
            .set_modified(later)
            .unwrap();
        cx.executor().advance_clock(super::ACCENT_POLL);
        cx.run_until_parked();
        cx.update(|cx| assert_eq!(cx.theme().primary, gpui_kit::rgb(0xaad94c).into()));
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
