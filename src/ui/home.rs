//! Beranda: proyek di perangkat ini, cloud, dan sampah. Di Windows menunya di samping, di HP di bawah.
use super::cloud::Shelf;
use super::theme::{MOTION, S8, S16, S32, S48, backdrop, bold, fit, glass, modal, pal, tokens};
use super::{App, Msg, Want, clock, ponsel};
use crate::model::{Project, TPS, ticks};
use crate::sistem::PERANGKAT;
use crate::store::{self, Entry, cover_path};
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, TextureHandle, pos2, vec2};
use egui_phosphor::regular as ic;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

/// Sampul proyek yang sudah dimuat, dan yang pembuatannya pernah dicoba.
#[derive(Default)]
pub(crate) struct Covers {
    loaded: HashMap<PathBuf, Option<TextureHandle>>,
    tried: HashSet<String>,
    busy: bool,
}
impl Covers {
    pub fn clear(&mut self) {
        self.loaded.clear();
    }
    fn get(&mut self, ctx: &egui::Context, p: PathBuf) -> Option<TextureHandle> {
        self.loaded
            .entry(p)
            .or_insert_with_key(|p| {
                let b = std::fs::read(p).ok().filter(|b| b.len() < 1 << 20)?;
                let i = image::load_from_memory_with_format(&b, image::ImageFormat::Jpeg).ok()?.into_rgba8();
                Some(ctx.load_texture("sampul", egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), egui::TextureOptions::LINEAR))
            })
            .clone()
    }
}
/// Gambar satu waktu proyek menjadi JPEG kecil.
fn make_cover(p: &Project, lib: &Arc<crate::media::Library>, out: &Path) -> anyhow::Result<()> {
    let at = (TPS / 2).min(p.duration() - 1);
    let go = Default::default();
    for l in crate::scene::evaluate(p, at, None) {
        if let crate::scene::Source::Media { media, .. } = &l.source {
            anyhow::ensure!(Path::new(&media.path).exists(), "File media hilang");
            lib.wait_ready(&lib.asset(media), &go)?;
        }
    }
    let (w, h) = p.ratio.size(360);
    let b = crate::export::Renderer::new(p, lib, w, h)?.still(at)?;
    let i = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w, h, b).ok_or_else(|| anyhow::anyhow!("Gambar kosong"))?).thumbnail(400, 400).into_rgb8();
    let mut jpg = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 82).encode_image(&i)?;
    std::fs::create_dir_all(out.parent().unwrap())?;
    store::write_atomic(out, &jpg)
}

/// Sampul cepat untuk proyek yang belum pernah dibuka di sini: satu gambar dari video pertamanya,
/// tanpa menyiapkan pratinjau seluruh medianya.
fn quick_cover(p: &Project, out: &Path) -> anyhow::Result<()> {
    let at = (TPS / 2).min(p.duration() - 1);
    let (path, t) = crate::scene::evaluate(p, at, None)
        .into_iter()
        .find_map(|l| if let crate::scene::Source::Media { media, time } = l.source { Some((media.path.clone(), if media.kind == crate::model::MediaKind::Image { 0 } else { time })) } else { None })
        .ok_or_else(|| anyhow::anyhow!("Tidak ada gambar"))?;
    std::fs::create_dir_all(out.parent().unwrap())?;
    let tmp = out.with_extension("sementara.jpg");
    let s = crate::media::tool("ffmpeg")?.args(["-v", "error", "-y", "-ss", &format!("{:.3}", crate::model::secs(t)), "-i"]).arg(&path).args(["-frames:v", "1", "-vf", "scale=400:400:force_original_aspect_ratio=decrease", "-q:v", "4"]).arg(&tmp).output()?;
    let r = if s.status.success() { std::fs::rename(&tmp, out).map_err(Into::into) } else { Err(anyhow::anyhow!("Sampul gagal dibuat")) };
    let _ = std::fs::remove_file(&tmp);
    r
}

/// Dialog kecil di beranda.
pub(crate) enum Prompt {
    Rename(Entry, String),
    /// Hapus permanen; tanpa isi berarti seluruh sampah.
    Purge(Option<Entry>),
}

