use crate::fonts::title_font;
use crate::palette::{Colors, Pal};
use egui::emath::Numeric;
use egui::{pos2, vec2, Align, Color32, FontId, Layout, Rect, Response, RichText, Sense, Shape, Stroke, TextStyle, Ui, Vec2, WidgetText};
use std::ops::RangeInclusive;

const BORDER: f32 = 1.0;
/// Space a nested group of settings is indented by.
const NEST: i8 = 24;

/// Sets egui's look from the palette, never from Windows' light or dark mode.
pub fn apply_style(ctx: &egui::Context, pal: Pal) {
    let (theme, mut v) = if pal.light { (egui::Theme::Light, egui::Visuals::light()) } else { (egui::Theme::Dark, egui::Visuals::dark()) };
    ctx.set_theme(theme);
    v.panel_fill = pal.bg;
    v.window_fill = pal.card;
    v.window_stroke = Stroke::new(BORDER, pal.card_border);
    v.window_corner_radius = 0.into();
    v.menu_corner_radius = 0.into();
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    v.extreme_bg_color = pal.control;
    v.faint_bg_color = pal.card;
    v.selection.bg_fill = pal.bg.lerp_to_gamma(pal.accent, 0.32);
    v.selection.stroke = Stroke::new(1.0_f32, pal.text);
    v.hyperlink_color = pal.accent;
    v.override_text_color = Some(pal.text);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = 0.into();
        w.fg_stroke.color = pal.text;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(BORDER, pal.card_border);
    v.widgets.inactive.weak_bg_fill = pal.control;
    v.widgets.inactive.bg_fill = pal.control;
    v.widgets.hovered.weak_bg_fill = pal.control_border;
    v.widgets.hovered.bg_fill = pal.control_border;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = pal.accent;
    v.widgets.active.bg_fill = pal.accent;
    v.widgets.active.fg_stroke.color = pal.accent_ink;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, title_font(30.0)),
            (TextStyle::Body, FontId::proportional(13.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
    });
}

fn panel(r: Rect, border: Color32, fill: Color32) -> Shape {
    egui::epaint::RectShape::new(r, 0, fill, Stroke::new(BORDER, border), egui::StrokeKind::Inside).into()
}

/// Moves a point onto the physical pixel grid, so square shapes keep crisp edges at
/// fractional display scales.
fn snap(ui: &Ui, p: egui::Pos2) -> egui::Pos2 {
    let ppp = ui.ctx().pixels_per_point();
    pos2((p.x * ppp).round() / ppp, (p.y * ppp).round() / ppp)
}

/// Page heading.
pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.heading(text);
    ui.add_space(8.0);
}

/// Small heading above a group of cards.
pub fn section(ui: &mut Ui, pal: Pal, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(title_font(20.0)).color(pal.weak));
    ui.add_space(2.0);
}

/// A card around some content, full width.
pub fn card<R>(ui: &mut Ui, pal: Pal, add: impl FnOnce(&mut Ui) -> R) -> R {
    let bg = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(16, 11)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    let border = if ui.is_enabled() { pal.card_border } else { pal.track };
    ui.painter().set(bg, panel(inner.response.rect, border, pal.card));
    ui.add_space(4.0);
    inner.inner
}

/// A setting as a card: title and optional description on the left, control on the right.
pub fn row(ui: &mut Ui, pal: Pal, title: &str, desc: Option<&str>, control: impl FnOnce(&mut Ui)) {
    card(ui, pal, |ui| {
        let full_w = ui.available_width();
        let text_w = (full_w - 280.0).max(180.0);
        let (title_c, desc_c) = if ui.is_enabled() { (pal.text, pal.weak) } else { (pal.off, pal.off) };
        // Measure the text first so text and control can both be centred in the row.
        let body = TextStyle::Body.resolve(ui.style());
        let small = TextStyle::Small.resolve(ui.style());
        let title_g = ui.painter().layout(title.to_string(), body, title_c, text_w);
        let desc_g = desc.filter(|d| !d.is_empty()).map(|d| ui.painter().layout(d.to_string(), small, desc_c, text_w));
        let text_h = title_g.size().y + desc_g.as_ref().map_or(0.0, |g| g.size().y + 2.0);
        let row_h = text_h.max(28.0);
        let (rect, _) = ui.allocate_exact_size(vec2(full_w, row_h), Sense::hover());
        let mut y = rect.center().y - text_h / 2.0;
        let title_h = title_g.size().y;
        ui.painter().galley(pos2(rect.min.x, y), title_g, title_c);
        y += title_h + 2.0;
        if let Some(g) = desc_g {
            ui.painter().galley(pos2(rect.min.x, y), g, desc_c);
        }
        let ctrl = Rect::from_min_max(pos2(rect.min.x + text_w + 12.0, rect.min.y), rect.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(ctrl).layout(Layout::right_to_left(Align::Center)), control);
    });
}

