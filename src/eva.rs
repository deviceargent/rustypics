//! Tema EVA: lenguaje visual "original" (broadcast 1995) de EVA-UI,
//! reimplementado en egui sin dependencias. Tokens de la documentación
//! pública https://www.ff.bio/ui/evangelion/docs/theming.
//! No es la librería (React/shadcn): solo paleta + íconos vectoriales
//! dibujados con el `Painter`, para no meter WebView ni deps nuevas.

use egui::{Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

// ---- Tokens EVA "original" (valores de la documentación) ----
pub const BG: Color32 = Color32::from_rgb(0x06, 0x04, 0x05);
pub const SURFACE: Color32 = Color32::from_rgb(0x0b, 0x06, 0x07);
pub const SURFACE_2: Color32 = Color32::from_rgb(0x12, 0x09, 0x0a);
pub const ACCENT: Color32 = Color32::from_rgb(0xf0, 0x87, 0x24); // ámbar
pub const INK_ON_ACCENT: Color32 = Color32::from_rgb(0x06, 0x04, 0x05);
pub const INK: Color32 = Color32::from_rgb(0xf4, 0xe8, 0xdc);
pub const MINT: Color32 = Color32::from_rgb(0x5e, 0xe3, 0x9b);
pub const ALERT: Color32 = Color32::from_rgb(0xe3, 0x1c, 0x18); // vermeil
pub const ALERT_LIFT: Color32 = Color32::from_rgb(0x4a, 0x07, 0x00);
pub const BLUE: Color32 = Color32::from_rgb(0x4c, 0x96, 0xff);

pub fn border() -> Color32 {
    Color32::from_rgba_unmultiplied(0xf0, 0x87, 0x24, 128)
}
pub fn border_soft() -> Color32 {
    Color32::from_rgba_unmultiplied(0xf0, 0x87, 0x24, 61)
}
pub fn muted() -> Color32 {
    Color32::from_rgba_unmultiplied(0xf4, 0xe8, 0xdc, 158)
}

/// Fuente de lectura estilo telemetría (monoespaciada, sin fuentes externas).
pub fn readout(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Aplica los `Visuals` globales del tema: ventanas, diálogos y botones.
pub fn apply_visuals(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.window_fill = SURFACE;
    v.panel_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, border());
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    v.widgets.noninteractive.bg_fill = SURFACE_2;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border_soft());
    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, border_soft());
    v.widgets.hovered.bg_fill = SURFACE_2;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, border());
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.open.bg_fill = SURFACE_2;
    v.widgets.open.bg_stroke = Stroke::new(1.0, border());
    v.selection.bg_fill = ACCENT;
    v.hyperlink_color = ACCENT;
    v.extreme_bg_color = BG;
    ctx.set_visuals(v);
}

// ---- Íconos vectoriales EVA ----

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Open,
    ZoomOut,
    ZoomIn,
    Fit,
    Prev,
    Next,
    Play,
    Pause,
    RotateCcw,
    RotateCw,
    Delete,
    Wallpaper,
    Gear,
}

fn main_color(icon: Icon, enabled: bool) -> Color32 {
    if !enabled {
        return Color32::from_gray(72);
    }
    match icon {
        Icon::Play | Icon::Pause => MINT,
        Icon::Delete => ALERT,
        Icon::ZoomIn | Icon::ZoomOut | Icon::Wallpaper => BLUE,
        _ => ACCENT,
    }
}

fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}

fn poly(p: &Painter, pts: &[Pos2], w: f32, c: Color32) {
    for wnd in pts.windows(2) {
        line(p, wnd[0], wnd[1], w, c);
    }
}

fn arc(p: &Painter, c: Pos2, r: f32, a0: f32, a1: f32, w: f32, col: Color32) {
    let n = 20usize.max(((a1 - a0).abs() / (std::f32::consts::PI / 24.0)) as usize);
    let mut prev = c + Vec2::new(a0.cos(), a0.sin()) * r;
    for i in 1..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let cur = c + Vec2::new(a.cos(), a.sin()) * r;
        line(p, prev, cur, w, col);
        prev = cur;
    }
}

fn fill_poly(p: &Painter, pts: &[Pos2], c: Color32) {
    p.add(Shape::convex_polygon(pts.to_vec(), c, Stroke::NONE));
}

fn rect_fill(p: &Painter, c: Pos2, half: Vec2, col: Color32) {
    p.rect_filled(
        Rect::from_center_size(c, half * 2.0),
        egui::CornerRadius::ZERO,
        col,
    );
}

fn pt(c: Pos2, r: f32, x: f32, y: f32) -> Pos2 {
    c + Vec2::new(x * r, y * r)
}

/// Dibuja el ícono centrado en `rect`. Con `glow` la pasada es ancha y
/// tenue (halación); sin él, la traza nítida. Dos pasadas = halo + filo.
pub fn draw_icon(p: &Painter, icon: Icon, rect: Rect, enabled: bool, hovered: bool) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5 * 0.82;
    let col = main_color(icon, enabled);
    if !enabled {
        draw_shape(p, icon, c, r, 2.0, col, false);
        return;
    }
    let glow = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 90);
    draw_shape(p, icon, c, r, if hovered { 4.6 } else { 4.0 }, glow, true);
    draw_shape(p, icon, c, r, if hovered { 2.4 } else { 2.0 }, col, false);
}