pub(crate) fn ago(t: SystemTime) -> String {
    let s = t.elapsed().map_or(0, |d| d.as_secs());
    match s {
        0..60 => "baru saja".into(),
        60..3600 => format!("{} menit lalu", s / 60),
        3600..86400 => format!("{} jam lalu", s / 3600),
        _ => format!("{} hari lalu", s / 86400),
    }
}

/// Gambar yang memenuhi bingkai bersudut bulat; tepinya terpotong, bentuknya tidak berubah.
pub(crate) fn fill_cover(p: &egui::Painter, r: Rect, radius: f32, t: &TextureHandle) {
    let [w, h] = t.resolution().map(|v| v as f32);
    let k = (r.width() / w).max(r.height() / h);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(r.width() / (w * k), r.height() / (h * k)));
    p.add(egui::epaint::RectShape::filled(r, radius, Color32::WHITE).with_texture(t.id(), uv));
}

/// Isi satu kartu proyek.
pub(crate) struct Card<'a> {
    pub name: &'a str,
    pub about: String,
    pub badge: String,
    pub cover: Option<TextureHandle>,
}
/// Kartu di komputer, baris di HP. `tools` menggambar tombolnya. Benar bila kartunya ditekan.
pub(crate) fn card(ui: &mut egui::Ui, small: bool, w: f32, k: Card, tools: impl FnOnce(&mut egui::Ui)) -> bool {
    let c = pal(ui.ctx());
    let art = if small { vec2(96.0, 60.0) } else { vec2(w, (w * 0.78).round()) };
    let size = if small { vec2(w, 76.0) } else { vec2(w, art.y + 44.0) };
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Proyek {}", k.name)));
    let hot = resp.hovered() || resp.has_focus();
    let p = ui.painter().clone();
    let lift = ui.ctx().animate_bool_with_time(resp.id, hot, MOTION);
    if small || lift > 0.0 {
        glass(&p, r, 16, tokens(ui.ctx()), lift);
    }
    let a = if small { Rect::from_min_size(r.min + vec2(8.0, 8.0), art) } else { Rect::from_min_size(r.min, art) };
    p.rect_filled(a, 8, c.stage);
    match &k.cover {
        Some(t) => {
            fill_cover(&p, a, 8.0, t);
        }
        None => {
            p.text(a.center(), Align2::CENTER_CENTER, ic::FILM_STRIP, FontId::proportional(if small { 24.0 } else { 34.0 }), c.dim);
        }
    }
    if !k.badge.is_empty() {
        let g = p.layout_no_wrap(k.badge, FontId::proportional(11.0), Color32::WHITE);
        let b = Rect::from_min_size(a.right_bottom() - g.size() - vec2(12.0, 8.0), g.size() + vec2(8.0, 4.0));
        p.rect_filled(b, 4, Color32::from_black_alpha(170));
        p.galley(b.min + vec2(4.0, 2.0), g, Color32::WHITE);
    }
    if resp.has_focus() {
        p.rect_stroke(r, 10, egui::Stroke::new(1.5, c.accent), egui::StrokeKind::Inside);
    }
    let name = |ui: &mut egui::Ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.add_space(if small { 6.0 } else { 0.0 });
            ui.add(egui::Label::new(bold(k.name).size(if small { 14.5 } else { 13.5 })).truncate().selectable(false));
            ui.add(egui::Label::new(RichText::new(&k.about).color(c.dim).small()).truncate().selectable(false));
        });
    };
    if small {
        let text = Rect::from_min_max(pos2(a.right() + 12.0, r.top() + 8.0), r.max - vec2(8.0, 8.0));
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(text).layout(egui::Layout::right_to_left(egui::Align::Center)));
        ui.spacing_mut().item_spacing.x = 8.0;
        tools(ui);
        name(ui);
    } else {
        // Di komputer tombolnya berada di atas sampul.
        let top = Rect::from_min_size(a.min + vec2(S8, S8), vec2(a.width() - S16, 44.0));
        let bar = &mut ui.new_child(egui::UiBuilder::new().max_rect(top).layout(egui::Layout::right_to_left(egui::Align::Center)));
        bar.spacing_mut().item_spacing.x = S8;
        bar.spacing_mut().interact_size = vec2(44.0, 44.0);
        tools(bar);
        name(&mut ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left() + 4.0, a.bottom() + 5.0), r.max - vec2(4.0, 0.0)))));
    }
    resp.clicked()
}
/// Susun kartu dalam kisi di komputer atau daftar di HP.
fn columns(width: f32) -> usize {
    ((width + S16) / (164.0 + S16)).floor().max(1.0) as usize
}
pub(crate) fn grid<T>(ui: &mut egui::Ui, small: bool, items: &[T], mut each: impl FnMut(&mut egui::Ui, f32, &T)) {
    let gap = if small { S8 } else { S16 };
    ui.spacing_mut().item_spacing = vec2(gap, gap);
    let all = ui.available_width() - 6.0;
    let n = if small { 1 } else { columns(all) };
    let w = (all - gap * (n as f32 - 1.0)) / n as f32;
    for row in items.chunks(n) {
        ui.horizontal(|ui| row.iter().for_each(|i| each(ui, w, i)));
    }
}