/// Settings that depend on another one: indented under it, greyed out (not hidden)
/// while `enabled` is false.
pub fn nested<R>(ui: &mut Ui, enabled: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .inner_margin(egui::Margin { left: NEST, ..Default::default() })
        .show(ui, |ui| ui.add_enabled_ui(enabled, add).inner)
        .inner
}

/// Accent for a solid control: lighter while hovered, text-colored while held.
fn solid(pal: Pal, resp: &Response, enabled: bool) -> Color32 {
    if !enabled {
        pal.track
    } else if resp.is_pointer_button_down_on() || resp.dragged() {
        pal.text
    } else if resp.hovered() {
        pal.accent.lerp_to_gamma(pal.text, 0.3)
    } else {
        pal.accent
    }
}

/// Checkbox: an empty square when off, a solid accent square when on.
pub fn check(ui: &mut Ui, pal: Pal, value: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, ""));
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let rect = Rect::from_min_size(snap(ui, rect.min), rect.size());
        if *value {
            ui.painter().rect_filled(rect, 0., solid(pal, &resp, enabled));
        } else {
            let edge = if !enabled {
                pal.track
            } else if resp.hovered() {
                pal.text
            } else {
                pal.off
            };
            ui.painter().add(panel(rect, edge, pal.card));
        }
    }
    resp
}

/// Checkbox followed by its label, for inline lists.
pub fn check_label(ui: &mut Ui, pal: Pal, value: &mut bool, text: &str) -> Response {
    ui.horizontal(|ui| {
        let mut r = check(ui, pal, value);
        let color = if ui.is_enabled() { pal.text } else { pal.off };
        let l = ui.add(egui::Label::new(RichText::new(text).color(color)).sense(Sense::click()));
        if l.clicked() {
            *value = !*value;
            r.mark_changed();
        }
        r
    })
    .inner
}

/// Left-aligned label in a fixed-width column, so controls after it line up.
pub fn field_label(ui: &mut Ui, pal: Pal, text: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
    let color = if ui.is_enabled() { pal.text } else { pal.off };
    ui.painter().text(pos2(rect.min.x, rect.center().y), egui::Align2::LEFT_CENTER, text, TextStyle::Body.resolve(ui.style()), color);
    resp
}

fn format_value<N: Numeric>(v: N, decimals: usize, suffix: &str) -> String {
    let n = format!("{:.*}", if N::INTEGRAL { 0 } else { decimals }, v.to_f64());
    if suffix.is_empty() {
        n
    } else {
        format!("{n} {suffix}")
    }
}

