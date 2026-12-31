//! Tampilan awal: satu aksi utama, proyek, lalu alat. Alat lainnya terlipat sampai diminta.
//! Tiap kartu membuka fitur yang memang ada: pilih video, masuk timeline, lalu panelnya terbuka.
use super::cloud::Shelf;
use super::theme::{MOTION, S8, S16, S24, S32, S48, Tokens, bold, glass, tokens};
use super::{App, Sheet, Side, Tab, Want};
use crate::commands::Command;
use crate::model::{MediaKind, Ratio};
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Painter, Rect, RichText, Sense, pos2, vec2};
use egui_phosphor::regular as ic;
use std::path::PathBuf;

/// Cara sebuah proyek dimulai dari beranda.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    Photo,
    Agent,
    Tool(usize),
}
#[derive(Clone, Copy)]
enum Place {
    Tab(Tab, usize),
    Side(Side, usize),
    Scenes,
    Vertical,
    /// Jendela ubah format tanpa proyek; benar = perkecil.
    Convert(bool),
}
struct Tool {
    name: &'static str,
    about: &'static str,
    icon: &'static str,
    place: Place,
    /// Perlu video dulu; kalau tidak, langsung ke proyek kosong.
    media: bool,
}
const fn t(name: &'static str, about: &'static str, icon: &'static str, place: Place, media: bool) -> Tool {
    Tool { name, about, icon, place, media }
}
const TOOLS: &[Tool] = &[
    t("Subtitle otomatis", "Ucapan menjadi teks", ic::CLOSED_CAPTIONING, Place::Tab(Tab::Subtitle, 0), true),
    t("Hapus latar", "Tanpa layar hijau", ic::USER_FOCUS, Place::Side(Side::Picture, 1), true),
    t("Video vertikal", "Bingkai mengikuti orang", ic::DEVICE_MOBILE, Place::Vertical, true),
    t("Potong per adegan", "Klip terbagi otomatis", ic::SCISSORS, Place::Scenes, true),
    t("Teks jadi suara", "Tulis, lalu dibacakan", ic::SPEAKER_HIGH, Place::Tab(Tab::Audio, 4), false),
    t("Edit lewat teks", "Coret kalimat, klip terpotong", ic::TEXT_STRIKETHROUGH, Place::Tab(Tab::Subtitle, 5), true),
    t("Gaya caption", "52 gaya siap pakai", ic::TEXT_AA, Place::Tab(Tab::Subtitle, 2), true),
    t("Efek", "120 efek video", ic::STAR_FOUR, Place::Tab(Tab::Effect, 0), true),
    t("Filter", "118 warna suasana", ic::CIRCLE_HALF, Place::Tab(Tab::Filter, 0), true),
    t("Transisi", "106 perpindahan klip", ic::ARROWS_LEFT_RIGHT, Place::Tab(Tab::Transition, 0), true),
    t("Retouch", "Wajah, riasan, dan sensor", ic::SMILEY, Place::Side(Side::Picture, 3), true),
    t("Rekam suara", "Narasi dari mikrofon", ic::MICROPHONE, Place::Tab(Tab::Audio, super::panels::AUDIO_RECORD), false),
    t("Kecepatan", "Lambat, cepat, atau kurva", ic::GAUGE, Place::Side(Side::Speed, 0), true),
    t("Lacak objek", "Teks mengikuti gerakan", ic::CROSSHAIR, Place::Side(Side::Picture, 0), true),
    t("Terjemahan", "Subtitle dua bahasa", ic::TRANSLATE, Place::Tab(Tab::Subtitle, 4), true),
    t("Stiker", "Emoji dan bentuk", ic::STICKER, Place::Tab(Tab::Sticker, 0), true),
    t("Contoh teks", "Lebih dari 200 judul", ic::TEXT_T, Place::Tab(Tab::Text, 1), true),
    t("Musik dan efek suara", "Bebas dipakai di mana pun", ic::MUSIC_NOTES, Place::Tab(Tab::Audio, 1), false),
    t("Lirik otomatis", "Kata menyala ikut lagu", ic::MICROPHONE_STAGE, Place::Tab(Tab::Subtitle, 6), true),
    t("Bentuk tubuh", "Pinggang, bahu, dan kaki", ic::PERSON, Place::Side(Side::Picture, 4), true),
    t("Ubah format", "Video atau suara, banyak file", ic::ARROWS_CLOCKWISE, Place::Convert(false), false),
    t("Perkecil video", "Pas untuk WhatsApp dan email", ic::ARROWS_IN, Place::Convert(true), false),
];
fn tool(name: &str) -> usize {
    TOOLS.iter().position(|t| t.name == name).expect("alat tidak dikenal")
}