impl App {
    pub(crate) fn cover(&mut self, ctx: &egui::Context, p: PathBuf) -> Option<TextureHandle> {
        self.covers.get(ctx, p)
    }
    /// Sampul dibuat di latar, satu per satu, hanya untuk proyek yang belum punya.
    fn next_cover(&mut self) {
        if self.covers.busy || self.in_project || self.export.running() {
            return;
        }
        let e = self.entries.iter().find(|e| e.clips > 0 && !self.covers.tried.contains(&e.id) && !cover_path(&self.data, &e.id).exists());
        let Some(id) = e.map(|e| e.id.clone()) else { return };
        if let Ok(p) = self.store.load(&id) {
            self.draw_cover(Arc::new(p), false);
        } else {
            self.covers.tried.insert(id);
        }
    }
    /// `full`: gambar persis seperti hasil ekspor; medianya harus sudah terbuka.
    pub(crate) fn draw_cover(&mut self, p: Arc<Project>, full: bool) {
        if p.duration() == 0 || self.covers.busy {
            return;
        }
        self.covers.tried.insert(p.id.clone());
        self.covers.busy = true;
        let (lib, tx, out) = (self.lib.clone(), self.tx.clone(), cover_path(&self.data, &p.id));
        std::thread::spawn(move || {
            // Tanpa sampul, kartunya memakai ikon; itu bukan galat bagi pengguna.
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if full { make_cover(&p, &lib, &out) } else { quick_cover(&p, &out) }));
            let _ = tx.send(Msg::Cover(true));
            lib.ping();
        });
    }
    pub(crate) fn covered(&mut self, made: bool) {
        self.covers.busy &= !made;
        self.covers.clear();
    }

    pub(crate) fn home(&mut self, ui: &mut egui::Ui) {
        self.next_cover();
        let t = tokens(ui.ctx());
        let small = self.small;
        let shelf = self.awan.shelf;
        backdrop(ui.painter(), ui.max_rect(), t);
        if small {
            ponsel::touch(ui);
            egui::Panel::bottom("beranda-menu").exact_size(64.0).show_separator_line(false).frame(egui::Frame::new().fill(t.surface_raised)).show(ui, |ui| self.home_tabs(ui));
            #[cfg(target_os = "android")]
            self.bars(self.settings.theme != "light");
            self.home_top(ui);
        } else {
            egui::Panel::left("beranda-samping").exact_size(208.0).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(t.surface_raised).inner_margin(S16 as i8)).show(ui, |ui| self.home_side(ui));
        }
        // Beranda mengatur tepinya sendiri agar ikut tergulir.
        let margin = match shelf {
            Shelf::Here => 0.0,
            _ if small => S16,
            _ => S32,
        };
        egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(margin as i8)).show(ui, |ui| {
            // Target sentuh minimal 44 pt di seluruh beranda.
            ui.spacing_mut().interact_size = vec2(44.0, 44.0);
            ui.spacing_mut().button_padding = vec2(S16, S8);
            // Halaman baru muncul perlahan sambil naik sedikit.
            let now = ui.input(|i| i.time);
            let id = egui::Id::unique("halaman-masuk");
            let (was, since) = ui.data(|d| d.get_temp::<(Shelf, f64)>(id)).filter(|v| v.0 == shelf).unwrap_or((shelf, now));
            ui.data_mut(|d| d.insert_temp(id, (was, since)));
            let k = ((now - since) as f32 / (MOTION * 1.5)).clamp(0.0, 1.0);
            let k = 1.0 - (1.0 - k).powi(3);
            if k < 1.0 {
                ui.ctx().request_repaint();
                ui.multiply_opacity(k);
                ui.add_space(S16 * (1.0 - k));
            }
            match shelf {
                Shelf::Here => self.front(ui),
                Shelf::All => {
                    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.project_list(ui, false));
                }
                Shelf::Lab => self.lab_shelf(ui),
                Shelf::Cloud => self.cloud_shelf(ui),
                Shelf::Trash => self.trash_shelf(ui),
                Shelf::Me => self.me_shelf(ui),
            }
        });
    }
    /// Ikon bilah status HP: terang di atas gambar malam dan tema gelap.
    #[cfg(target_os = "android")]
    pub(crate) fn bars(&mut self, light_icons: bool) {
        if self.light_icons != Some(light_icons) {
            self.light_icons = Some(light_icons);
            crate::sistem::light_bars(!light_icons);
        }
    }

    /// Bilah atas HP.
    fn home_top(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(S16 as i8, S8 as i8));
        egui::Panel::top("beranda-atas").exact_size(64.0).show_separator_line(false).frame(frame).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(egui::Image::new((self.logo.id(), vec2(24.0, 24.0))));
                ui.label(bold("CanCut").size(16.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.gear(ui);
                    self.update_pill(ui);
                    self.job_status(ui);
                });
            });
        });
    }

    pub(crate) fn go(&mut self, s: Shelf) {
        self.awan.shelf = s;
        self.search.clear();
        if s == Shelf::Trash {
            self.trash = self.store.trash();
        }
        if s == Shelf::Cloud {
            self.cloud_list();
        }
    }
    pub(crate) fn open_entry(&mut self, id: &str) {
        match self.store.load(id) {
            Ok(p) => self.open(p),
            Err(x) => self.fail(format!("{x:#}")),
        }
    }

    /// Judul "Proyek", tombolnya, dan kartu proyek. Di beranda (`home`) hanya yang terbaru.
    pub(crate) fn project_list(&mut self, ui: &mut egui::Ui, home: bool) {
        let c = pal(ui.ctx());
        let small = self.small;
        ui.horizontal(|ui| {
            ui.label(bold("Proyek").size(16.0));
            ui.label(RichText::new(self.entries.len().to_string()).color(c.dim));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if small && !home && ui.button(format!("{} Buka file", ic::FOLDER_OPEN)).clicked() {
                    self.ask(Want::Project);
                }
                if !small && !self.entries.is_empty() {
                    let list = self.settings.list_view;
                    let r = ui.add(egui::Button::new(RichText::new(if list { ic::SQUARES_FOUR } else { ic::LIST }).size(24.0)).frame(false));
                    let l = if list { "Tampilkan sebagai kisi" } else { "Tampilkan sebagai daftar" };
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, l));
                    if r.on_hover_text(l).clicked() {
                        self.settings.list_view = !list;
                        self.save_settings();
                    }
                }
                if self.entries.len() > 6 || !self.search.is_empty() {
                    let w = ui.available_width().min(192.0) - S8;
                    let r = ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(w).min_size(vec2(w, 44.0)).align(egui::Align2::LEFT_CENTER).background_color(c.panel).hint_text("Cari proyek"));
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Nama yang dicari"));
                }
            });
        });
        if self.entries.is_empty() {
            ui.label(RichText::new("Belum ada proyek").color(c.dim));
            if !small {
                ui.label(RichText::new("Proyek baru akan muncul di sini. Anda juga bisa menarik video ke jendela ini.").color(c.dim).small());
            }
            return;
        }
        ui.add_space(2.0);
        let find = self.search.trim().to_lowercase();
        let entries: Vec<Entry> = self.entries.iter().filter(|e| find.is_empty() || e.name.to_lowercase().contains(&find)).cloned().collect();
        if entries.is_empty() {
            ui.label(RichText::new("Tidak ada proyek dengan nama itu.").color(c.dim));
        }
        let rows = small || self.settings.list_view;
        // Di beranda cukup yang terbaru: dua baris kartu di komputer, tiga proyek di HP.
        let most = if !home || !find.is_empty() {
            usize::MAX
        } else if small {
            3
        } else if rows {
            6
        } else {
            2 * columns(ui.available_width() - 6.0)
        };
        grid(ui, rows, &entries[..entries.len().min(most)], |ui, w, e| {
            let k = Card { name: &e.name, about: format!("{} klip · {}", e.clips, ago(e.modified)), badge: clock(ticks(e.seconds)), cover: self.cover(ui.ctx(), cover_path(&self.data, &e.id)) };
            if card(ui, rows, w, k, |ui| self.project_tools(ui, e)) {
                self.open_entry(&e.id);
            }
        });
        if home && (small || entries.len() > most) {
            let r = ui.button("Semua proyek");
            if r.clicked() {
                self.go(Shelf::All);
            }
        }
    }
    fn project_tools(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let r = ui.menu_button(ic::DOTS_THREE, |ui| {
            if self.small {
                ponsel::touch(ui);
            }
            let item = |ui: &mut egui::Ui, icon: &str, l: &str| ui.button(format!("{icon}  {l}")).clicked();
            if item(ui, ic::PENCIL_SIMPLE, "Ganti nama") {
                self.prompt = Some(Prompt::Rename(e.clone(), e.name.clone()));
            }
            if item(ui, ic::COPY, "Gandakan") {
                match self.store.duplicate(&e.id) {
                    Ok(id) => {
                        let _ = std::fs::copy(cover_path(&self.data, &e.id), cover_path(&self.data, &id));
                        self.entries = self.store.list();
                        self.covers.clear();
                        self.say("Proyek digandakan");
                    }
                    Err(x) => self.fail(format!("{x:#}")),
                }
            }
            if item(ui, ic::TRASH, "Hapus") {
                self.confirm_delete = Some(e.clone());
            }
        });
        r.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Menu {}", e.name)));
        self.upload_button(ui, &e.id);
    }

    fn trash_shelf(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let small = self.small;
        ui.horizontal(|ui| {
            ui.label(bold("Sampah").size(17.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.trash.is_empty() && ui.button(RichText::new("Kosongkan sampah").color(c.danger)).clicked() {
                    self.prompt = Some(Prompt::Purge(None));
                }
            });
        });
        ui.label(RichText::new("Proyek yang dihapus tetap di sini sampai Anda menghapusnya permanen.").color(c.dim));
        ui.add_space(4.0);
        if self.trash.is_empty() {
            ui.add_space(ui.available_height() * 0.25);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(ic::TRASH).size(56.0).color(c.dim));
                ui.label(bold("Sampah kosong").size(16.0));
            });
            return;
        }
        let trash = self.trash.clone();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            grid(ui, small, &trash, |ui, w, e| {
                let k = Card { name: &e.name, about: format!("dihapus {}", ago(e.modified)), badge: clock(ticks(e.seconds)), cover: self.cover(ui.ctx(), cover_path(&self.data, &e.id)) };
                card(ui, small, w, k, |ui| {
                    let r = ui.button(ic::X);
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Hapus permanen {}", e.name)));
                    if r.on_hover_text("Hapus permanen").clicked() {
                        self.prompt = Some(Prompt::Purge(Some(e.clone())));
                    }
                    if ui.button("Pulihkan").clicked() {
                        match self.store.restore(&e.id) {
                            Ok(()) => self.say(format!("\"{}\" dipulihkan", e.name)),
                            Err(x) => self.fail(format!("{x:#}")),
                        }
                        self.entries = self.store.list();
                        self.trash = self.store.trash();
                    }
                });
            });
        });
    }

    /// Halaman "Saya" di HP.
    fn me_shelf(&mut self, ui: &mut egui::Ui) {
        self.account_card(ui);
        ui.add_space(10.0);
        let c = pal(ui.ctx());
        for (icon, l, what) in [(ic::CLOUD, "Cloud", Shelf::Cloud), (ic::TRASH, "Sampah", Shelf::Trash), (ic::GEAR, "Setelan aplikasi", Shelf::Me)] {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), S48), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, l));
            let lift = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), MOTION);
            glass(ui.painter(), r, 16, tokens(ui.ctx()), lift);
            ui.painter().text(r.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(24.0), c.text);
            ui.painter().text(r.left_center() + vec2(48.0, 0.0), Align2::LEFT_CENTER, l, FontId::proportional(15.0), c.text);
            ui.painter().text(r.right_center() - vec2(16.0, 0.0), Align2::RIGHT_CENTER, ic::CARET_RIGHT, FontId::proportional(16.0), c.dim);
            if resp.clicked() {
                if what == Shelf::Me { self.show_settings = true } else { self.go(what) }
            }
        }
    }

    pub(crate) fn home_prompts(&mut self, ctx: &egui::Context) {
        if let Some(e) = self.confirm_delete.clone() {
            modal(ctx, "hapus").show(ctx, |ui| {
                fit(ui, 380.0);
                ui.heading("Hapus proyek?");
                ui.label(format!("\"{}\" dipindah ke Sampah dan bisa dipulihkan. Video, foto, dan musik aslinya tidak ikut terhapus.", e.name));
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Hapus").color(pal(ui.ctx()).danger)).clicked() {
                        if let Err(x) = self.store.delete(&e.id) {
                            self.fail(format!("{x:#}"));
                        }
                        self.entries = self.store.list();
                        self.confirm_delete = None;
                    }
                    if ui.button("Batal").clicked() {
                        self.confirm_delete = None;
                    }
                });
            });
        }
        let Some(mut p) = self.prompt.take() else { return };
        let r = modal(ctx, "beranda-tanya").show(ctx, |ui| {
            fit(ui, 380.0);
            let c = pal(ui.ctx());
            let mut yes = false;
            match &mut p {
                Prompt::Rename(_, name) => {
                    ui.heading("Ganti nama proyek");
                    let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY).char_limit(120));
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Nama baru"));
                    yes = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                }
                Prompt::Purge(e) => {
                    ui.heading(if e.is_some() { "Hapus permanen?" } else { "Kosongkan sampah?" });
                    let what = e.as_ref().map_or(format!("{} proyek", self.trash.len()), |e| format!("\"{}\"", e.name));
                    ui.label(format!("{what} tidak bisa dipulihkan lagi dari {PERANGKAT} ini. Media yang diunduh dari cloud untuknya ikut dihapus; video, foto, dan musik asli Anda tidak."));
                }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (l, on, col) = match &p {
                    Prompt::Rename(_, n) => ("Simpan", !n.trim().is_empty(), c.text),
                    Prompt::Purge(_) => ("Hapus permanen", true, c.danger),
                };
                yes = (yes && on) || ui.add_enabled(on, egui::Button::new(RichText::new(l).color(col))).clicked();
                (yes, ui.button("Batal").clicked())
            })
            .inner
        });
        if !r.inner.0 {
            if !r.inner.1 && !r.should_close() {
                self.prompt = Some(p);
            }
            return;
        }
        let done = match p {
            Prompt::Rename(e, name) => self.store.rename(&e.id, name.trim()),
            Prompt::Purge(e) => e.map_or_else(|| self.trash.clone(), |e| vec![e]).iter().try_for_each(|e| {
                let _ = std::fs::remove_file(cover_path(&self.data, &e.id));
                self.store.purge(&e.id)
            }),
        };
        self.sweep();
        if let Err(e) = done {
            self.fail(format!("{e:#}"));
        }
        self.entries = self.store.list();
        self.trash = self.store.trash();
    }
    /// Tombol kembali HP di beranda; benar bila ada yang ditutup.
    pub(crate) fn home_back(&mut self) -> bool {
        if self.prompt.take().is_some() {
            return true;
        }
        let to = match self.awan.shelf {
            Shelf::Here => return false,
            Shelf::Trash if self.small => Shelf::Me,
            _ => Shelf::Here,
        };
        self.go(to);
        true
    }
}