/// Pixel slider: track, accent fill and a square knob, with the value and its unit
/// to the left. Integer types round to whole steps; floats to `decimals`.
pub fn slider<N: Numeric>(ui: &mut Ui, pal: Pal, value: &mut N, range: RangeInclusive<N>, decimals: usize, suffix: &str) -> Response {
    let (min, max) = (range.start().to_f64(), range.end().to_f64());
    let decimals = if N::INTEGRAL { 0 } else { decimals };
    // The value sits left of the track. Wide enough for the longest value, so the
    // track doesn't shift while dragging.
    let font = TextStyle::Body.resolve(ui.style());
    let widest = [*range.start(), *range.end()]
        .iter()
        .map(|v| ui.painter().layout_no_wrap(format_value(*v, decimals, suffix), font.clone(), pal.text).size().x)
        .fold(0.0_f32, f32::max);
    let label_size = vec2(widest.max(40.0), 22.0);
    // Right-to-left layouts (setting rows) place the track first, others the value.
    let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
    let value_first = (!rtl).then(|| ui.allocate_exact_size(label_size, Sense::hover()).0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(170.0, 22.0), Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        let t = ((p.x - rect.min.x - 8.0) / (rect.width() - 16.0)).clamp(0.0, 1.0) as f64;
        let step = 10f64.powi(decimals as i32);
        let v = ((min + (max - min) * t) * step).round() / step;
        let v = N::from_f64(v.clamp(min, max));
        if v.to_f64() != value.to_f64() {
            *value = v;
            resp.mark_changed();
        }
    }
    resp.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), value.to_f64(), format_value(*value, decimals, suffix)));
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let t = ((value.to_f64() - min) / (max - min).max(f64::EPSILON)).clamp(0.0, 1.0) as f32;
        let track = Rect::from_min_max(pos2(rect.min.x, rect.center().y - 3.0), pos2(rect.max.x, rect.center().y + 3.0));
        let kx = rect.min.x + 8.0 + (rect.width() - 16.0) * t;
        let fill = if enabled { pal.accent } else { pal.off };
        ui.painter().rect_filled(track, 0., pal.track);
        ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(kx, track.max.y)), 0., fill);
        // Hover and drag recolor the knob instead of outlining it: outlines land half a
        // pixel off at fractional display scales.
        let knob = Rect::from_min_size(snap(ui, pos2(kx - 8.0, rect.center().y - 8.0)), Vec2::splat(16.0));
        let knob_color = if enabled { solid(pal, &resp, true) } else { fill };
        ui.painter().rect_filled(knob, 0.0, knob_color);
    }
    let label = value_first.unwrap_or_else(|| ui.allocate_exact_size(label_size, Sense::hover()).0);
    let color = if ui.is_enabled() { pal.text } else { pal.off };
    ui.painter().text(label.right_center(), egui::Align2::RIGHT_CENTER, format_value(*value, decimals, suffix), font, color);
    resp
}

/// Button with a square outline that turns accent on hover.
pub fn button(ui: &mut Ui, pal: Pal, text: &str) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.into(), font, pal.text);
    let size = vec2(galley.size().x + 24.0, ui.spacing().interact_size.y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let rect = Rect::from_min_size(snap(ui, rect.min), rect.size());
        let fill = if resp.is_pointer_button_down_on() && enabled {
            pal.control_border
        } else if resp.hovered() && enabled {
            pal.control
        } else {
            pal.bg
        };
        let border = if !enabled {
            pal.track
        } else if resp.hovered() || resp.has_focus() {
            pal.accent
        } else {
            pal.control_border
        };
        ui.painter().add(panel(rect, border, fill));
        let color = if enabled { pal.text } else { pal.off };
        ui.painter().galley(rect.center() - galley.size() * 0.5, galley, color);
    }
    resp
}

/// Solid accent button for the one main action on a page (Next, Finish).
pub fn primary_button(ui: &mut Ui, pal: Pal, text: &str) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.into(), font, pal.accent_ink);
    let size = vec2(galley.size().x + 28.0, ui.spacing().interact_size.y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let rect = Rect::from_min_size(snap(ui, rect.min), rect.size());
        let fill = solid(pal, &resp, enabled);
        ui.painter().rect_filled(rect, 0.0, fill);
        let ink = if enabled { crate::ink_for(fill) } else { pal.off };
        ui.painter().galley(rect.center() - galley.size() * 0.5, galley, ink);
    }
    resp
}

/// Wraps a widget in a control box drawn behind it.
fn boxed(ui: &mut Ui, pal: Pal, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let bg = ui.painter().add(Shape::Noop);
    let resp = ui
        .scope(|ui| {
            let w = &mut ui.style_mut().visuals.widgets;
            for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                s.bg_fill = Color32::TRANSPARENT;
                s.weak_bg_fill = Color32::TRANSPARENT;
                s.bg_stroke = Stroke::NONE;
                s.fg_stroke.color = pal.text;
            }
            add(ui)
        })
        .inner;
    let border = if !ui.is_enabled() {
        pal.track
    } else if resp.hovered() || resp.has_focus() {
        pal.accent
    } else {
        pal.control_border
    };
    let r = resp.rect.expand(2.0);
    ui.painter().set(bg, panel(Rect::from_min_size(snap(ui, r.min), r.size()), border, pal.control));
    resp
}

