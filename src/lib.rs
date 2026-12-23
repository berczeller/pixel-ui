//! Square, pixel-type egui widgets shared by several desktop apps.
//!
//! Each app brings its own palettes as [`Colors`]; [`Pal`] derives every other
//! shade from those five colors. Jersey 15 sets headings and Departure Mono the
//! rest, both embedded.

mod fonts;
mod icon;
mod palette;
mod title_bar;
mod widgets;

pub use fonts::{install_fonts, title_font};
pub use icon::render_grid;
pub use palette::{contrast, ink_for, mix, Colors, Pal};
pub use title_bar::{title_bar, TITLE_BAR_HEIGHT};
pub use widgets::{
    apply_style, button, card, check, check_label, combo, combo_with, field_label, heading, nested, palette_picker, primary_button, row,
    section, slider, tab, text_area, text_field,
};