fn heavy(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
/// Teks satu baris, dipotong dengan titik-titik bila tidak muat. Mengembalikan lebarnya.
fn line(p: &Painter, at: egui::Pos2, w: f32, text: &str, f: FontId, c: Color32) -> f32 {
    let mut j = egui::text::LayoutJob::simple_singleline(text.into(), f, c);
    j.wrap = egui::text::TextWrapping::truncate_at_width(w);
    let g = p.layout_job(j);
    let w = g.size().x;
    p.galley(at, g, c);
    w
}
/// Ikon garis Phosphor: di 24 pt tebalnya 1,5 pt dengan ujung bulat.
const ICON: f32 = 24.0;

fn ring(ui: &egui::Ui, resp: &egui::Response, r: Rect) {
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 16, egui::Stroke::new(2.0, tokens(ui.ctx()).accent), egui::StrokeKind::Inside);
    }
}
/// Bidang tombol kaca. Mengembalikan kotak isinya, yang ikut terangkat saat disorot dan mengecil saat ditekan.
fn surface(ui: &egui::Ui, resp: &egui::Response, r: Rect, t: Tokens) -> Rect {
    let lift = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.has_focus(), MOTION);
    let r = r.shrink(if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 });
    glass(ui.painter(), r, 16, t, lift);
    let r = r.translate(vec2(0.0, -2.0 * lift));
    ring(ui, resp, r);
    r
}
/// Tombol setinggi 48 pt dengan ikon dan teks di tengah. `primary` hanya untuk satu aksi per layar.
fn action(ui: &mut egui::Ui, w: f32, icon: &str, label: &str, primary: bool) -> bool {
    let t = tokens(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(vec2(w, S48), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let ink = if primary { t.on_accent } else { t.text_primary };
    let r = if primary {
        // Aksi utama tetap pekat agar paling menonjol di antara bidang kaca.
        let lift = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || resp.has_focus(), MOTION);
        let r = r.shrink(if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }).translate(vec2(0.0, -2.0 * lift));
        let glow = egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: t.accent.gamma_multiply(0.25 + 0.25 * lift) };
        ui.painter().add(glow.as_shape(r, 16));
        ui.painter().rect_filled(r, 16, t.accent);
        if resp.has_focus() {
            ui.painter().rect_stroke(r, 16, egui::Stroke::new(2.0, t.text_primary), egui::StrokeKind::Outside);
        }
        r
    } else {
        surface(ui, &resp, r, t)
    };
    let p = ui.painter();
    let g = p.layout_no_wrap(label.into(), heavy(16.0), ink);
    let left = r.center().x - (ICON + S8 + g.size().x) / 2.0;
    p.text(pos2(left, r.center().y), Align2::LEFT_CENTER, icon, FontId::proportional(ICON), ink);
    p.galley(pos2(left + ICON + S8, r.center().y - g.size().y / 2.0), g, ink);
    resp.clicked()
}
/// Baris menu setinggi 48 pt; yang aktif ditandai warna aksen.
fn nav(ui: &mut egui::Ui, on: bool, icon: &str, label: &str, name: String) -> bool {
    let t = tokens(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), S48), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, name.clone()));
    let active = ui.ctx().animate_bool_with_time(resp.id.with("aktif"), on, MOTION);
    let hover = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), MOTION);
    ui.painter().rect_filled(r, 16, t.surface_raised.gamma_multiply(hover * (1.0 - active)));
    ui.painter().rect_filled(r, 16, t.accent.gamma_multiply(0.16 * active));
    ring(ui, &resp, r);
    ui.painter().text(r.left_center() + vec2(S8, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(ICON), if on { t.accent } else { t.text_secondary });
    ui.painter().text(r.left_center() + vec2(S8 + ICON + S8, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), t.text_primary);
    resp.clicked()
}

impl App {
    // ---------- Memulai proyek dari sebuah kartu ----------