/// Fits `text` into `width`: the button font if it fits, then the small font, then
/// the small font cut with "…". Returns the text and whether it was cut.
fn fit_text(ui: &Ui, text: &str, width: f32) -> (WidgetText, bool) {
    let measure =
        |s: &str, style: TextStyle| ui.painter().layout_no_wrap(s.to_string(), style.resolve(ui.style()), Color32::WHITE).size().x;
    if measure(text, TextStyle::Button) <= width {
        return (RichText::new(text).into(), false);
    }
    if measure(text, TextStyle::Small) <= width {
        return (RichText::new(text).small().into(), false);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 0 {
        let cut: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "…";
        if measure(&cut, TextStyle::Small) <= width {
            return (RichText::new(cut).small().into(), true);
        }
        n -= 1;
    }
    (RichText::new("…").small().into(), true)
}

/// Dropdown with any contents. `selected` is shown in the box, shrunk or cut to
/// fit `width` with the full text on hover.
pub fn combo_with(
    ui: &mut Ui,
    pal: Pal,
    id: impl std::hash::Hash,
    selected: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    // Room for the inner padding and the dropdown arrow.
    let (text, cut) = fit_text(ui, selected, width - 38.0);
    let resp = boxed(ui, pal, |ui| {
        egui::ComboBox::from_id_salt(id)
            .selected_text(text)
            .width(width)
            .height(320.0)
            .show_ui(ui, |ui| {
                ui.set_min_width(width);
                add_contents(ui)
            })
            .response
    });
    if cut {
        resp.on_hover_text(selected)
    } else {
        resp
    }
}

/// Dropdown over a fixed list of `(value, label)` options.
pub fn combo<T: PartialEq + Clone>(
    ui: &mut Ui,
    pal: Pal,
    id: impl std::hash::Hash,
    value: &mut T,
    options: &[(T, &str)],
    width: f32,
) -> Response {
    let current = options.iter().find(|(v, _)| v == value).map(|(_, l)| *l).unwrap_or("");
    let mut changed = false;
    let mut resp = combo_with(ui, pal, id, current, width, |ui| {
        for (v, label) in options {
            if ui.selectable_label(v == value, *label).clicked() && v != value {
                *value = v.clone();
                changed = true;
            }
        }
    });
    if changed {
        resp.mark_changed();
    }
    resp
}

/// Single-line text field.
pub fn text_field(ui: &mut Ui, pal: Pal, text: &mut String, width: f32) -> Response {
    boxed(ui, pal, |ui| ui.add(egui::TextEdit::singleline(text).frame(false).margin(vec2(8.0, 5.0)).desired_width(width)))
}

/// Multi-line text field.
pub fn text_area(ui: &mut Ui, pal: Pal, text: &mut String, width: f32, rows: usize) -> Response {
    boxed(ui, pal, |ui| ui.add(egui::TextEdit::multiline(text).frame(false).margin(vec2(8.0, 6.0)).desired_rows(rows).desired_width(width)))
}

/// Sidebar tab: full width; the selected one gets an accent tint and a bar on its left.
pub fn tab(ui: &mut Ui, pal: Pal, selected: bool, text: &str) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, text));
    if ui.is_rect_visible(rect) {
        let rect = Rect::from_min_size(snap(ui, rect.min), rect.size());
        let (fill, color) = if selected {
            (Some(pal.bg.lerp_to_gamma(pal.accent, 0.16)), pal.text)
        } else if resp.hovered() {
            (Some(pal.card), pal.text)
        } else {
            (None, pal.weak)
        };
        if let Some(f) = fill {
            ui.painter().rect_filled(rect, 0.0, f);
            if selected {
                ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(3., rect.height())), 0., pal.accent);
            }
        }
        ui.painter().text(pos2(rect.min.x + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, text, font, color);
    }
    resp
}

