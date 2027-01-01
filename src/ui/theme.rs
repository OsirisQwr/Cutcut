//! Warna, huruf, dan ukuran untuk tema gelap dan terang.
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub video: Color32,
    pub audio: Color32,
    pub title: Color32,
    /// Lapisan penyesuaian di timeline.
    pub fx: Color32,
    /// Garis klip terpilih.
    pub chosen: Color32,
    pub danger: Color32,
    pub ok: Color32,
    pub stage: Color32,
}

const fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub const DARK: Palette = Palette {
    bg: c(0x0B0C0E),
    panel: c(0x1A1B1E),
    raised: c(0x292B2F),
    hover: c(0x36393E),
    line: c(0x2D2F34),
    text: c(0xEDEEF0),
    dim: c(0x9A9EA6),
    accent: c(0x2CC6D4),
    on_accent: c(0x03191C),
    video: c(0x1D5E6A),
    audio: c(0x2A4C8C),
    title: c(0x99562F),
    fx: c(0x69489C),
    chosen: c(0xFFFFFF),
    danger: c(0xFF6B6B),
    ok: c(0x5CCB95),
    stage: c(0x101113),
};
pub const LIGHT: Palette = Palette {
    bg: c(0xDDE0E4),
    panel: c(0xFBFBFC),
    raised: c(0xECEEF1),
    hover: c(0xDDE1E6),
    line: c(0xD3D7DC),
    text: c(0x1B1D20),
    dim: c(0x5C626B),
    accent: c(0x0A7480),
    on_accent: c(0xFFFFFF),
    video: c(0x9CD2DA),
    audio: c(0xA9C0EC),
    title: c(0xF0C4A3),
    fx: c(0xCFBBEE),
    chosen: c(0x073A40),
    danger: c(0xC22F2F),
    ok: c(0x1C7D50),
    stage: c(0xEDEFF2),
};

/// Jarak pada kisi 8 poin.
pub const S8: f32 = 8.0;
pub const S16: f32 = 16.0;
pub const S24: f32 = 24.0;
pub const S32: f32 = 32.0;
pub const S48: f32 = 48.0;

/// Warna menurut perannya, untuk beranda. Porsi 60-30-10: `surface` sebagai dasar,
/// `surface_raised` dan `border` untuk bidang, `accent` hanya untuk aksi utama dan keadaan aktif.
#[derive(Clone, Copy)]
pub struct Tokens {
    pub surface: Color32,
    pub surface_raised: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
}

pub fn tokens(ctx: &egui::Context) -> Tokens {
    let p = pal(ctx);
    let white = |a| Color32::from_rgba_unmultiplied(255, 255, 255, a);
    let [surface, surface_raised, border] = if ctx.theme() == Theme::Dark { [c(0x0F1012), white(12), white(28)] } else { [c(0xEEF1F4), white(165), Color32::from_black_alpha(20)] };
    Tokens { surface, surface_raised, border, text_primary: p.text, text_secondary: p.dim, accent: p.accent, on_accent: p.on_accent }
}

/// Lama gerak antarmuka beranda, dalam detik.
pub const MOTION: f32 = 0.18;

/// Bidang kaca: isi tembus pandang, garis tepi, dan kilau tipis di tepi atas.
/// `lift` 0..1 mengikuti sorotan; kartunya terangkat dan tepinya menguat.
pub fn glass(p: &egui::Painter, r: egui::Rect, radius: u8, t: Tokens, lift: f32) {
    let r = r.translate(egui::vec2(0.0, -2.0 * lift));
    if lift > 0.0 {
        let shadow = egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha((48.0 * lift) as u8) };
        p.add(shadow.as_shape(r, radius));
    }
    let radius = radius.max(22);
    p.rect_filled(r, radius, t.surface_raised);
    if lift > 0.0 {
        p.rect_filled(r, radius, t.surface_raised.gamma_multiply(0.6 * lift));
    }
    let edge = t.border.lerp_to_gamma(t.accent, 0.6 * lift);
    p.rect_stroke(r, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let shine = Color32::from_white_alpha(if p.ctx().theme() == Theme::Dark { 24 } else { 200 });
    p.hline(r.x_range().shrink(f32::from(radius)), r.top() + 1.0, Stroke::new(1.0, shine));
}