    pub(crate) fn start(&mut self, s: Start) {
        match s {
            Start::Tool(i) if matches!(TOOLS[i].place, Place::Convert(_)) => self.open_place(TOOLS[i].place),
            Start::Tool(i) if !TOOLS[i].media => {
                self.new_project();
                self.open_place(TOOLS[i].place);
            }
            s => self.ask(Want::Start(s)),
        }
    }
    /// Lanjutan sesudah file dipilih: proyek baru, lalu medianya diimpor.
    pub fn begin_with(&mut self, s: Start, files: Vec<PathBuf>) {
        if files.is_empty() {
            return;
        }
        self.new_project();
        self.starting = Some((s, files.clone()));
        self.import(files);
    }
    /// Semua media sudah dibaca: susun di timeline dan buka alatnya.
    pub(crate) fn begun(&mut self) {
        if self.importing > 0 {
            return;
        }
        let Some((s, files)) = self.starting.take() else { return };
        let order = |p: &str| files.iter().position(|f| f.to_string_lossy() == p).unwrap_or(usize::MAX);
        let mut m: Vec<_> = self.p.media.iter().map(|m| (order(&m.path), m.id, m.kind)).collect();
        m.sort_by_key(|m| m.0);
        if m.is_empty() {
            return;
        }
        let commands = m.iter().map(|m| Command::AddClip { media: m.1, track: None, start: None, src_in: None, src_out: None }).collect();
        self.run(Command::Batch { label: "Susun media".into(), commands, atomic: true });
        let first = self.p.clips().find(|c| c.media_id().and_then(|m| self.p.media(m)).is_some_and(|m| m.kind != MediaKind::Audio)).map(|c| c.id);
        self.selection = first.into_iter().collect();
        self.tl.fit = true;
        match s {
            Start::Agent => self.open_place(Place::Tab(Tab::Agent, 0)),
            Start::Photo => {
                // Kanvas mengikuti bentuk fotonya.
                self.set_ratio(None);
                self.open_place(Place::Tab(Tab::Filter, 0));
                self.say("Hasilnya disimpan sebagai gambar lewat Ekspor > Simpan sebagai gambar.");
            }
            Start::Tool(i) => self.open_place(TOOLS[i].place),
        }
    }
    fn open_place(&mut self, p: Place) {
        let first = self.selection.first().copied();
        match p {
            Place::Tab(t, sub) => {
                self.tab = t;
                self.sub.insert(t, sub);
                self.sheet = Some(Sheet::Tools);
            }
            Place::Side(s, page) => {
                self.side = s;
                self.page.insert(s, page);
                self.sheet = Some(Sheet::Clip);
            }
            Place::Scenes => {
                self.sheet = None;
                if let Some(c) = first {
                    self.split_scenes(c);
                }
            }
            Place::Convert(small) => self.open_convert(small),
            Place::Vertical => {
                self.sheet = None;
                self.set_ratio(Some(Ratio::Tall));
                if let Some(c) = first {
                    self.reframe(c);
                }
            }
        }
    }

    // ---------- Bagian bersama ----------

