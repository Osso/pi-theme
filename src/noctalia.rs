//! The accent colour of the Noctalia shell (Settings › Color Scheme). Noctalia
//! writes its colours to `$XDG_CONFIG_HOME/noctalia/colors.json`.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};

/// Noctalia's primary colour and the colour of words on it, `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accent {
    pub color: u32,
    pub foreground: u32,
}

/// Where Noctalia keeps its colours; None without a home directory.
pub fn colors_path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(config.join("noctalia").join("colors.json"))
}

/// The accent in Noctalia's `colors.json` at `path`: None when there is no
/// such file (Noctalia is not in use).
pub fn read_accent(path: &Path) -> Result<Option<Accent>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("read {}", path.display())),
    };
    let colors: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
    let color = |key: &str| {
        colors[key]
            .as_str()
            .and_then(parse_hex)
            .with_context(|| format!("{}: {key} is not #rrggbb", path.display()))
    };
    Ok(Some(Accent {
        color: color("mPrimary")?,
        foreground: color("mOnPrimary")?,
    }))
}

/// `#rrggbb` as `0xRRGGBB`.
fn parse_hex(color: &str) -> Option<u32> {
    let hex = color.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(hex, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors_file(text: &str) -> tempfile::NamedTempFile {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), text).unwrap();
        file
    }

    #[test]
    fn the_accent_is_noctalias_primary_and_the_colour_on_it() {
        // Noctalia's Ayu scheme, as it writes it.
        let file = colors_file(
            r##"{"mPrimary": "#e6b450", "mOnPrimary": "#0b0e14", "mSurface": "#1e222a"}"##,
        );
        assert_eq!(
            read_accent(file.path()).unwrap(),
            Some(Accent {
                color: 0xe6b450,
                foreground: 0x0b0e14
            })
        );
    }

    #[test]
    fn without_noctalia_there_is_no_accent() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            read_accent(&directory.path().join("colors.json")).unwrap(),
            None
        );
    }

    #[test]
    fn a_colour_that_is_not_rrggbb_is_an_error() {
        let file = colors_file(r##"{"mPrimary": "gold", "mOnPrimary": "#0b0e14"}"##);
        let error = read_accent(file.path()).unwrap_err().to_string();
        assert!(error.ends_with("mPrimary is not #rrggbb"), "{error}");
    }
}