/// Pegas teredam: mengecil saat ditekan, lalu memantul melewati ukuran asal saat dilepas.
pub fn bounce(ctx: &egui::Context, id: egui::Id, down: bool) -> f32 {
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0) / 4.0;
    let target = if down { 0.86 } else { 1.0 };
    let (x, moving) = ctx.data_mut(|d| {
        let s = d.get_temp_mut_or(id.with("pegas"), (1.0_f32, 0.0_f32));
        for _ in 0..4 {
            s.1 += ((target - s.0) * 520.0 - s.1 * 16.0) * dt;
            s.0 += s.1 * dt;
        }
        let moving = (s.0 - target).abs() > 0.001 || s.1.abs() > 0.01;
        if !moving {
            *s = (target, 0.0);
        }
        (s.0, moving)
    });
    if moving {
        ctx.request_repaint();
    }
    x
}

/// Lensa kaca cair: bayangan, isi bening berwarna `tint`, pantulan di paruh atas, dan tepi terang.
pub fn lens(p: &egui::Painter, r: egui::Rect, radius: u8, tint: Color32) {
    let dark = p.ctx().theme() == Theme::Dark;
    let white = |a: u8| Color32::from_white_alpha(a);
    let shadow = egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if dark { 70 } else { 30 }) };
    p.add(shadow.as_shape(r, radius));
    p.rect_filled(r, radius, tint);
    let top = egui::Rect::from_min_max(r.min, egui::pos2(r.right(), r.top() + r.height() * 0.46)).shrink2(egui::vec2(3.0, 2.0));
    p.rect_filled(top, radius.saturating_sub(3), white(if dark { 10 } else { 70 }));
    p.rect_stroke(r, radius, Stroke::new(1.0, white(if dark { 46 } else { 210 })), egui::StrokeKind::Inside);
    p.hline(r.x_range().shrink(f32::from(radius).min(r.width() * 0.4)), r.top() + 1.0, Stroke::new(1.0, white(if dark { 90 } else { 255 })));
}

/// Isi lensa yang netral, mengikuti tema.
pub fn frost(ctx: &egui::Context) -> Color32 {
    Color32::from_white_alpha(if ctx.theme() == Theme::Dark { 18 } else { 120 })
}

/// Latar di balik kaca: dua pendar aksen yang lembut. Diam, agar tidak terus menggambar ulang.
pub fn backdrop(p: &egui::Painter, r: egui::Rect, t: Tokens) {
    p.rect_filled(r, 0, t.surface);
    for (x, y, size, strength) in [(0.12, 0.08, 0.55, 0.22), (0.92, 0.85, 0.65, 0.14)] {
        let at = r.lerp_inside(egui::vec2(x, y));
        let radius = size * r.width().max(r.height());
        let mut m = egui::Mesh::default();
        m.colored_vertex(at, t.accent.gamma_multiply(strength));
        for i in 0..=48 {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            m.colored_vertex(at + radius * egui::vec2(a.cos(), a.sin()), Color32::TRANSPARENT);
        }
        for i in 1..=48 {
            m.add_triangle(0, i, i + 1);
        }
        p.with_clip_rect(r).add(m);
    }
}

pub fn pal(ctx: &egui::Context) -> Palette {
    if ctx.theme() == Theme::Dark { DARK } else { LIGHT }
}

pub fn apply(ctx: &egui::Context, name: &str) {
    #[cfg(target_os = "android")]
    crate::sistem::light_bars(name == "light");
    ctx.set_theme(match name {
        "light" => ThemePreference::Light,
        "system" => ThemePreference::System,
        _ => ThemePreference::Dark,
    });
}

