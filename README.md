# pixel-ui

![egui](https://img.shields.io/badge/egui-0.33-ff8fa3?style=flat-square) ![Language](https://img.shields.io/badge/Rust-stable-c4a7ff?style=flat-square) ![Version](https://img.shields.io/badge/version-0.1.0-ffc36b?style=flat-square) ![License](https://img.shields.io/badge/license-MIT-6fd6a0?style=flat-square)

---

ChoriZones' settings window ended up with a look I liked: square controls, pixel fonts and a few hand-picked palettes. When HDRSnap needed the same window, copying the code into a second app felt like the start of two slowly drifting copies, so the widgets live here now and each app only brings its own colors.

## Features

- Square egui widgets: setting rows on cards, checkbox, slider, dropdown, text field, outlined and solid buttons, sidebar tabs and a palette picker.
- Custom title bar for undecorated windows, with the app's icon and name, minimize and close.
- Palettes from five colors (bg, card, text, secondary, accent); borders, controls, tracks and disabled text are mixed from them.
- Jersey 15 for headings and Departure Mono for everything else, both embedded.
- Long dropdown values shrink to the small font, then get cut with "…" and show in full on hover.
- Every square snaps to physical pixels, so edges stay crisp at 125% and 150% scaling.
- `nested` greys out settings that depend on another one, instead of hiding them.
- `render_grid` turns a pixel-art grid into RGBA for window, title bar and tray icons.
- `contrast` returns the WCAG ratio, for testing a palette set.

## Requirements

- egui or eframe 0.33.

## Install

Add it to `Cargo.toml`, pinned to a tag:

```toml
pixel-ui = { git = "https://github.com/berczeller/pixel-ui", tag = "0.1.0" }
```

## Usage

```rust
use pixel_ui::{self as px, Colors, Pal};

const VIEWFINDER: Colors = Colors::from_hex(false, [0x1a1716, 0x24201e, 0xf5efe9, 0xb3a79c, 0xff9646]);

// When the window opens (it needs `with_decorations(false)` for the title bar):
px::install_fonts(&cc.egui_ctx);

// Every frame:
let pal = Pal::new(VIEWFINDER);
px::apply_style(ctx, pal); // only needed when the palette changes
px::title_bar(ctx, pal, "My App", |size, pal| my_icon_rgba(size, pal.accent));
egui::CentralPanel::default().show(ctx, |ui| {
    px::heading(ui, "General");
    px::row(ui, pal, "Start with Windows", None, |ui| {
        px::check(ui, pal, &mut start_with_windows);
    });
});
```

Controls inside `row` are laid out right to left, so add them from the rightmost one.

## Credits

**Author:** Tom Berczeller

- [egui](https://github.com/emilk/egui) by Emil Ernerfeldt and contributors.
- [Jersey 15](https://github.com/scfried/soft-type-jersey) by The Soft Type Project Authors.
- [Departure Mono](https://github.com/rektdeckard/departure-mono) by Helena Zhang.

## License

Released under the [MIT License](LICENSE), © 2026 Tom Berczeller.

The fonts in `res/fonts` are under the SIL Open Font License 1.1, with each license next to its font. Apps that use this crate embed them, so ship those notices with your app.
