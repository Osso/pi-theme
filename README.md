# pi-theme

The shared look of pi's GPUI apps (pi-desktop, enpass, file-manager), for gpui-kit 0.13.

- `assets/theme.json`: the **pi Dark** gpui-kit theme (DM Sans 20 px, Liberation Mono 18 px, neutral greys, blue primary `#366ffb`).
- `assets/fonts`: DM Sans, bundled because it is not installed system-wide (SIL OFL 1.1, `assets/fonts/OFL.txt`).
- `colors`: the same palette as `u32` constants for code outside gpui-kit's theme slots. A test keeps them equal to `theme.json`.

```rust
gpui_kit::init(cx);
pi_theme::init(cx)?; // register DM Sans + themes, select "pi Dark"
```

Apps without gpui-kit's theme (file-manager's own palette) use `default-features = false` for `colors` only, and `pi_theme::register_fonts`.

Code: MIT (`LICENSE`). Fonts: SIL OFL 1.1.