fn draw_shape(p: &Painter, icon: Icon, c: Pos2, r: f32, w: f32, col: Color32, glow: bool) {
    let fill = if glow {
        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 80)
    } else {
        col
    };
    match icon {
        // Carpeta angulosa con pestaña.
        Icon::Open => {
            poly(
                p,
                &[pt(c, r, -0.9, -0.35), pt(c, r, -0.9, -0.6), pt(c, r, -0.35, -0.6), pt(c, r, -0.2, -0.35)],
                w,
                col,
            );
            poly(
                p,
                &[pt(c, r, -0.9, -0.35), pt(c, r, -0.9, 0.6), pt(c, r, 0.9, 0.6), pt(c, r, 0.9, -0.35)],
                w,
                col,
            );
        }
        // Lupa con cruz o menos.
        Icon::ZoomIn | Icon::ZoomOut => {
            let lc = pt(c, r, -0.15, -0.15);
            p.circle_stroke(lc, r * 0.52, Stroke::new(w, col));
            line(p, pt(c, r, 0.22, 0.22), pt(c, r, 0.85, 0.85), w * 1.3, col);
            if matches!(icon, Icon::ZoomIn) {
                line(p, pt(c, r, -0.42, -0.15), pt(c, r, 0.12, -0.15), w, col);
                line(p, pt(c, r, -0.15, -0.42), pt(c, r, -0.15, 0.12), w, col);
            } else {
                line(p, pt(c, r, -0.42, -0.15), pt(c, r, 0.12, -0.15), w, col);
            }
        }
        // Cuatro esquinas de encuadre (estilo telemetría).
        Icon::Fit => {
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                poly(
                    p,
                    &[
                        pt(c, r, sx * 0.85, sy * 0.38),
                        pt(c, r, sx * 0.85, sy * 0.85),
                        pt(c, r, sx * 0.38, sy * 0.85),
                    ],
                    w,
                    col,
                );
            }
        }
        // Chevrones dobles.
        Icon::Prev | Icon::Next => {
            let d = if matches!(icon, Icon::Prev) { -1.0 } else { 1.0 };
            for off in [-0.3_f32, 0.3] {
                poly(
                    p,
                    &[
                        pt(c, r, d * 0.15 + off, -0.7),
                        pt(c, r, d * (-0.5) + off, 0.0),
                        pt(c, r, d * 0.15 + off, 0.7),
                    ],
                    w,
                    col,
                );
            }
        }
        Icon::Play => {
            fill_poly(
                p,
                &[pt(c, r, -0.45, -0.7), pt(c, r, -0.45, 0.7), pt(c, r, 0.78, 0.0)],
                fill,
            );
        }
        Icon::Pause => {
            rect_fill(p, pt(c, r, -0.32, 0.0), Vec2::new(r * 0.2, r * 0.7), fill);
            rect_fill(p, pt(c, r, 0.32, 0.0), Vec2::new(r * 0.2, r * 0.7), fill);
        }
        // Arco de 270° con punta tangencial.
        Icon::RotateCcw | Icon::RotateCw => {
            let a0 = 0.9_f32;
            let cw = matches!(icon, Icon::RotateCw);
            let a1 = if cw { a0 + 1.5 * std::f32::consts::PI } else { a0 - 1.5 * std::f32::consts::PI };
            arc(p, c, r * 0.68, a0, a1, w, col);
            let dir = if cw {
                Vec2::new(-a0.sin(), a0.cos())
            } else {
                Vec2::new(a0.sin(), -a0.cos())
            };
            let rad = Vec2::new(a0.cos(), a0.sin());
            let tip = c + rad * r * 0.68;
            let base = tip + dir * r * 0.42;
            fill_poly(
                p,
                &[tip, base + rad * r * 0.24, base - rad * r * 0.24],
                fill,
            );
        }
        // Papelera: tapa, asas y cuerpo con líneas verticales.
        Icon::Delete => {
            line(p, pt(c, r, -0.7, -0.5), pt(c, r, 0.7, -0.5), w, col);
            poly(p, &[pt(c, r, -0.5, -0.5), pt(c, r, -0.35, -0.68)], w, col);
            poly(p, &[pt(c, r, 0.5, -0.5), pt(c, r, 0.35, -0.68)], w, col);
            poly(
                p,
                &[
                    pt(c, r, -0.6, -0.32),
                    pt(c, r, -0.45, 0.72),
                    pt(c, r, 0.45, 0.72),
                    pt(c, r, 0.6, -0.32),
                ],
                w,
                col,
            );
            for x in [-0.28_f32, 0.0, 0.28] {
                line(p, pt(c, r, x, -0.32), pt(c, r, x, 0.55), w * 0.7, col);
            }
        }
        // Paisaje enmarcado: sol + montaña.
        Icon::Wallpaper => {
            poly(
                p,
                &[
                    pt(c, r, -0.85, -0.6),
                    pt(c, r, -0.85, 0.6),
                    pt(c, r, 0.85, 0.6),
                    pt(c, r, 0.85, -0.6),
                ],
                w,
                col,
            );
            p.circle_stroke(pt(c, r, -0.35, -0.22), r * 0.22, Stroke::new(w, col));
            poly(
                p,
                &[
                    pt(c, r, -0.85, 0.6),
                    pt(c, r, -0.1, -0.05),
                    pt(c, r, 0.25, 0.3),
                    pt(c, r, 0.5, 0.05),
                    pt(c, r, 0.85, 0.38),
                ],
                w,
                col,
            );
        }
        // Tuerca hexagonal con radios.
        Icon::Gear => {
            let mut hex = Vec::with_capacity(6);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::PI / 3.0 - std::f32::consts::FRAC_PI_2;
                hex.push(c + Vec2::new(a.cos(), a.sin()) * r * 0.88);
            }
            poly(p, &hex, w, col);
            line(p, *hex.last().unwrap(), *hex.first().unwrap(), w, col);
            p.circle_stroke(c, r * 0.38, Stroke::new(w, col));
            for v in &hex {
                let inner = c + (*v - c).normalized() * r * 0.38;
                line(p, inner, *v, w * 0.7, col);
            }
        }
    }
}
