use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::app::{LauncherApp, View};
use crate::art::{draw_gamepad, frame_button, frame_panel, outlined_text};
use crate::config::{DIFF_COLORS, DIFF_NAMES};
use crate::util::{display_name, fmt_size, now_secs};

fn scan_images(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(x) = p.extension().and_then(|s| s.to_str()).map(|s| s.to_lowercase()) {
                    if x == "png" || x == "jpg" || x == "jpeg" { v.push(p); }
                }
            }
        }
    }
    v.sort();
    v
}

fn scan_audio(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(x) = p.extension().and_then(|s| s.to_str()).map(|s| s.to_lowercase()) {
                    if x == "mp3" || x == "ogg" || x == "flac" || x == "wav" { v.push(p); }
                }
            }
        }
    }
    v.sort();
    v
}

fn pxw(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    ui.painter().rect_filled(Rect::from_min_size(o + Vec2::new(x * k, y * k), Vec2::new(w * k, h * k)), 0.0, c);
}

fn ws_icon(ui: &egui::Ui, r: Rect, sil: &[(i32, i32, i32, i32, Color32)], detail: &[(i32, i32, i32, i32, Color32)]) {
    let k = r.height() / 16.0;
    let o = r.min;
    let ol = Color32::from_rgb(16, 18, 30);
    for (x, y, w, h, _) in sil { pxw(ui, o, k, (x - 1) as f32, (y - 1) as f32, (w + 2) as f32, (h + 2) as f32, ol); }
    for (x, y, w, h, c) in sil { pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c); }
    for (x, y, w, h, c) in detail { pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c); }
}

fn icon_picture(ui: &egui::Ui, r: Rect) {
    let frame = Color32::from_rgb(150, 100, 50);
    let sil = [(1, 2, 14, 12, frame)];
    let detail = [
        (2, 3, 12, 10, Color32::from_rgb(126, 154, 178)),
        (3, 9, 4, 4, Color32::from_rgb(100, 128, 156)),
        (8, 7, 5, 6, Color32::from_rgb(100, 128, 156)),
        (11, 4, 2, 2, Color32::from_rgb(246, 242, 198)),
        (2, 11, 12, 2, Color32::from_rgb(74, 158, 63)),
        (2, 3, 12, 1, Color32::from_rgb(139, 166, 189)),
    ];
    ws_icon(ui, r, &sil, &detail);
}

fn icon_star(ui: &egui::Ui, r: Rect) {
    let red = Color32::from_rgb(200, 60, 70);
    let sil = [
        (7, 1, 2, 2, red), (5, 3, 6, 2, red), (3, 5, 10, 2, red), (1, 7, 14, 2, red),
        (3, 9, 10, 2, red), (5, 11, 6, 2, red), (7, 13, 2, 2, red),
    ];
    let detail = [(5, 5, 2, 1, Color32::from_rgb(255, 140, 140)), (7, 7, 2, 2, Color32::from_rgb(140, 30, 40))];
    ws_icon(ui, r, &sil, &detail);
}

fn icon_note(ui: &egui::Ui, r: Rect) {
    let w = Color32::from_rgb(235, 240, 250);
    let sil = [(9, 2, 2, 9, w), (6, 10, 5, 3, w), (11, 3, 3, 2, w)];
    let detail = [(6, 12, 5, 1, Color32::from_rgb(180, 190, 210)), (9, 2, 1, 9, Color32::from_rgb(255, 255, 255))];
    ws_icon(ui, r, &sil, &detail);
}

fn icon_gear(ui: &egui::Ui, r: Rect) {
    let g = Color32::from_rgb(170, 180, 200);
    let sil = [
        (6, 1, 4, 2, g), (3, 3, 2, 2, g), (11, 3, 2, 2, g), (1, 6, 2, 4, g), (13, 6, 2, 4, g),
        (3, 11, 2, 2, g), (11, 11, 2, 2, g), (6, 13, 4, 2, g), (5, 5, 6, 6, g),
    ];
    let detail = [(7, 7, 2, 2, Color32::from_rgb(40, 46, 66)), (5, 5, 6, 1, Color32::from_rgb(220, 228, 244))];
    ws_icon(ui, r, &sil, &detail);
}

fn icon_chest(ui: &egui::Ui, r: Rect) {
    let b = Color32::from_rgb(140, 92, 48);
    let sil = [(2, 4, 12, 9, b), (2, 2, 12, 3, Color32::from_rgb(170, 118, 64))];
    let detail = [
        (4, 4, 1, 9, Color32::from_rgb(90, 58, 28)),
        (11, 4, 1, 9, Color32::from_rgb(90, 58, 28)),
        (7, 6, 2, 3, Color32::from_rgb(230, 190, 80)),
        (2, 4, 12, 1, Color32::from_rgb(90, 58, 28)),
    ];
    ws_icon(ui, r, &sil, &detail);
}

