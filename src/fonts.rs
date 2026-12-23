use egui::{FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

const TITLE: &[u8] = include_bytes!("../res/fonts/Jersey15-Regular.ttf");
const BODY: &[u8] = include_bytes!("../res/fonts/DepartureMono-Regular.otf");

fn title_family() -> FontFamily {
    FontFamily::Name("Jersey 15".into())
}

/// Jersey 15 at `size`, for headings and the title bar.
pub fn title_font(size: f32) -> FontId {
    FontId::new(size, title_family())
}

/// Installs both fonts. egui's own fonts stay behind them for missing glyphs.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, data) in [("Jersey 15", TITLE), ("Departure Mono", BODY)] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(data)));
    }
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.entry(family).or_default().insert(0, "Departure Mono".into());
    }
    let mut titles = fonts.families[&FontFamily::Proportional].clone();
    titles.insert(0, "Jersey 15".into());
    fonts.families.insert(title_family(), titles);
    ctx.set_fonts(fonts);
}
