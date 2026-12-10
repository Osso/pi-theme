//! The pi Dark palette (`assets/theme.json`). Opaque colors are `0xRRGGBB`;
//! translucent ones end in `_RGBA` and are `0xRRGGBBAA`.

/// Window and content background.
pub const BACKGROUND: u32 = 0x262626;
/// Raised surfaces: sidebar, popovers, group boxes, list heads.
pub const SURFACE: u32 = 0x2e2e2e;
/// Status bar and tables, a step below the background.
pub const SUNKEN: u32 = 0x1f1f1f;
pub const FOREGROUND: u32 = 0xf5f5f5;
/// Secondary text: tab labels and table heads.
pub const SECONDARY_TEXT: u32 = 0xe6e6e6;
pub const MUTED_TEXT: u32 = 0x9a9a9a;
pub const BORDER_RGBA: u32 = 0xffffff17;
pub const INPUT_BORDER_RGBA: u32 = 0xffffff14;
/// Hover and muted surfaces.
pub const HOVER_RGBA: u32 = 0xffffff0a;
pub const PRIMARY: u32 = 0x366ffb;
pub const PRIMARY_HOVER: u32 = 0x4a7dfb;
pub const PRIMARY_ACTIVE: u32 = 0x2f62e0;
pub const PRIMARY_FOREGROUND: u32 = 0xffffff;
/// Selected list row.
pub const SELECTED_RGBA: u32 = 0x366ffb38;
pub const DANGER: u32 = 0xff6467;
pub const DANGER_BACKGROUND: u32 = 0xfb414a;
pub const SUCCESS: u32 = 0x00d492;
pub const WARNING: u32 = 0xffb900;
pub const INFO: u32 = 0x51a2ff;

/// `rgba` (0xRRGGBBAA) composited over the opaque `background` (0xRRGGBB),
/// for palettes that only take opaque colors.
pub const fn over(rgba: u32, background: u32) -> u32 {
    let alpha = rgba & 0xff;
    let mut out = 0;
    let mut shift = 0;
    while shift < 24 {
        let top = (rgba >> (shift + 8)) & 0xff;
        let bottom = (background >> shift) & 0xff;
        // Rounded (top * a + bottom * (255 - a)) / 255.
        let channel = (top * alpha + bottom * (255 - alpha) + 127) / 255;
        out |= channel << shift;
        shift += 8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The constants are the theme file's colors, so the two cannot drift.
    #[test]
    fn colors_match_the_theme_file() {
        let set: serde_json::Value =
            serde_json::from_str(include_str!("../assets/theme.json")).unwrap();
        let colors = &set["themes"][0]["colors"];
        let opaque = |value: u32| format!("#{value:06x}");
        let translucent = |value: u32| format!("#{value:08x}");
        for (key, expected) in [
            ("background", opaque(BACKGROUND)),
            ("sidebar.background", opaque(SURFACE)),
            ("popover.background", opaque(SURFACE)),
            ("status_bar.background", opaque(SUNKEN)),
            ("foreground", opaque(FOREGROUND)),
            ("tab.foreground", opaque(SECONDARY_TEXT)),
            ("muted.foreground", opaque(MUTED_TEXT)),
            ("border", translucent(BORDER_RGBA)),
            ("input.border", translucent(INPUT_BORDER_RGBA)),
            ("list.hover.background", translucent(HOVER_RGBA)),
            ("primary.background", opaque(PRIMARY)),
            ("primary.hover.background", opaque(PRIMARY_HOVER)),
            ("primary.active.background", opaque(PRIMARY_ACTIVE)),
            ("primary.foreground", opaque(PRIMARY_FOREGROUND)),
            ("list.active.background", translucent(SELECTED_RGBA)),
            ("danger.foreground", opaque(DANGER)),
            ("danger.background", opaque(DANGER_BACKGROUND)),
            ("success.foreground", opaque(SUCCESS)),
            ("warning.foreground", opaque(WARNING)),
            ("info.foreground", opaque(INFO)),
        ] {
            assert_eq!(colors[key], expected.as_str(), "{key}");
        }
    }

    /// 9% white over #262626: 38 + (255 - 38) * 23 / 255 = 57.6 -> 0x3a.
    const BORDER_OVER_BACKGROUND: u32 = 0x3a3a3a;
    /// Fully transparent black: alpha 0 leaves the background unchanged.
    const TRANSPARENT_RGBA: u32 = 0x00000000;
    /// `PRIMARY` with full alpha: compositing yields `PRIMARY` itself.
    const OPAQUE_PRIMARY_RGBA: u32 = 0x366ffbff;

    #[test]
    fn translucent_white_borders_flatten_onto_the_background() {
        assert_eq!(over(BORDER_RGBA, BACKGROUND), BORDER_OVER_BACKGROUND);
        assert_eq!(over(TRANSPARENT_RGBA, BACKGROUND), BACKGROUND);
        assert_eq!(over(OPAQUE_PRIMARY_RGBA, BACKGROUND), PRIMARY);
    }
}