pub fn setup(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    for (name, font) in ["ui", "ui-bold"].into_iter().zip(crate::sistem::ui_fonts()) {
        if let Some((b, weight)) = font {
            let mut d = FontData::from_owned(b);
            if weight > 0.0 {
                d.tweak.coords.push(b"wght", weight);
            }
            f.font_data.insert(name.into(), Arc::new(d));
        }
    }
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    if f.font_data.contains_key("ui") {
        f.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into());
    }
    let mut bold = f.families[&FontFamily::Proportional].clone();
    if f.font_data.contains_key("ui-bold") {
        bold.insert(0, "ui-bold".into());
    }
    f.families.insert(FontFamily::Name("bold".into()), bold);
    ctx.set_fonts(f);

    for (theme, p) in [(Theme::Dark, DARK), (Theme::Light, LIGHT)] {
        ctx.style_mut_of(theme, |s| {
            s.text_styles = [
                (TextStyle::Small, FontId::proportional(11.5)),
                (TextStyle::Body, FontId::proportional(13.5)),
                (TextStyle::Button, FontId::proportional(13.5)),
                (TextStyle::Heading, FontId::new(18.0, FontFamily::Name("bold".into()))),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into();
            s.spacing.item_spacing = egui::vec2(8.0, 7.0);
            s.spacing.button_padding = egui::vec2(10.0, 5.0);
            s.spacing.interact_size.y = 26.0;
            s.spacing.slider_width = 130.0;
            s.spacing.combo_width = 90.0;
            let v = &mut s.visuals;
            v.panel_fill = p.panel;
            v.window_fill = p.panel;
            v.window_stroke = Stroke::new(1.0, p.line);
            v.extreme_bg_color = p.bg;
            v.faint_bg_color = p.raised;
            v.override_text_color = Some(p.text);
            v.hyperlink_color = p.accent;
            v.selection.bg_fill = p.accent.gamma_multiply(if theme == Theme::Dark { 0.45 } else { 0.28 });
            v.selection.stroke = Stroke::new(1.0, p.accent);
            v.window_corner_radius = CornerRadius::same(24);
            let w = &mut v.widgets;
            for (x, fill) in [(&mut w.noninteractive, p.panel), (&mut w.inactive, p.raised), (&mut w.hovered, p.hover), (&mut w.active, p.hover), (&mut w.open, p.hover)] {
                x.bg_fill = fill;
                x.weak_bg_fill = fill;
                x.corner_radius = CornerRadius::same(14);
                x.bg_stroke = Stroke::NONE;
                x.fg_stroke = Stroke::new(1.0, p.text);
                x.expansion = 0.0;
            }
            w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
            // Kotak centang dan rel slider: lebih kontras daripada tombol.
            w.inactive.bg_fill = if theme == Theme::Dark { c(0x4A4E56) } else { c(0xBFC5CD) };
            // Fokus papan ketik harus selalu terlihat.
            w.hovered.bg_stroke = Stroke::new(1.0, p.accent.gamma_multiply(0.6));
            w.active.bg_stroke = Stroke::new(1.5, p.accent);
        });
    }
}

/// Dialog di tengah layar dengan jarak tepi yang lega.
pub fn modal(ctx: &egui::Context, id: &str) -> egui::Modal {
    egui::Modal::new(egui::Id::unique(id)).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(20).corner_radius(24))
}

/// Lebar dialog, tidak pernah melebihi layar HP.
pub fn fit(ui: &mut egui::Ui, w: f32) {
    ui.set_width(w.min(ui.ctx().content_rect().width() - 56.0));
}

/// Tombol utama selebar panel.
pub fn wide(ui: &mut egui::Ui, on: bool, text: &str) -> bool {
    let c = pal(ui.ctx());
    let size = egui::vec2(ui.available_width(), 34.0);
    ui.add_enabled_ui(on, |ui| ui.add_sized(size, egui::Button::new(bold(text).color(c.on_accent)).fill(c.accent)).clicked()).inner
}

/// Panel bersudut bulat dengan celah tipis di sekelilingnya.
pub fn card(c: &Palette, inner: i8) -> egui::Frame {
    egui::Frame::new().fill(c.panel).corner_radius(20).outer_margin(2).inner_margin(inner)
}