/// One swatch per palette, each drawn in its own colors. `options` is the app's
/// palette set as `(value, name, colors)`.
pub fn palette_picker<T: PartialEq + Clone>(ui: &mut Ui, pal: Pal, selected: &mut T, options: &[(T, &str, Colors)]) -> Response {
    let mut changed = false;
    let mut out = ui
        .horizontal(|ui| {
            let count = options.len().max(1) as f32;
            let width = (ui.available_width() - (count - 1.) * ui.spacing().item_spacing.x) / count;
            for (value, name, colors) in options {
                let sample = Pal::new(*colors);
                let is_sel = selected == value;
                let (rect, response) = ui.allocate_exact_size(vec2(width, 60.), Sense::click());
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, is_sel, *name));
                if response.clicked() && !is_sel {
                    *selected = value.clone();
                    changed = true;
                }
                let rect = Rect::from_min_size(snap(ui, rect.min), rect.size());
                let paint = ui.painter();
                paint.rect_filled(rect, 0., sample.bg);
                let edge = if is_sel {
                    sample.accent
                } else if response.hovered() || response.has_focus() {
                    pal.text
                } else {
                    pal.control_border
                };
                paint.rect_stroke(rect, 0., Stroke::new(if is_sel { 2.0_f32 } else { 1.0_f32 }, edge), egui::StrokeKind::Inside);
                let strip = Rect::from_min_size(rect.min + vec2(9., 10.), vec2(width - 18., 13.));
                let w = (strip.width() - 4.) / 3.;
                for (i, color) in [sample.control_border, sample.weak, sample.accent].into_iter().enumerate() {
                    let r = Rect::from_min_size(strip.min + vec2((w + 2.) * i as f32, 0.), vec2(w, strip.height()));
                    paint.rect_filled(r, 0., color);
                }
                paint.text(
                    rect.center() + vec2(0., 10.),
                    egui::Align2::CENTER_CENTER,
                    *name,
                    TextStyle::Small.resolve(ui.style()),
                    sample.text,
                );
                if is_sel {
                    paint.rect_filled(Rect::from_center_size(rect.center_bottom() - vec2(0., 2.), vec2(18., 4.)), 0., sample.accent);
                }
            }
        })
        .response;
    ui.add_space(4.);
    if changed {
        ui.ctx().request_repaint();
        out.mark_changed();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::RawInput;

    fn pal(light: bool) -> Pal {
        Pal::new(Colors::from_hex(light, [0x1a1716, 0x24201e, 0xf5efe9, 0xb3a79c, 0xff9646]))
    }

    #[test]
    fn windows_theme_changes_do_not_replace_the_palette() {
        let ctx = egui::Context::default();
        for (light, system) in [(false, egui::Theme::Light), (true, egui::Theme::Dark)] {
            let p = pal(light);
            apply_style(&ctx, p);
            let input = RawInput { system_theme: Some(system), ..Default::default() };
            let _ = ctx.run(input, |ctx| assert_eq!(ctx.style().visuals.panel_fill, p.bg));
        }
    }

    #[test]
    fn long_names_shrink_then_cut() {
        let ctx = egui::Context::default();
        crate::install_fonts(&ctx);
        apply_style(&ctx, pal(false));
        let _ = ctx.run(RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (_, cut) = fit_text(ui, "MP4", 100.0);
                assert!(!cut);
                let (t, cut) = fit_text(ui, "A very long encoder name that never fits", 100.0);
                assert!(cut);
                assert!(t.text().ends_with('…'));
            });
        });
    }

    #[test]
    fn slider_value_sits_left_of_the_track_in_both_directions() {
        let ctx = egui::Context::default();
        crate::install_fonts(&ctx);
        let p = pal(false);
        apply_style(&ctx, p);
        let _ = ctx.run(RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for rtl in [false, true] {
                    let layout = if rtl { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
                    ui.with_layout(layout, |ui| {
                        let area = ui.max_rect();
                        let mut v = 5;
                        let track = slider(ui, p, &mut v, 0..=10, 0, "px").rect;
                        if rtl {
                            // The track comes first, against the right edge; the value follows on its left.
                            assert_eq!(track.max.x, area.max.x);
                        } else {
                            // The value comes first, so the track starts after it.
                            assert!(track.min.x > area.min.x + 30.0);
                        }
                    });
                }
            });
        });
    }

    #[test]
    fn integer_slider_values_have_no_decimals() {
        assert_eq!(format_value(60u32, 2, "fps"), "60 fps");
        assert_eq!(format_value(0.756f32, 2, ""), "0.76");
    }
}
