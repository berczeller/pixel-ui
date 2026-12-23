use egui::Color32;

/// The five colors an app picks for one palette, and whether it's a light one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub bg: Color32,
    pub card: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub light: bool,
}

impl Colors {
    /// Builds a palette from `0xRRGGBB` values: bg, card, text, secondary, accent.
    pub const fn from_hex(light: bool, [bg, card, text, secondary, accent]: [u32; 5]) -> Self {
        const fn c(n: u32) -> Color32 {
            Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
        }
        Self { bg: c(bg), card: c(card), text: c(text), secondary: c(secondary), accent: c(accent), light }
    }
}

/// A palette with every derived shade worked out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pal {
    pub bg: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub control: Color32,
    pub control_border: Color32,
    pub track: Color32,
    pub off: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    /// Text drawn on top of the accent color.
    pub accent_ink: Color32,
    pub error: Color32,
    pub light: bool,
}

impl Pal {
    pub fn new(c: Colors) -> Self {
        // Light backgrounds need stronger borders to separate cards and controls.
        let shade = |t| mix(c.bg, c.text, t);
        let light = c.light;
        Self {
            bg: c.bg,
            card: c.card,
            card_border: shade(if light { 0.19 } else { 0.12 }),
            control: shade(if light { 0.08 } else { 0.09 }),
            control_border: shade(if light { 0.29 } else { 0.20 }),
            track: shade(0.23),
            off: shade(0.39),
            text: c.text,
            weak: c.secondary,
            accent: c.accent,
            accent_ink: ink_for(c.accent),
            error: if light { Color32::from_rgb(0xc4, 0x2b, 0x1c) } else { Color32::from_rgb(0xe8, 0x6e, 0x5a) },
            light,
        }
    }
}

/// Straight sRGB mix from `a` (t = 0) to `b` (t = 1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio between two colors, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Near-black or white, whichever reads better on `c`.
pub fn ink_for(c: Color32) -> Color32 {
    let dark = Color32::from_rgb(20, 20, 20);
    if contrast(c, dark) >= contrast(c, Color32::WHITE) {
        dark
    } else {
        Color32::WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
    }

    #[test]
    fn derived_shades_sit_between_bg_and_text() {
        let pal = Pal::new(Colors::from_hex(false, [0x000000, 0x111111, 0xffffff, 0xaaaaaa, 0xff8800]));
        assert_eq!(pal.track, Color32::from_rgb(59, 59, 59));
        assert_eq!(pal.accent_ink, Color32::from_rgb(20, 20, 20));
        let light = Pal::new(Colors::from_hex(true, [0xffffff, 0xeeeeee, 0x000000, 0x444444, 0x1d4b9b]));
        assert_eq!(light.accent_ink, Color32::WHITE);
        assert!(contrast(light.control_border, light.bg) > contrast(light.card_border, light.bg));
    }
}