/// Deretan tab teks dengan garis bawah pada yang aktif. Mengembalikan benar bila pilihan berubah.
pub fn tabs<T: PartialEq + Copy>(ui: &mut egui::Ui, items: &[(T, &str)], cur: &mut T, size: f32) -> bool {
    let c = pal(ui.ctx());
    let old = *cur;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(size * 0.9, 2.0);
        for (v, l) in items {
            let on = *cur == *v;
            let f = FontId::new(size, FontFamily::Name("bold".into()));
            let g = ui.painter().layout_no_wrap((*l).into(), f, Color32::PLACEHOLDER);
            let (r, resp) = ui.allocate_exact_size(g.size() + egui::vec2(0.0, 12.0), egui::Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, *l));
            let hot = on || resp.hovered() || resp.has_focus();
            ui.painter().galley(egui::pos2(r.left(), r.top() + 4.0), g, if hot { c.text } else { c.dim });
            if on || resp.has_focus() {
                ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 2.0), r.max), 1, c.accent);
            }
            if resp.clicked() {
                *cur = *v;
            }
        }
    });
    old != *cur
}
/// Pilihan bersegmen di dalam satu kotak, untuk sub-halaman.
pub fn segments<T: PartialEq + Copy>(ui: &mut egui::Ui, items: &[(T, &str)], cur: &mut T) -> bool {
    let c = pal(ui.ctx());
    let old = *cur;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(egui::vec2(w, 28.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 6, c.raised);
    let one = w / items.len() as f32;
    for (i, (v, l)) in items.iter().enumerate() {
        let b = egui::Rect::from_min_size(r.min + egui::vec2(one * i as f32, 0.0), egui::vec2(one, 28.0)).shrink(2.0);
        let resp = ui.interact(b, ui.scope_id().with(("segmen", *l)), egui::Sense::click());
        let on = *cur == *v;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, *l));
        if on || resp.hovered() {
            ui.painter().rect_filled(b, 5, if on { c.panel } else { c.hover });
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(b, 5, Stroke::new(1.5, c.accent), egui::StrokeKind::Inside);
        }
        ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, *l, FontId::proportional(12.0), if on { c.text } else { c.dim });
        if resp.clicked() {
            *cur = *v;
        }
    }
    old != *cur
}
/// Ukuran tombol ikon: lebih besar di layar sentuh.
pub fn finger(ui: &egui::Ui) -> egui::Vec2 {
    if ui.spacing().interact_size.y > 30.0 { egui::vec2(38.0, 36.0) } else { egui::vec2(28.0, 26.0) }
}
/// Tombol ikon tanpa bingkai.
pub fn icon_btn(ui: &mut egui::Ui, on: bool, icon: &str, name: &str, tip: &str) -> bool {
    let r = ui.add_enabled(on, egui::Button::new(egui::RichText::new(icon).size(17.0)).fill(Color32::TRANSPARENT).min_size(finger(ui)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, name));
    let s = bounce(ui.ctx(), r.id, r.is_pointer_button_down_on());
    if (s - 1.0).abs() > 0.004 {
        let size = r.rect.size() * (2.0 - s);
        lens(ui.painter(), egui::Rect::from_center_size(r.rect.center(), size), 18, frost(ui.ctx()));
    }
    r.on_hover_text(if tip.is_empty() { name.to_string() } else { format!("{name} ({tip})") }).clicked()
}

pub fn bold(t: impl Into<String>) -> egui::RichText {
    egui::RichText::new(t).family(FontFamily::Name("bold".into()))
}

/// Di dalam area gulir: saat papan ketik HP muncul, kolom yang sedang diisi digulir ke tempat yang terlihat.
pub fn reveal(ui: &egui::Ui) {
    if !crate::sistem::PONSEL {
        return;
    }
    let ctx = ui.ctx();
    let id = egui::Id::unique("tinggi-layar");
    let (h, now) = (ctx.content_rect().height(), ctx.input(|i| i.time));
    let (old, at) = ctx.data(|d| d.get_temp::<(f32, f64)>(id)).unwrap_or((h, -9.0));
    let at = if old == h { at } else { now };
    ctx.data_mut(|d| d.insert_temp(id, (h, at)));
    if now - at < 0.6
        && let Some(r) = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f))
    {
        ui.scroll_to_rect(r.rect.expand(10.0), None);
        ctx.request_repaint();
    }
}
