//! First-party DesignStrike and approved PWDS artwork for the welcome screen and About panel.

use egui::{Color32, Rect, TextureHandle, TextureOptions, pos2, vec2};

/// Original DesignStrike editorial-D product mark (128x128 RGBA PNG).
pub const APP_MARK_PNG: &[u8] = include_bytes!("../../../assets/branding/DesignStrike-128.png");

/// Approved PWDS publisher mark (from `assets/branding/PWDS-logo.png`, separate owner terms).
const PWDS_MARK_PNG: &[u8] = include_bytes!("../../../assets/branding/PWDS-logo.png");

fn cached_pixmap_texture(ctx: &egui::Context, id_salt: &'static str, png: &[u8]) -> Option<TextureHandle> {
    let id = egui::Id::unique(id_salt);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let pm = designcraft_render::decode_pixmap(png)?;
    let size = [usize::from(pm.width()), usize::from(pm.height())];
    let pixels = egui::ColorImage::from_rgba_premultiplied(size, pm.data_as_u8_slice());
    let texture = crate::widgets::load_texture(ctx, id_salt, pixels, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

/// Paint the DesignStrike product mark into `rect` (preserving aspect ratio).
pub fn paint_app_mark_in(ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
    if let Some(texture) = cached_pixmap_texture(ctx, "designstrike-app-mark", APP_MARK_PNG) {
        let side = rect.width().min(rect.height());
        let r = Rect::from_center_size(rect.center(), vec2(side, side));
        painter.image(texture.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// Decodes `png` as a monochrome ink texture in `ink` (preserving exact source alpha), cached by `id_salt`.
fn cached_tinted_pixmap_texture(ctx: &egui::Context, id_salt: &'static str, png: &[u8], ink: Color32) -> Option<TextureHandle> {
    let id = egui::Id::unique((id_salt, ink.to_array()));
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let pm = designcraft_render::decode_pixmap(png)?;
    let size = [usize::from(pm.width()), usize::from(pm.height())];
    let src = pm.data_as_u8_slice();
    let mut recolored = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        let a = px[3];
        if a == 0 {
            recolored.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            // Premultiply target ink by original alpha so edges stay crisp and anti-aliased.
            let mul = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
            recolored.extend_from_slice(&[mul(ink.r()), mul(ink.g()), mul(ink.b()), a]);
        }
    }
    let pixels = egui::ColorImage::from_rgba_premultiplied(size, &recolored);
    let texture = crate::widgets::load_texture(ctx, id_salt, pixels, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

/// Paint the approved PWDS publisher mark integrated cleanly with the active dark or light theme
/// (zero blinding white rectangle in dark mode).
pub fn paint_pwds_mark_in(ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
    let t = crate::theme::Tokens::get(ctx);
    let badge_fill = if t.dark { t.panel } else { Color32::from_rgb(0xFA, 0xF9, 0xF6) };
    painter.rect_filled(rect, 6.0, badge_fill);
    painter.rect_stroke(rect, 6.0, egui::Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    let texture = if t.dark {
        cached_tinted_pixmap_texture(ctx, "designstrike-pwds-mark-dark", PWDS_MARK_PNG, t.text_strong)
    } else {
        cached_pixmap_texture(ctx, "designstrike-pwds-mark", PWDS_MARK_PNG)
    };
    if let Some(texture) = texture {
        let tex_size = texture.size_vec2();
        let pad = (rect.width().min(rect.height()) * 0.14).clamp(5.0, 12.0);
        let inner = rect.shrink(pad);
        if tex_size.x > 0.0 && tex_size.y > 0.0 && inner.width() > 0.0 && inner.height() > 0.0 {
            let scale = (inner.width() / tex_size.x).min(inner.height() / tex_size.y);
            let r = Rect::from_center_size(inner.center(), tex_size * scale);
            painter.image(texture.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
}