impl LauncherApp {
    pub(crate) fn log_event(&self, msg: &str) {
        let dir = format!("{}/.config/calamity_launcher", self.home);
        let _ = fs::create_dir_all(&dir);
        let ts = chrono::Local::now().format("%d.%m.%Y %H:%M:%S");
        let line = format!("[{}] {}\n", ts, msg);
        use std::io::Write;
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(format!("{}/launcher.log", dir)) {
            let _ = f.write_all(line.as_bytes());
        }
    }

    pub(crate) fn ws_shell(&mut self, ui: &mut egui::Ui, title: &str, s: f32, pw: f32, ph: f32, back: View) -> Rect {
        let r = ui.ctx().screen_rect();
        let pr = Rect::from_center_size(Pos2::new(r.center().x, r.center().y + 10.0 * s), Vec2::new(pw, ph));
        frame_panel(ui, pr, s, 900);
        let bw = (pw * 0.72).min(720.0 * s);
        let tr = Rect::from_center_size(Pos2::new(r.center().x, pr.top() - 18.0 * s), Vec2::new(bw, 64.0 * s));
        ui.painter().rect_filled(tr, 8.0 * s, Color32::from_rgba_unmultiplied(62, 74, 126, 245));
        ui.painter().rect_stroke(tr, 8.0 * s, egui::Stroke::new(2.0_f32 * s, Color32::from_rgb(150, 160, 210)));
        outlined_text(ui, tr.center(), Align2::CENTER_CENTER, title, 32.0 * s, Color32::WHITE);
        let br = Rect::from_min_size(Pos2::new(pr.left(), (pr.bottom() + 24.0 * s).min(r.height() - 70.0 * s)), Vec2::new((pw - 40.0 * s) / 2.0, 62.0 * s));
        if self.ws_btn(ui, br, s, "Назад", 901).clicked() {
            self.ws_pending = None;
            self.ws_picker = None;
            self.view = back;
        }
        pr
    }

    pub(crate) fn ws_right_rect(pr: Rect, s: f32, pw: f32, sh: f32) -> Rect {
        Rect::from_min_size(Pos2::new(pr.left() + (pw - 40.0 * s) / 2.0 + 40.0 * s, (pr.bottom() + 24.0 * s).min(sh - 70.0 * s)), Vec2::new((pw - 40.0 * s) / 2.0, 62.0 * s))
    }

    pub(crate) fn ws_btn(&mut self, ui: &mut egui::Ui, r: Rect, s: f32, label: &str, seed: u32) -> egui::Response {
        let resp = ui.interact(r, egui::Id::new(("ws_btn", seed, label.to_string())), egui::Sense::click());
        frame_button(ui, r, s, resp.hovered(), seed, Color32::from_rgb(70, 82, 140));
        outlined_text(ui, r.center(), Align2::CENTER_CENTER, label, 24.0 * s, Color32::WHITE);
        resp
    }

    pub(crate) fn ws_toast(&self, ui: &egui::Ui, s: f32) {
        if let Some((m, t0)) = &self.library_msg {
            if t0.elapsed() < Duration::from_secs(3) {
                let r = ui.ctx().screen_rect();
                ui.painter().text(Pos2::new(r.center().x, r.height() * 0.94), Align2::CENTER_CENTER, m, FontId::proportional(22.0 * s), Color32::from_rgb(255, 220, 120));
            }
        }
    }

    pub(crate) fn ws_pending_is(&self, id: &str) -> bool {
        self.ws_pending.as_deref() == Some(id)
    }