    /// Kotak ide: ketik, pilih videonya, lalu Agent AI terbuka dengan ide itu.
    fn agent_box(&mut self, ui: &mut egui::Ui, w: f32) {
        let t = tokens(ui.ctx());
        egui::Frame::new().fill(t.surface_raised).stroke(egui::Stroke::new(1.0, t.border)).corner_radius(16).inner_margin(S16).show(ui, |ui| {
            ui.set_width(w - 2.0 * S16 - 2.0);
            ui.spacing_mut().item_spacing = vec2(S8, S8);
            ui.label(bold(format!("{}  Agent AI", ic::SPARKLE)).size(16.0));
            ui.horizontal(|ui| {
                let can = !self.agent_ui.idea.trim().is_empty();
                let field = ui.available_width() - S48 - S8;
                let e = ui.add_sized(vec2(field, S48), egui::TextEdit::singleline(&mut self.agent_ui.idea).background_color(t.surface).align(egui::Align2::LEFT_CENTER).hint_text("Tulis ide atau tugas"));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Ide untuk Agent AI"));
                let (fill, ink) = if can { (t.accent, t.on_accent) } else { (t.surface, t.text_secondary) };
                let go = ui.add_enabled(can, egui::Button::new(RichText::new(ic::ARROW_UP).size(ICON).color(ink)).fill(fill).corner_radius(8).min_size(vec2(S48, S48)));
                go.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can, "Mulai dengan Agent AI"));
                let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if can && (go.on_hover_text("Pilih videonya, lalu periksa ide dan izinnya").clicked() || enter) {
                    self.start(Start::Agent);
                }
            });
        });
    }
    /// Baris alat: ikon, nama, dan satu kalimat penjelas.
    fn tool_card(&mut self, ui: &mut egui::Ui, i: usize, w: f32) {
        let t = tokens(ui.ctx());
        let (r, resp) = ui.allocate_exact_size(vec2(w, 64.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, TOOLS[i].name));
        let r = surface(ui, &resp, r, t);
        let p = ui.painter();
        p.text(r.left_center() + vec2(S16, 0.0), Align2::LEFT_CENTER, TOOLS[i].icon, FontId::proportional(ICON), t.text_primary);
        let x = S16 + ICON + S8;
        line(p, r.min + vec2(x, S16 - 2.0), w - x - S8, TOOLS[i].name, heavy(14.0), t.text_primary);
        line(p, r.min + vec2(x, S32 + 2.0), w - x - S8, TOOLS[i].about, FontId::proportional(12.0), t.text_secondary);
        if resp.on_hover_text(TOOLS[i].about).clicked() {
            self.start(Start::Tool(i));
        }
    }
    /// Kisi alat; jumlah kolomnya mengikuti lebar.
    fn tool_grid(&mut self, ui: &mut egui::Ui, ids: &[usize], w: f32) {
        let n = (((w + S8) / (208.0 + S8)) as usize).clamp(1, 4);
        let one = (w - S8 * (n as f32 - 1.0)) / n as f32;
        for row in ids.chunks(n) {
            ui.horizontal(|ui| row.iter().for_each(|i| self.tool_card(ui, *i, one)));
        }
    }

    // ---------- Beranda ----------

    /// Urutannya mengikuti nilai bagi pengguna: mulai, lanjutkan, lalu alat.
    pub(crate) fn front(&mut self, ui: &mut egui::Ui) {
        let small = self.small;
        let margin = if small { S16 } else { S32 };
        egui::ScrollArea::vertical().id_salt("awal").auto_shrink(false).show(ui, |ui| {
            egui::Frame::new().inner_margin(margin as i8).show(ui, |ui| {
                let t = tokens(ui.ctx());
                let w = ui.available_width().min(960.0);
                ui.set_width(w);
                ui.spacing_mut().item_spacing = vec2(S8, S8);
                ui.label(bold("Mulai video baru").size(if small { 24.0 } else { 32.0 }));
                ui.add_space(S8);
                if small {
                    if action(ui, w, ic::PLUS, "Buat proyek", true) {
                        self.new_project();
                    }
                    let half = (w - S8) / 2.0;
                    ui.horizontal(|ui| {
                        if action(ui, half, ic::IMAGE, "Edit foto", false) {
                            self.start(Start::Photo);
                        }
                        if action(ui, half, ic::FOLDER_OPEN, "Buka file", false) {
                            self.ask(Want::Project);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        if action(ui, 240.0, ic::PLUS, "Buat proyek", true) {
                            self.new_project();
                        }
                        if action(ui, 208.0, ic::FOLDER_OPEN, "Buka file proyek", false) {
                            self.ask(Want::Project);
                        }
                    });
                }
                ui.add_space(S48 - S8);
                self.project_list(ui, true);
                ui.add_space(S48 - S8);
                ui.label(bold("Mulai dari alat").size(16.0));
                let quick: Vec<usize> = (0..4).collect();
                self.tool_grid(ui, &quick, w);

                let id = egui::Id::unique("semua-alat");
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
                let (r, resp) = ui.allocate_exact_size(vec2(w, S48), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Semua alat"));
                ring(ui, &resp, r);
                if resp.clicked() {
                    state.toggle(ui);
                    state.store(ui.ctx());
                }
                let ink = if resp.hovered() || state.is_open() { t.text_primary } else { t.text_secondary };
                let p = ui.painter();
                p.text(r.left_center(), Align2::LEFT_CENTER, if state.is_open() { ic::CARET_DOWN } else { ic::CARET_RIGHT }, FontId::proportional(ICON), ink);
                p.text(r.left_center() + vec2(ICON + S8, 0.0), Align2::LEFT_CENTER, format!("Semua alat ({})", TOOLS.len() - 4), heavy(14.0), ink);
                state.show_body_unindented(ui, |ui| {
                    let rest: Vec<usize> = (4..TOOLS.len()).collect();
                    self.tool_grid(ui, &rest, w);
                });
                ui.add_space(S24);
            });
        });
    }
    /// Menu samping Windows: tujuan di atas, akun dan setelan di bawah.
    pub(crate) fn home_side(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(S8, S8);
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((self.logo.id(), vec2(S24, S24))));
            ui.label(bold("CanCut").size(16.0));
        });
        ui.add_space(S16);
        let at = self.awan.shelf;
        for (s, icon, l) in [(Shelf::Here, ic::HOUSE, "Beranda"), (Shelf::Lab, ic::SPARKLE, "Lab AI"), (Shelf::Cloud, ic::CLOUD, "Cloud"), (Shelf::Trash, ic::TRASH, "Sampah")] {
            if nav(ui, at == s, icon, l, format!("Rak {l}")) {
                self.go(s);
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            if nav(ui, false, ic::GEAR, "Pengaturan", "Pengaturan".into()) {
                self.show_settings = true;
            }
            self.account_card(ui);
            self.update_pill(ui);
            self.job_status(ui);
        });
    }

    /// Semua alat yang memakai AI, dengan kotak ide di atasnya.
    pub(crate) fn lab_shelf(&mut self, ui: &mut egui::Ui) {
        let t = tokens(ui.ctx());
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            super::theme::reveal(ui);
            let w = (ui.available_width() - S8).min(960.0);
            ui.spacing_mut().item_spacing = vec2(S8, S8);
            ui.label(bold("Lab AI").size(24.0));
            ui.add_space(S8);
            self.agent_box(ui, w.min(560.0));
            ui.label(RichText::new("Subtitle, hapus latar, dan bingkai otomatis bekerja di perangkat ini. Agent AI dan terjemahan memakai layanan AI yang Anda hubungkan, setelah Anda izinkan.").color(t.text_secondary).small());
            ui.add_space(S16);
            let v = ["Subtitle otomatis", "Hapus latar", "Video vertikal", "Potong per adegan", "Edit lewat teks", "Terjemahan", "Lacak objek", "Teks jadi suara"].map(tool);
            self.tool_grid(ui, &v, w);
        });
    }

    /// Menu bawah HP.
    pub(crate) fn home_tabs(&mut self, ui: &mut egui::Ui) {
        let t = tokens(ui.ctx());
        let all = ui.max_rect();
        ui.painter().hline(all.x_range(), all.top(), egui::Stroke::new(1.0, t.border));
        let v = [(Shelf::Here, ic::SCISSORS, "Edit"), (Shelf::All, ic::FOLDERS, "Proyek"), (Shelf::Lab, ic::SPARKLE, "Lab AI"), (Shelf::Cloud, ic::CLOUD, "Cloud"), (Shelf::Me, ic::USER, "Saya")];
        let one = all.width() / v.len() as f32;
        let chosen = v.iter().position(|(s, ..)| self.awan.shelf == *s || (*s == Shelf::Me && self.awan.shelf == Shelf::Trash)).unwrap_or(0);
        let at = ui.ctx().animate_value_with_time(egui::Id::unique("penanda-menu"), chosen as f32, MOTION);
        let pill = Rect::from_center_size(pos2(all.left() + one * (at + 0.5), all.center().y - S8), vec2(S48, S32));
        ui.painter().rect_filled(pill, 16, t.accent.gamma_multiply(0.18));
        for (i, (s, icon, l)) in v.into_iter().enumerate() {
            let r = Rect::from_min_size(all.min + vec2(one * i as f32, 0.0), vec2(one, all.height()));
            let resp = ui.interact(r, egui::Id::unique(("beranda-menu", i)), Sense::click());
            // Sampah dibuka dari halaman Saya.
            let on = self.awan.shelf == s || (s == Shelf::Me && self.awan.shelf == Shelf::Trash);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, format!("Rak {l}")));
            ring(ui, &resp, r);
            ui.painter().text(r.center() - vec2(0.0, S8), Align2::CENTER_CENTER, icon, FontId::proportional(ICON), if on { t.accent } else { t.text_secondary });
            ui.painter().text(r.center() + vec2(0.0, S16), Align2::CENTER_CENTER, l, heavy(12.0), if on { t.text_primary } else { t.text_secondary });
            if resp.clicked() {
                self.go(s);
            }
        }
    }
    pub(crate) fn gear(&mut self, ui: &mut egui::Ui) {
        let r = ui.add(egui::Button::new(RichText::new(ic::GEAR).size(ICON)).frame(false).min_size(vec2(S48, S48)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Pengaturan"));
        if r.on_hover_text("Pengaturan").clicked() {
            self.show_settings = true;
        }
    }
}
