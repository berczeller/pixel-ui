use crate::fonts::title_font;
use crate::palette::Pal;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, Stroke, Ui, Vec2};

pub const TITLE_BAR_HEIGHT: f32 = 38.0;
const CAPTION_BUTTON_WIDTH: f32 = 44.0;
const ICON_SIZE: f32 = 22.0;

/// Custom title bar for an undecorated window: icon and name on the left, minimize
/// and close on the right, plus a 1 px border around the whole window.
///
/// `icon` returns `size` x `size` RGBA pixels for the palette. It's called again
/// only when the palette or the display scale changes.
pub fn title_bar(ctx: &egui::Context, pal: Pal, name: &str, icon: impl Fn(usize, &Pal) -> Vec<u8>) {
    egui::TopBottomPanel::top("pixel_ui_title_bar")
        .exact_height(TITLE_BAR_HEIGHT)
        .frame(egui::Frame::NONE.fill(pal.card))
        .show_separator_line(false)
        .show(ctx, |ui| {
            let bar = ui.max_rect();
            let mut drag = bar;
            drag.max.x -= 2.0 * CAPTION_BUTTON_WIDTH;
            let response = ui.interact(drag, ui.id().with("move"), Sense::drag());
            if response.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            logo(ui, pal, drag, name, &icon);
            let minimize = Rect::from_min_size(drag.right_top(), vec2(CAPTION_BUTTON_WIDTH, bar.height()));
            let close = minimize.translate(vec2(CAPTION_BUTTON_WIDTH, 0.0));
            if caption_button(ui, pal, minimize, false).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            if caption_button(ui, pal, close, true).clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0_f32, pal.control_border));
        });

    let border = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("pixel_ui_window_border")));
    border.rect_stroke(ctx.content_rect(), 0.0, Stroke::new(1.0 / ctx.pixels_per_point(), pal.control_border), egui::StrokeKind::Inside);
}

fn caption_button(ui: &mut Ui, pal: Pal, rect: Rect, close: bool) -> Response {
    let label = if close { "Close" } else { "Minimize" };
    let response = ui.interact(rect, ui.id().with(label), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let painter = ui.painter();
    let mut ink = pal.text;
    if response.hovered() || response.has_focus() {
        let fill = if close {
            ink = Color32::WHITE;
            Color32::from_rgb(193, 62, 52)
        } else {
            pal.control_border
        };
        painter.rect_filled(rect, 0.0, fill);
    }
    painter.vline(rect.left() + 0.5, rect.y_range(), Stroke::new(1.0_f32, pal.control_border));

    // Snap the seven-cell glyph to physical pixels at fractional display scales.
    let scale = ui.ctx().pixels_per_point();
    let cell = (1.75 * scale).round().max(1.0) / scale;
    let origin = (((rect.center().to_vec2() - Vec2::splat(3.5 * cell)) * scale).round() / scale).to_pos2();
    if close {
        for i in 0..7 {
            for x in [i, 6 - i] {
                let pos = origin + vec2(x as f32, i as f32) * cell;
                painter.rect_filled(Rect::from_min_size(pos, Vec2::splat(cell)), 0.0, ink);
            }
        }
    } else {
        let pos = origin + vec2(0.0, 5.0 * cell);
        painter.rect_filled(Rect::from_min_size(pos, vec2(7.0 * cell, cell)), 0.0, ink);
    }
    response
}

fn logo(ui: &Ui, pal: Pal, drag: Rect, name: &str, icon: &impl Fn(usize, &Pal) -> Vec<u8>) {
    let ppp = ui.ctx().pixels_per_point();
    // Render at the physical size so the icon's pixels map 1:1 onto the screen.
    let px = (ICON_SIZE * ppp).round().max(1.0) as usize;
    let key = egui::Id::new(("pixel_ui_logo", px, pal.accent.to_array(), pal.weak.to_array(), pal.card.to_array()));
    let tex = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(key));
    let tex = tex.unwrap_or_else(|| {
        let img = egui::ColorImage::from_rgba_unmultiplied([px, px], &icon(px, &pal));
        let t = ui.ctx().load_texture("pixel_ui_logo", img, egui::TextureOptions::NEAREST);
        ui.ctx().data_mut(|d| d.insert_temp(key, t.clone()));
        t
    });
    let size = px as f32 / ppp;
    let center = drag.left_center() + vec2(14.0 + size / 2.0, 0.0);
    let min = ((center - Vec2::splat(size / 2.0)).to_vec2() * ppp).round() / ppp;
    let rect = Rect::from_min_size(min.to_pos2(), Vec2::splat(size));
    ui.painter().image(tex.id(), rect, Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE);
    ui.painter().text(rect.right_center() + vec2(9.0, 0.0), egui::Align2::LEFT_CENTER, name, title_font(22.0), pal.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{install_fonts, Colors};
    use egui::{Event, PointerButton, RawInput, ViewportCommand, ViewportId};

    #[test]
    fn caption_buttons_do_not_start_a_window_drag() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let pal = Pal::new(Colors::from_hex(false, [0x1a1716, 0x24201e, 0xf5efe9, 0xb3a79c, 0xff9646]));
        let draw = |events| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(960., 696.))), events, ..Default::default() };
            let output = ctx.run(input, |ctx| title_bar(ctx, pal, "Test", |s, _| vec![255; s * s * 4]));
            output.viewport_output[&ViewportId::ROOT].commands.clone()
        };
        draw(vec![]);
        for (x, expected) in [(938., ViewportCommand::Close), (894., ViewportCommand::Minimized(true)), (100., ViewportCommand::StartDrag)]
        {
            let pos = pos2(x, 18.);
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            let mut commands = draw(vec![Event::PointerMoved(pos), button(true)]);
            commands.extend(draw(vec![button(false)]));
            assert!(commands.contains(&expected), "{commands:?}");
            assert_eq!(commands.contains(&ViewportCommand::StartDrag), x == 100.);
        }
    }
}