    pub(crate) fn ui_settings_hub(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1000.0 * s;
        let ph = 600.0 * s;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Центр настроек", s, pw, ph, View::Menu);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Журналы", 902).clicked() {
                self.refresh_logs();
                self.view = View::WsLogs;
            }
            let pad = 20.0 * s;
            let gap = 14.0 * s;
            let cw = (pw - pad * 3.0) / 2.0;
            let ch = 108.0 * s;
            let cards: [(&str, View, fn(&egui::Ui, Rect), u32); 8] = [
                ("Обои", View::WsWallpapers, icon_picture, 910),
                ("Логотипы", View::WsLogos, icon_star, 911),
                ("Музыка", View::WsMusic, icon_note, 912),
                ("Игры и ярлыки", View::WsGames, draw_gamepad, 913),
                ("Диагностика", View::WsDiag, icon_gear, 914),
                ("Резервные копии", View::WsBackups, icon_chest, 915),
                ("Видимость элементов", View::SettingsVisibility, super::settings::icon_eye, 916),
                ("Позиции элементов", View::SettingsPosition, super::settings::icon_move, 917),
            ];
            for (i, (label, target, icon, seed)) in cards.iter().enumerate() {
                let col = i % 2;
                let row = i / 2;
                let cr = Rect::from_min_size(
                    Pos2::new(pr.left() + pad + col as f32 * (cw + pad), pr.top() + pad + row as f32 * (ch + gap)),
                    Vec2::new(cw, ch),
                );
                let resp = ui.interact(cr, egui::Id::new(("ws_card", *seed)), egui::Sense::click());
                frame_button(ui, cr, s, resp.hovered(), *seed, Color32::from_rgb(70, 82, 140));
                let ir = Rect::from_min_size(cr.min + Vec2::new(14.0 * s, 22.0 * s), Vec2::new(64.0 * s, 64.0 * s));
                icon(ui, ir);
                outlined_text(ui, Pos2::new(cr.left() + 96.0 * s, cr.center().y), Align2::LEFT_CENTER, label, 26.0 * s, Color32::WHITE);
                if resp.clicked() {
                    self.ws_pending = None;
                    match target {
                        View::WsDiag => self.run_diag(),
                        View::WsBackups => self.refresh_backups(),
                        View::WsMusic => self.refresh_mp3(),
                        _ => {}
                    }
                    self.view = *target;
                }
            }
            let info = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.bottom() - pad - 60.0 * s), Vec2::new(pw - pad * 2.0, 60.0 * s));
            ui.painter().rect_filled(info, 4.0 * s, Color32::from_rgba_unmultiplied(90, 100, 140, 200));
            ui.painter().rect_stroke(info, 4.0 * s, egui::Stroke::new(1.5_f32 * s, Color32::from_rgb(16, 20, 40)));
            ui.painter().text(info.center(), Align2::CENTER_CENTER, "Контент, оформление и редакции лаунчера в одном месте.\nВсе действия записываются в журнал.", FontId::proportional(19.0 * s), Color32::from_gray(240));
            self.ws_toast(ui, s);
        });
    }

    pub(crate) fn ui_ws_wallpapers(&mut self, ctx: &egui::Context) {
        for i in 0..self.wallpapers.len() { self.load_thumb(ctx, i); }
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1100.0 * s;
        let ph = 640.0 * s;
        let names: Vec<String> = self.wallpapers.iter().map(|p| p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()).collect();
        let thumbs: Vec<Option<egui::TextureHandle>> = self.thumbs.clone();
        let active = self.cfg.wallpaper.clone();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Мастерская обоев", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Импорт из Incoming", 920).clicked() {
                let inc = Path::new(&self.base).join("Incoming");
                let dst = Path::new(&self.base).join("wallpaper");
                let mut n = 0;
                for p in scan_images(&inc) {
                    if let Some(f) = p.file_name() {
                        let to = dst.join(f);
                        if !to.exists() && fs::copy(&p, &to).is_ok() { n += 1; }
                    }
                }
                self.wallpapers = scan_images(&dst);
                self.thumbs = vec![None; self.wallpapers.len()];
                self.log_event(&format!("Импортировано обоев: {}", n));
                self.library_msg = Some((format!("Импортировано: {}", n), Instant::now()));
            }
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 40.0 * s));
            let cols = 4;
            let tw = (region.width() - (cols as f32 - 1.0) * 12.0 * s) / cols as f32;
            let th = 168.0 * s;
            let mut to_delete: Option<usize> = None;
            let mut to_apply: Option<String> = None;
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(12.0 * s, 12.0 * s);
                        for (i, name) in names.iter().enumerate() {
                            let (tr, tresp) = ui.allocate_exact_size(Vec2::new(tw, th), egui::Sense::click());
                            let is_act = *name == active;
                            ui.painter().rect_filled(tr, 6.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                            ui.painter().rect_stroke(tr, 6.0 * s, egui::Stroke::new(if is_act { 3.0_f32 * s } else { 1.5_f32 * s }, if is_act { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(150, 160, 210) }));
                            if let Some(t) = &thumbs[i] {
                                let t = t.clone();
                                let ir = Rect::from_min_size(tr.min + Vec2::new(6.0 * s, 6.0 * s), Vec2::new(tw - 12.0 * s, th - 46.0 * s));
                                ui.painter().image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                            }
                            let mut short = name.clone();
                            if short.chars().count() > 22 { short = short.chars().take(20).collect::<String>() + "…"; }
                            ui.painter().text(Pos2::new(tr.center().x, tr.bottom() - 20.0 * s), Align2::CENTER_CENTER, &short, FontId::proportional(16.0 * s), Color32::WHITE);
                            let dr = Rect::from_min_size(Pos2::new(tr.right() - 30.0 * s, tr.top() + 6.0 * s), Vec2::new(24.0 * s, 24.0 * s));
                            let dresp = ui.interact(dr, egui::Id::new(("ws_wp_del", i)), egui::Sense::click());
                            let pend = self.ws_pending_is(&format!("wp:{}", i));
                            crate::art::draw_trash(ui, dr, pend || dresp.hovered());
                            if dresp.clicked() {
                                if pend { to_delete = Some(i); self.ws_pending = None; } else { self.ws_pending = Some(format!("wp:{}", i)); }
                            } else if tresp.clicked() {
                                to_apply = Some(name.clone());
                            }
                        }
                    });
                });
            });
            let total: u64 = self.wallpapers.iter().map(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0)).sum();
            ui.painter().text(Pos2::new(pr.left() + pad, pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("Обоев: {} · {}", names.len(), fmt_size(total)), FontId::proportional(18.0 * s), Color32::from_gray(200));
            if let Some(n) = to_apply {
                self.cfg.wallpaper = n.clone();
                self.save_cfg();
                self.log_event(&format!("Обои применены: {}", n));
            }
            if let Some(i) = to_delete {
                if let Some(p) = self.wallpapers.get(i).cloned() {
                    let _ = fs::remove_file(&p);
                    let nm = names[i].clone();
                    self.wallpapers.remove(i);
                    self.thumbs.remove(i);
                    if self.cfg.wallpaper == nm {
                        self.cfg.wallpaper = self.wallpapers.first().map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string()).unwrap_or_default();
                    }
                    self.save_cfg();
                    self.log_event(&format!("Обои удалены: {}", nm));
                }
            }
            self.ws_toast(ui, s);
        });
    }

    pub(crate) fn ui_ws_logos(&mut self, ctx: &egui::Context) {
        for i in 0..5 { self.load_logo_thumb(ctx, i); }
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 900.0 * s;
        let ph = 560.0 * s;
        let thumbs = self.logo_thumbs.clone();
        let wp_names: Vec<String> = self.wallpapers.iter().map(|p| p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()).collect();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Мастерская логотипов", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Обновить", 930).clicked() {
                for i in 1..=5 {
                    let v = scan_images(&Path::new(&self.base).join("Logo").join(i.to_string()));
                    self.logo_paths[i - 1] = v.first().cloned();
                }
                self.logo_thumbs = vec![None; 5];
                self.logo_loaded_idx = -1;
            }
            let pad = 18.0 * s;
            let rh = 84.0 * s;
            let mut set_active: Option<usize> = None;
            let mut open_picker: Option<usize> = None;
            for i in 0..5usize {
                let cr = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.top() + pad + i as f32 * (rh + 10.0 * s)), Vec2::new(pw - pad * 2.0, rh));
                ui.painter().rect_filled(cr, 6.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                let act = self.cfg.logo_index == i;
                ui.painter().rect_stroke(cr, 6.0 * s, egui::Stroke::new(if act { 3.0_f32 * s } else { 1.5_f32 * s }, if act { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(150, 160, 210) }));
                let ir = Rect::from_min_size(cr.min + Vec2::new(10.0 * s, 10.0 * s), Vec2::new(100.0 * s, 64.0 * s));
                ui.painter().rect_filled(ir, 4.0 * s, Color32::from_rgb(28, 34, 64));
                if let Some(t) = &thumbs[i] {
                    let t = t.clone();
                    ui.painter().image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                outlined_text(ui, Pos2::new(cr.left() + 130.0 * s, cr.center().y), Align2::LEFT_CENTER, &format!("Слот {}", i + 1), 26.0 * s, Color32::WHITE);
                if act {
                    ui.painter().text(Pos2::new(cr.left() + 260.0 * s, cr.center().y), Align2::LEFT_CENTER, "активен", FontId::proportional(20.0 * s), Color32::from_rgb(140, 220, 140));
                }
                let ar = Rect::from_min_size(Pos2::new(cr.right() - 300.0 * s, cr.center().y - 24.0 * s), Vec2::new(140.0 * s, 48.0 * s));
                if self.ws_btn(ui, ar, s, "Активировать", 931 + i as u32).clicked() { set_active = Some(i); }
                let zr = Rect::from_min_size(Pos2::new(cr.right() - 150.0 * s, cr.center().y - 24.0 * s), Vec2::new(140.0 * s, 48.0 * s));
                if self.ws_btn(ui, zr, s, "Заменить", 941 + i as u32).clicked() { open_picker = Some(i); }
            }
            if let Some(i) = set_active {
                self.cfg.logo_index = i;
                self.logo_loaded_idx = -1;
                self.save_cfg();
                self.log_event(&format!("Логотип активирован: слот {}", i + 1));
            }
            if let Some(i) = open_picker { self.ws_picker = Some(i); }
            if let Some(slot) = self.ws_picker {
                let pk = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.top() + pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0));
                ui.painter().rect_filled(pk, 6.0 * s, Color32::from_rgba_unmultiplied(30, 36, 70, 240));
                ui.painter().rect_stroke(pk, 6.0 * s, egui::Stroke::new(2.5_f32 * s, Color32::from_rgb(255, 210, 60)));
                outlined_text(ui, Pos2::new(pk.left() + 14.0 * s, pk.top() + 24.0 * s), Align2::LEFT_CENTER, &format!("Источник для слота {}", slot + 1), 24.0 * s, Color32::WHITE);
                let xr = Rect::from_min_size(Pos2::new(pk.right() - 44.0 * s, pk.top()), Vec2::new(44.0 * s, 44.0 * s));
                if self.ws_btn(ui, xr, s, "X", 950).clicked() { self.ws_picker = None; }
                let body = Rect::from_min_size(Pos2::new(pk.left(), pk.top() + 48.0 * s), Vec2::new(pk.width(), pk.height() - 48.0 * s));
                let mut chosen: Option<String> = None;
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body), |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                        ui.set_width(body.width() - 12.0 * s);
                        for name in wp_names.iter() {
                            let (rr2, r2) = ui.allocate_exact_size(Vec2::new(body.width() - 12.0 * s, 40.0 * s), egui::Sense::click());
                            if r2.hovered() { ui.painter().rect_filled(rr2, 3.0 * s, Color32::from_rgb(70, 82, 140)); }
                            ui.painter().text(Pos2::new(rr2.left() + 10.0 * s, rr2.center().y), Align2::LEFT_CENTER, name, FontId::proportional(20.0 * s), Color32::WHITE);
                            if r2.clicked() { chosen = Some(name.clone()); }
                        }
                    });
                });
                if let Some(n) = chosen {
                    if let Some(src) = self.wallpapers.iter().find(|p| p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default() == n).cloned() {
                        let dir = Path::new(&self.base).join("Logo").join((slot + 1).to_string());
                        let _ = fs::create_dir_all(&dir);
                        for old in scan_images(&dir) { let _ = fs::remove_file(old); }
                        let _ = fs::copy(&src, dir.join("logo.png"));
                        self.logo_paths[slot] = Some(dir.join("logo.png"));
                        self.logo_thumbs[slot] = None;
                        self.logo_loaded_idx = -1;
                        self.ws_picker = None;
                        self.log_event(&format!("Логотип слота {} заменён на {}", slot + 1, n));
                    }
                }
            }
            self.ws_toast(ui, s);
        });
    }

    fn refresh_mp3(&mut self) {
        self.mp3_list = scan_audio(&Path::new(&self.base).join("MusicMP3"))
        .iter()
        .map(|p| (p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), p.to_string_lossy().to_string()))
        .collect();
    }

    pub(crate) fn ui_ws_music(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1100.0 * s;
        let ph = 620.0 * s;
        let tracks: Vec<String> = self.playlist.iter().map(|p| display_name(p)).collect();
        let mp3 = self.mp3_list.clone();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Мастерская музыки", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Обновить", 960).clicked() {
                self.playlist = scan_audio(&Path::new(&self.base).join("MusicOgg"));
                self.refresh_mp3();
            }
            let pad = 18.0 * s;
            let colw = (pw - pad * 3.0) / 2.0;
            let left = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(colw, ph - pad * 2.0 - 40.0 * s));
            let right = Rect::from_min_size(Pos2::new(pr.left() + pad * 2.0 + colw, pr.top() + pad), Vec2::new(colw, ph - pad * 2.0 - 40.0 * s));
            outlined_text(ui, Pos2::new(left.left(), left.top() - 0.0), Align2::LEFT_CENTER, "", 1.0, Color32::WHITE);
            let mut play: Option<usize> = None;
            let mut del: Option<usize> = None;
            let mut add: Option<String> = None;
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(left.width() - 12.0 * s);
                    for (i, name) in tracks.iter().enumerate() {
                        let (rr2, r2) = ui.allocate_exact_size(Vec2::new(left.width() - 12.0 * s, 46.0 * s), egui::Sense::hover());
                        ui.painter().rect_filled(rr2, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        let mut short = name.clone();
                        if short.chars().count() > 24 { short = short.chars().take(22).collect::<String>() + "…"; }
                        ui.painter().text(Pos2::new(rr2.left() + 10.0 * s, rr2.center().y), Align2::LEFT_CENTER, &short, FontId::proportional(19.0 * s), Color32::WHITE);
                        let prb = Rect::from_min_size(Pos2::new(rr2.right() - 96.0 * s, rr2.center().y - 18.0 * s), Vec2::new(44.0 * s, 36.0 * s));
                        if self.ws_btn(ui, prb, s, "▶", 961 + i as u32).clicked() { play = Some(i); }
                        let db = Rect::from_min_size(Pos2::new(rr2.right() - 46.0 * s, rr2.center().y - 18.0 * s), Vec2::new(44.0 * s, 36.0 * s));
                        let pend = self.ws_pending_is(&format!("tr:{}", i));
                        let dresp = ui.interact(db, egui::Id::new(("ws_tr_del", i)), egui::Sense::click());
                        crate::art::draw_trash(ui, db.shrink(6.0 * s), pend || dresp.hovered());
                        if dresp.clicked() {
                            if pend { del = Some(i); self.ws_pending = None; } else { self.ws_pending = Some(format!("tr:{}", i)); }
                        }
                        let _ = r2;
                    }
                });
            });
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(right.width() - 12.0 * s);
                    for (name, path) in mp3.iter() {
                        let (rr2, _) = ui.allocate_exact_size(Vec2::new(right.width() - 12.0 * s, 46.0 * s), egui::Sense::hover());
                        ui.painter().rect_filled(rr2, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        let mut short = name.clone();
                        if short.chars().count() > 24 { short = short.chars().take(22).collect::<String>() + "…"; }
                        ui.painter().text(Pos2::new(rr2.left() + 10.0 * s, rr2.center().y), Align2::LEFT_CENTER, &short, FontId::proportional(19.0 * s), Color32::WHITE);
                        let ab = Rect::from_min_size(Pos2::new(rr2.right() - 110.0 * s, rr2.center().y - 18.0 * s), Vec2::new(104.0 * s, 36.0 * s));
                        if self.ws_btn(ui, ab, s, "Добавить", 970).clicked() { add = Some(path.clone()); }
                    }
                });
            });
            ui.painter().text(Pos2::new(left.left(), pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("В плейлисте: {}", tracks.len()), FontId::proportional(18.0 * s), Color32::from_gray(200));
            ui.painter().text(Pos2::new(right.left(), pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("В MusicMP3: {}", mp3.len()), FontId::proportional(18.0 * s), Color32::from_gray(200));
            if let Some(i) = play {
                self.track_idx = i;
                self.spawn_track();
                self.log_event(&format!("Трек запущен: {}", tracks[i]));
            }
            if let Some(i) = del {
                if let Some(p) = self.playlist.get(i).cloned() {
                    let _ = fs::remove_file(&p);
                    self.playlist.remove(i);
                    if self.track_idx >= self.playlist.len() { self.track_idx = 0; }
                    self.log_event(&format!("Трек удалён: {}", tracks[i]));
                }
            }
            if let Some(path) = add {
                let src = PathBuf::from(&path);
                if let Some(f) = src.file_name() {
                    let dst = Path::new(&self.base).join("MusicOgg").join(f);
                    if fs::copy(&src, &dst).is_ok() {
                        self.playlist = scan_audio(&Path::new(&self.base).join("MusicOgg"));
                        self.mp3_list.retain(|(_, p)| *p != path);
                        self.log_event(&format!("Трек импортирован: {}", f.to_string_lossy()));
                    }
                }
            }
            self.ws_toast(ui, s);
        });
    }

    pub(crate) fn ui_ws_games(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1100.0 * s;
        let ph = 640.0 * s;
        let count = self.cfg.games.len();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Игры и ярлыки", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Обновить", 980).clicked() {}
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 40.0 * s));
            let mut del: Option<usize> = None;
            let mut launch: Option<usize> = None;
            let mut changed = false;
            let font = FontId::proportional(20.0 * s);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    for i in 0..count {
                        let (rr2, _) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 92.0 * s), egui::Sense::hover());
                        ui.painter().rect_filled(rr2, 6.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        ui.painter().rect_stroke(rr2, 6.0 * s, egui::Stroke::new(1.5_f32 * s, Color32::from_rgb(150, 160, 210)));
                        let nr = Rect::from_min_size(rr2.min + Vec2::new(10.0 * s, 8.0 * s), Vec2::new(rr2.width() - 320.0 * s, 36.0 * s));
                        let nresp = ui.put(nr, egui::TextEdit::singleline(&mut self.cfg.games[i].name).frame(false).font(font.clone()).text_color(Color32::WHITE));
                        if nresp.changed() { changed = true; }
                        let dr = Rect::from_min_size(Pos2::new(rr2.left() + 10.0 * s, rr2.top() + 48.0 * s), Vec2::new(rr2.width() - 320.0 * s, 34.0 * s));
                        let dresp = ui.put(dr, egui::TextEdit::singleline(&mut self.cfg.games[i].description).frame(false).hint_text("Описание").font(font.clone()).text_color(Color32::from_gray(210)));
                        if dresp.changed() { changed = true; }
                        let diff = self.cfg.games[i].difficulty.min(4);
                        let db = Rect::from_min_size(Pos2::new(rr2.right() - 300.0 * s, rr2.center().y - 22.0 * s), Vec2::new(150.0 * s, 44.0 * s));
                        if self.ws_btn(ui, db, s, DIFF_NAMES[diff], 981).clicked() {
                            self.cfg.games[i].difficulty = (diff + 1) % 5;
                            changed = true;
                        }
                        ui.painter().text(db.center(), Align2::CENTER_CENTER, DIFF_NAMES[self.cfg.games[i].difficulty.min(4)], FontId::proportional(20.0 * s), DIFF_COLORS[self.cfg.games[i].difficulty.min(4)]);
                        let lb = Rect::from_min_size(Pos2::new(rr2.right() - 140.0 * s, rr2.center().y - 22.0 * s), Vec2::new(80.0 * s, 44.0 * s));
                        if self.ws_btn(ui, lb, s, "Запуск", 982).clicked() { launch = Some(i); }
                        let xb = Rect::from_min_size(Pos2::new(rr2.right() - 52.0 * s, rr2.center().y - 22.0 * s), Vec2::new(44.0 * s, 44.0 * s));
                        let pend = self.ws_pending_is(&format!("gm:{}", i));
                        let xresp = ui.interact(xb, egui::Id::new(("ws_gm_del", i)), egui::Sense::click());
                        crate::art::draw_trash(ui, xb.shrink(8.0 * s), pend || xresp.hovered());
                        if xresp.clicked() {
                            if pend { del = Some(i); self.ws_pending = None; } else { self.ws_pending = Some(format!("gm:{}", i)); }
                        }
                    }
                });
            });
            ui.painter().text(Pos2::new(pr.left() + pad, pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("Игр в библиотеке: {}", count), FontId::proportional(18.0 * s), Color32::from_gray(200));
            if changed { self.save_cfg(); }
            if let Some(i) = del {
                let nm = self.cfg.games[i].name.clone();
                self.cfg.games.remove(i);
                self.save_cfg();
                self.log_event(&format!("Игра удалена: {}", nm));
            }
            if let Some(i) = launch { self.launch_game(i, ctx); }
            self.ws_toast(ui, s);
        });
    }

    fn run_diag(&mut self) {
        let mut v: Vec<(String, bool, String)> = Vec::new();
        let base = Path::new(&self.base);
        for (label, p) in [
            ("Папка обоев", base.join("wallpaper")),
            ("Папка логотипов", base.join("Logo")),
            ("Папка музыки", base.join("MusicOgg")),
            ("Папка UI", base.join("UI")),
        ] {
            let ok = p.is_dir();
            v.push((label.to_string(), ok, p.to_string_lossy().to_string()));
        }
        let font_ok = ["font.ttf", "font.otf", "Font.ttf", "UI/font.ttf", "UI/font.otf"].iter().any(|f| base.join(f).is_file());
        v.push(("Шрифт интерфейса".to_string(), font_ok, "font.ttf / UI/font.ttf".to_string()));
        for bin in ["mpv", "qdbus6", "steam", "firefox", "discord", "kate", "du"] {
            let ok = Command::new("which").arg(bin).output().map(|o| o.status.success()).unwrap_or(false);
            v.push((format!("Бинарник {}", bin), ok, if ok { "найден в PATH" } else { "не найден" }.to_string()));
        }
        let acts = Command::new("qdbus6").arg("org.kde.ActivityManager").arg("/ActivityManager/Activities").arg("ListActivities").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        for (label, uuid) in [("Activity синглплеер", &self.uuid_singleplayer), ("Activity мультиплеер", &self.uuid_multiplayer), ("Activity мультизадачное", &self.uuid_multitasking), ("Activity мастерская", &self.uuid_workshop)] {
            let ok = acts.contains(uuid.as_str());
            v.push((label.to_string(), ok, if ok { "существует" } else { "не найдена в KWin" }.to_string()));
        }
        let cfg_dir = Path::new(&self.home).join(".config/calamity_launcher");
        let ok = cfg_dir.is_dir();
        v.push(("Конфиг лаунчера".to_string(), ok, cfg_dir.to_string_lossy().to_string()));
        self.diag = v;
        self.log_event("Диагностика окружения выполнена.");
    }

    pub(crate) fn ui_ws_diag(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 950.0 * s;
        let ph = 620.0 * s;
        let rows = self.diag.clone();
        let okc = rows.iter().filter(|(_, ok, _)| *ok).count();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Диагностика окружения", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Проверить снова", 990).clicked() { self.run_diag(); }
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad + 30.0 * s), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 70.0 * s));
            ui.painter().text(Pos2::new(pr.left() + pad, pr.top() + pad + 8.0 * s), Align2::LEFT_CENTER, &format!("Проверок пройдено: {} из {}", okc, rows.len()), FontId::proportional(22.0 * s), if okc == rows.len() { Color32::from_rgb(140, 220, 140) } else { Color32::from_rgb(255, 200, 90) });
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    for (label, ok, detail) in rows.iter() {
                        let (rr2, _) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 40.0 * s), egui::Sense::hover());
                        let c = if *ok { Color32::from_rgb(120, 230, 150) } else { Color32::from_rgb(240, 90, 90) };
                        ui.painter().circle_filled(Pos2::new(rr2.left() + 12.0 * s, rr2.center().y), 6.0 * s, c);
                        ui.painter().text(Pos2::new(rr2.left() + 30.0 * s, rr2.center().y), Align2::LEFT_CENTER, label, FontId::proportional(20.0 * s), Color32::WHITE);
                        ui.painter().text(Pos2::new(rr2.right() - 10.0 * s, rr2.center().y), Align2::RIGHT_CENTER, detail, FontId::proportional(16.0 * s), Color32::from_gray(180));
                    }
                });
            });
            self.ws_toast(ui, s);
        });
    }

    fn refresh_backups(&mut self) {
        let dir = Path::new(&self.home).join(".config/calamity_launcher/backups");
        let mut v: Vec<(String, String, u64)> = Vec::new();
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() && p.extension().map(|x| x == "json").unwrap_or(false) {
                    let md = fs::metadata(&p).ok();
                    let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
                    let date = md.and_then(|m| m.modified().ok()).map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d.%m.%Y %H:%M").to_string()).unwrap_or_default();
                    v.push((p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), date, size));
                }
            }
        }
        v.sort_by(|a, b| b.1.cmp(&a.1));
        self.backups = v;
    }

    pub(crate) fn ui_ws_backups(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 950.0 * s;
        let ph = 560.0 * s;
        let rows = self.backups.clone();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Резервные копии конфига", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Создать копию", 1000).clicked() {
                let dir = Path::new(&self.home).join(".config/calamity_launcher/backups");
                let _ = fs::create_dir_all(&dir);
                let name = format!("config-{}.json", now_secs() as u64);
                if let Ok(txt) = serde_json::to_string_pretty(&self.cfg) {
                    let _ = fs::write(dir.join(&name), txt);
                    self.log_event(&format!("Создана резервная копия: {}", name));
                }
                self.refresh_backups();
            }
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 40.0 * s));
            let mut restore: Option<String> = None;
            let mut del: Option<String> = None;
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    for (name, date, size) in rows.iter() {
                        let (rr2, _) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 56.0 * s), egui::Sense::hover());
                        ui.painter().rect_filled(rr2, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        ui.painter().text(Pos2::new(rr2.left() + 10.0 * s, rr2.center().y - 10.0 * s), Align2::LEFT_CENTER, name, FontId::proportional(19.0 * s), Color32::WHITE);
                        ui.painter().text(Pos2::new(rr2.left() + 10.0 * s, rr2.center().y + 12.0 * s), Align2::LEFT_CENTER, &format!("{} · {}", date, fmt_size(*size)), FontId::proportional(15.0 * s), Color32::from_gray(180));
                        let rb = Rect::from_min_size(Pos2::new(rr2.right() - 250.0 * s, rr2.center().y - 20.0 * s), Vec2::new(150.0 * s, 40.0 * s));
                        let pend_r = self.ws_pending_is(&format!("rs:{}", name));
                        if self.ws_btn(ui, rb, s, if pend_r { "Точно?" } else { "Восстановить" }, 1001).clicked() {
                            if pend_r { restore = Some(name.clone()); self.ws_pending = None; } else { self.ws_pending = Some(format!("rs:{}", name)); }
                        }
                        let xb = Rect::from_min_size(Pos2::new(rr2.right() - 90.0 * s, rr2.center().y - 20.0 * s), Vec2::new(80.0 * s, 40.0 * s));
                        let pend_d = self.ws_pending_is(&format!("bd:{}", name));
                        if self.ws_btn(ui, xb, s, if pend_d { "Точно?" } else { "Удалить" }, 1002).clicked() {
                            if pend_d { del = Some(name.clone()); self.ws_pending = None; } else { self.ws_pending = Some(format!("bd:{}", name)); }
                        }
                    }
                });
            });
            ui.painter().text(Pos2::new(pr.left() + pad, pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("Копий: {}", rows.len()), FontId::proportional(18.0 * s), Color32::from_gray(200));
            if let Some(n) = restore {
                let src = Path::new(&self.home).join(".config/calamity_launcher/backups").join(&n);
                let dst = Path::new(&self.home).join(".config/calamity_launcher/config.json");
                if fs::copy(&src, &dst).is_ok() {
                    if let Ok(txt) = fs::read_to_string(&dst) {
                        if let Ok(c) = serde_json::from_str(&txt) { self.cfg = c; }
                    }
                    self.logo_loaded_idx = -1;
                    self.bg_name = String::new();
                    self.log_event(&format!("Конфиг восстановлен из {}", n));
                    self.library_msg = Some(("Конфиг восстановлен.".to_string(), Instant::now()));
                }
            }
            if let Some(n) = del {
                let _ = fs::remove_file(Path::new(&self.home).join(".config/calamity_launcher/backups").join(&n));
                self.log_event(&format!("Копия удалена: {}", n));
                self.refresh_backups();
            }
            self.ws_toast(ui, s);
        });
    }

    fn refresh_logs(&mut self) {
        let p = Path::new(&self.home).join(".config/calamity_launcher/launcher.log");
        self.logs = fs::read_to_string(&p).map(|t| t.lines().rev().take(400).map(|l| l.to_string()).collect::<Vec<_>>()).unwrap_or_default();
        self.logs.reverse();
    }

    pub(crate) fn ui_ws_logs(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1100.0 * s;
        let ph = 640.0 * s;
        let lines = self.logs.clone();
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Журнал мастерской", s, pw, ph, View::SettingsHub);
            let rr = Self::ws_right_rect(pr, s, pw, ui.ctx().screen_rect().height());
            if self.ws_btn(ui, rr, s, "Очистить", 1010).clicked() {
                let _ = fs::write(Path::new(&self.home).join(".config/calamity_launcher/launcher.log"), "");
                self.refresh_logs();
            }
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 40.0 * s));
            ui.painter().rect_filled(region, 4.0 * s, Color32::from_rgba_unmultiplied(24, 29, 58, 230));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region.shrink(8.0 * s)), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 24.0 * s);
                    if lines.is_empty() {
                        ui.label(egui::RichText::new("Журнал пуст. Действия мастерской появятся здесь.").size(18.0 * s).color(Color32::from_gray(170)));
                    }
                    for l in lines.iter() {
                        ui.label(egui::RichText::new(l).size(16.0 * s).family(egui::FontFamily::Monospace).color(Color32::from_gray(215)));
                    }
                });
            });
            ui.painter().text(Pos2::new(pr.left() + pad, pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("Записей: {}", lines.len()), FontId::proportional(18.0 * s), Color32::from_gray(200));
            self.ws_toast(ui, s);
        });
    }
}
