use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Vec2};
use std::fs;
use std::time::Instant;

use crate::app::{LauncherApp, View};
use crate::art::outlined_text;
use crate::config::IdeEntry;
use crate::util::display_name;

fn pxw(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    crate::art::px(ui, o, k, x, y, w, h, c);
}

fn s_icon(ui: &egui::Ui, r: Rect, sil: &[(i32, i32, i32, i32, Color32)], detail: &[(i32, i32, i32, i32, Color32)]) {
    let k = r.height() / 16.0;
    let o = r.min;
    let ol = Color32::from_rgb(16, 18, 30);
    for (x, y, w, h, _) in sil { pxw(ui, o, k, (x - 1) as f32, (y - 1) as f32, (w + 2) as f32, (h + 2) as f32, ol); }
    for (x, y, w, h, c) in sil { pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c); }
    for (x, y, w, h, c) in detail { pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c); }
}

pub(crate) fn icon_eye(ui: &egui::Ui, r: Rect) {
    let w = Color32::from_rgb(235, 240, 250);
    let sil = [(4, 5, 8, 1, w), (2, 6, 12, 4, w), (4, 10, 8, 1, w)];
    let detail = [(6, 6, 4, 4, Color32::from_rgb(70, 130, 200)), (7, 7, 2, 2, Color32::from_rgb(20, 26, 44)), (6, 6, 1, 1, Color32::from_rgb(255, 255, 255))];
    s_icon(ui, r, &sil, &detail);
}

pub(crate) fn icon_move(ui: &egui::Ui, r: Rect) {
    let c = Color32::from_rgb(140, 220, 140);
    let sil = [(7, 3, 2, 10, c), (3, 7, 10, 2, c), (6, 1, 4, 2, c), (6, 13, 4, 2, c), (1, 6, 2, 4, c), (13, 6, 2, 4, c)];
    let detail = [(7, 3, 1, 10, Color32::from_rgb(190, 250, 190)), (3, 7, 10, 1, Color32::from_rgb(190, 250, 190))];
    s_icon(ui, r, &sil, &detail);
}

impl LauncherApp {
    pub(crate) fn ui_workshop(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 1160.0 * s;
        let ph = 660.0 * s;
        let ides = self.cfg.ides.clone();
        let choice = self.cfg.ide_choice;
        let dir = format!("{}/calamity_launcher", self.home);
        let mut files: Vec<String> = Vec::new();
        if let Ok(rd) = fs::read_dir(format!("{}/src", dir)) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "rs").unwrap_or(false) {
                    files.push(format!("src/{}", p.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
        }
        if let Ok(rd) = fs::read_dir(format!("{}/src/ui", dir)) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "rs").unwrap_or(false) {
                    files.push(format!("src/ui/{}", p.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
        }
        files.sort();
        let font = FontId::proportional(20.0 * s);
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Мастерская — среды разработки", s, pw, ph, View::Menu);
            let pad = 18.0 * s;
            let colw = (pw - pad * 3.0) / 2.0;
            let left = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(colw, ph - pad * 2.0));
            let right = Rect::from_min_size(Pos2::new(pr.left() + pad * 2.0 + colw, pr.top() + pad), Vec2::new(colw, ph - pad * 2.0));
            outlined_text(ui, Pos2::new(left.left(), left.top() + 16.0 * s), Align2::LEFT_CENTER, "Среды разработки", 26.0 * s, Color32::WHITE);
            outlined_text(ui, Pos2::new(right.left(), right.top() + 16.0 * s), Align2::LEFT_CENTER, "Исходники лаунчера", 26.0 * s, Color32::WHITE);
            let mut launch: Option<usize> = None;
            let mut set_choice: Option<usize> = None;
            let mut del: Option<usize> = None;
            let mut open_file: Option<String> = None;
            let mut rebuild = false;
            let mut add = false;
            let lrows = Rect::from_min_size(Pos2::new(left.left(), left.top() + 40.0 * s), Vec2::new(colw, left.height() - 40.0 * s - 150.0 * s));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(lrows), |ui| {
                egui::ScrollArea::vertical().id_salt("ws_ide_list").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(colw - 12.0 * s);
                    if ides.is_empty() {
                        ui.label(RichText::new("Пока пусто. Добавь свою IDE ниже.").size(18.0 * s).color(Color32::from_gray(170)));
                    }
                    for (i, ide) in ides.iter().enumerate() {
                        let (rr, _) = ui.allocate_exact_size(Vec2::new(colw - 12.0 * s, 64.0 * s), egui::Sense::hover());
                        let act = choice == Some(i);
                        ui.painter().rect_filled(rr, 6.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        ui.painter().rect_stroke(rr, 6.0 * s, egui::Stroke::new(if act { 2.5_f32 * s } else { 1.5_f32 * s }, if act { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(150, 160, 210) }));
                        outlined_text(ui, Pos2::new(rr.left() + 10.0 * s, rr.top() + 18.0 * s), Align2::LEFT_CENTER, &ide.name, 22.0 * s, Color32::WHITE);
                        ui.painter().text(Pos2::new(rr.left() + 10.0 * s, rr.top() + 44.0 * s), Align2::LEFT_CENTER, &ide.exec, FontId::proportional(14.0 * s), Color32::from_gray(170));
                        let ob = Rect::from_min_size(Pos2::new(rr.right() - 250.0 * s, rr.center().y - 20.0 * s), Vec2::new(90.0 * s, 40.0 * s));
                        if self.ws_btn(ui, ob, s, "Открыть", 1200 + i as u32).clicked() { launch = Some(i); }
                        let cb = Rect::from_min_size(Pos2::new(rr.right() - 150.0 * s, rr.center().y - 20.0 * s), Vec2::new(100.0 * s, 40.0 * s));
                        if self.ws_btn(ui, cb, s, if act { "Редактор ✓" } else { "Редактор" }, 1210 + i as u32).clicked() { set_choice = Some(i); }
                        let xb = Rect::from_min_size(Pos2::new(rr.right() - 44.0 * s, rr.center().y - 20.0 * s), Vec2::new(40.0 * s, 40.0 * s));
                        let pend = self.ws_pending_is(&format!("ide:{}", i));
                        let xr = ui.interact(xb, egui::Id::new(("ide_del", i)), egui::Sense::click());
                        crate::art::draw_trash(ui, xb.shrink(8.0 * s), pend || xr.hovered());
                        if xr.clicked() {
                            if pend { del = Some(i); self.ws_pending = None; } else { self.ws_pending = Some(format!("ide:{}", i)); }
                        }
                    }
                });
            });
            let nr = Rect::from_min_size(Pos2::new(left.left(), left.bottom() - 140.0 * s), Vec2::new(colw, 40.0 * s));
            ui.painter().rect_filled(nr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
            ui.put(nr.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.ide_name).frame(false).hint_text("Название (Rider, IntelliJ IDEA…)").font(font.clone()).text_color(Color32::WHITE));
            let er = Rect::from_min_size(Pos2::new(left.left(), left.bottom() - 94.0 * s), Vec2::new(colw, 40.0 * s));
            ui.painter().rect_filled(er, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
            ui.put(er.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.ide_exec).frame(false).hint_text("Команда или путь (rider, idea, /opt/…)").font(font.clone()).text_color(Color32::WHITE));
            let ab = Rect::from_min_size(Pos2::new(left.left(), left.bottom() - 48.0 * s), Vec2::new(colw, 44.0 * s));
            if self.ws_btn(ui, ab, s, "Добавить среду", 1220).clicked() { add = true; }
            let rrows = Rect::from_min_size(Pos2::new(right.left(), right.top() + 40.0 * s), Vec2::new(colw, right.height() - 40.0 * s - 120.0 * s));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rrows), |ui| {
                egui::ScrollArea::vertical().id_salt("ws_files_list").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(colw - 12.0 * s);
                    for (fi, f) in files.iter().enumerate() {
                        let (rr, _) = ui.allocate_exact_size(Vec2::new(colw - 12.0 * s, 44.0 * s), egui::Sense::hover());
                        ui.painter().rect_filled(rr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        ui.painter().text(Pos2::new(rr.left() + 10.0 * s, rr.center().y), Align2::LEFT_CENTER, f, FontId::proportional(18.0 * s), Color32::WHITE);
                        let ob = Rect::from_min_size(Pos2::new(rr.right() - 100.0 * s, rr.center().y - 18.0 * s), Vec2::new(90.0 * s, 36.0 * s));
                        if self.ws_btn(ui, ob, s, "Открыть", 1230 + fi as u32).clicked() { open_file = Some(f.clone()); }
                    }
                });
            });
            let rb = Rect::from_min_size(Pos2::new(right.left(), right.bottom() - 104.0 * s), Vec2::new(colw, 56.0 * s));
            if self.ws_btn(ui, rb, s, "Пересобрать и перезапустить", 1240).clicked() { rebuild = true; }
            ui.painter().text(Pos2::new(right.left(), right.bottom() - 26.0 * s), Align2::LEFT_CENTER, "Правки применяются после перезапуска лаунчера.", FontId::proportional(16.0 * s), Color32::from_gray(190));
            if let Some(i) = launch {
                if let Some(ide) = ides.get(i) {
                    self.run_cmd(&format!("{} &", ide.exec));
                    self.log_event(&format!("Запущена среда: {}", ide.name));
                }
            }
            if let Some(i) = set_choice {
                self.cfg.ide_choice = Some(i);
                self.save_cfg();
                self.log_event(&format!("Редактор исходников: {}", ides[i].name));
            }
            if let Some(i) = del {
                let nm = ides[i].name.clone();
                self.cfg.ides.remove(i);
                self.cfg.ide_choice = match self.cfg.ide_choice {
                    Some(c) if c == i => None,
                    Some(c) if c > i => Some(c - 1),
                    other => other,
                };
                self.save_cfg();
                self.log_event(&format!("Среда удалена: {}", nm));
            }
            if add {
                let n = self.ide_name.trim().to_string();
                let e = self.ide_exec.trim().to_string();
                if n.is_empty() || e.is_empty() {
                    self.library_msg = Some(("Заполни название и команду среды.".to_string(), Instant::now()));
                } else {
                    self.cfg.ides.push(IdeEntry { name: n.clone(), exec: e });
                    self.ide_name.clear();
                    self.ide_exec.clear();
                    self.save_cfg();
                    self.log_event(&format!("Добавлена среда: {}", n));
                }
            }
            if let Some(f) = open_file {
                let editor = self.cfg.ide_choice
                    .and_then(|i| self.cfg.ides.get(i))
                    .map(|x| x.exec.clone())
                    .unwrap_or_else(|| "kate".to_string());
                self.run_cmd(&format!("{} {}/{} &", editor, dir, f));
                self.log_event(&format!("Открыт исходник {} в {}", f, editor));
            }
            if rebuild {
                self.log_event("Запущена пересборка и перезапуск лаунчера.");
                self.run_cmd(&format!("cd {} && cargo build --release && nohup {}/target/release/calamity_launcher >/dev/null 2>&1 &", dir, dir));
                self.library_msg = Some(("Пересборка запущена — лаунчер перезапустится.".to_string(), Instant::now()));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            self.ws_toast(ui, s);
        });
    }

    pub(crate) fn ui_set_visibility(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 820.0 * s;
        let ph = 600.0 * s;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Видимость элементов", s, pw, ph, View::SettingsHub);
            let pad = 24.0 * s;
            ui.style_mut().spacing.icon_width = 26.0 * s;
            ui.style_mut().spacing.icon_spacing = 12.0 * s;
            ui.style_mut().spacing.interact_size = Vec2::new(26.0 * s, 26.0 * s);
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    outlined_text(ui, Pos2::new(region.left(), ui.cursor().top() + 14.0 * s), Align2::LEFT_CENTER, "Элементы интерфейса", 26.0 * s, Color32::WHITE);
                    ui.add_space(34.0 * s);
                    let mut changed = false;
                    for (flag, label) in [
                        (&mut self.cfg.clock_on, "Часы"),
                                                                          (&mut self.cfg.show_logo, "Логотип"),
                                                                          (&mut self.cfg.show_menu, "Меню"),
                                                                          (&mut self.cfg.show_bar, "Панель"),
                    ] {
                        if ui.checkbox(flag, RichText::new(label).size(26.0 * s).color(Color32::WHITE)).changed() { changed = true; }
                        ui.add_space(8.0 * s);
                    }
                    ui.add_space(14.0 * s);
                    outlined_text(ui, Pos2::new(region.left(), ui.cursor().top() + 14.0 * s), Align2::LEFT_CENTER, "Кнопки панели", 26.0 * s, Color32::WHITE);
                    ui.add_space(34.0 * s);
                    for (flag, label) in [
                        (&mut self.cfg.b_gallery, "Галерея"),
                                                                          (&mut self.cfg.b_logo, "Логотип"),
                                                                          (&mut self.cfg.b_music, "Музыка"),
                                                                          (&mut self.cfg.b_playlist, "Плейлист"),
                                                                          (&mut self.cfg.b_hide, "Скрыть"),
                    ] {
                        if ui.checkbox(flag, RichText::new(label).size(26.0 * s).color(Color32::WHITE)).changed() { changed = true; }
                        ui.add_space(8.0 * s);
                    }
                    if changed { self.save_cfg(); }
                });
            });
            self.ws_toast(ui, s);
        });
    }

    pub(crate) fn ui_set_position(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 820.0 * s;
        let ph = 360.0 * s;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Позиции элементов", s, pw, ph, View::SettingsHub);
            let pad = 24.0 * s;
            let b1 = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.top() + pad + 10.0 * s), Vec2::new(pw - pad * 2.0, 64.0 * s));
            if self.ws_btn(ui, b1, s, "Редактировать положение элементов", 1110).clicked() {
                self.backup_cfg = Some(self.cfg.clone());
                self.cfg.edit_mode = true;
                self.view = View::Menu;
            }
            let b2 = Rect::from_min_size(Pos2::new(pr.left() + pad, b1.bottom() + 16.0 * s), Vec2::new(pw - pad * 2.0, 64.0 * s));
            if self.ws_btn(ui, b2, s, "Сбросить позиции к стандартным", 1111).clicked() {
                self.cfg.logo_pos = [0.05, 0.15];
                self.cfg.clock_pos = [0.5, 0.1];
                self.cfg.menu_pos = [0.07, 0.25];
                self.cfg.bar_pos = [0.015, 0.92];
                self.save_cfg();
                self.log_event("Позиции элементов сброшены к стандартным.");
                self.library_msg = Some(("Позиции сброшены.".to_string(), Instant::now()));
            }
            ui.painter().text(Pos2::new(pr.center().x, b2.bottom() + 34.0 * s), Align2::CENTER_CENTER, "В режиме редактирования элементы перетаскиваются мышью,\nвнизу появляются кнопки Сохранить / Отменить / Выйти.", FontId::proportional(19.0 * s), Color32::from_gray(200));
            self.ws_toast(ui, s);
        });
    }



    pub(crate) fn ui_playlist(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 900.0 * s;
        let ph = 600.0 * s;
        let names: Vec<String> = self.playlist.iter().map(|p| display_name(p)).collect();
        let cur = self.track_idx;
        let playing = self.playing;
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Плейлист", s, pw, ph, View::Menu);
            let pad = 18.0 * s;
            let region = Rect::from_min_size(pr.min + Vec2::new(pad, pad), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 30.0 * s));
            let mut pick: Option<usize> = None;
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    for (i, name) in names.iter().enumerate() {
                        let (rr, _) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 48.0 * s), egui::Sense::hover());
                        let act = i == cur && playing;
                        ui.painter().rect_filled(rr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        ui.painter().rect_stroke(rr, 4.0 * s, egui::Stroke::new(if act { 2.5_f32 * s } else { 1.0_f32 * s }, if act { Color32::from_rgb(140, 220, 140) } else { Color32::from_rgb(150, 160, 210) }));
                        if act { ui.painter().circle_filled(Pos2::new(rr.left() + 14.0 * s, rr.center().y), 5.0 * s, Color32::from_rgb(140, 220, 140)); }
                        ui.painter().text(Pos2::new(rr.left() + 30.0 * s, rr.center().y), Align2::LEFT_CENTER, name, FontId::proportional(20.0 * s), Color32::WHITE);
                        let pb = Rect::from_min_size(Pos2::new(rr.right() - 60.0 * s, rr.center().y - 18.0 * s), Vec2::new(50.0 * s, 36.0 * s));
                        if self.ws_btn(ui, pb, s, "▶", 1120 + i as u32).clicked() { pick = Some(i); }
                    }
                });
            });
            if let Some(i) = pick {
                self.track_idx = i;
                self.spawn_track();
            }
            ui.painter().text(Pos2::new(pr.left() + pad, pr.bottom() - 14.0 * s), Align2::LEFT_CENTER, &format!("Треков: {}", names.len()), FontId::proportional(18.0 * s), Color32::from_gray(200));
            self.ws_toast(ui, s);
        });
    }
}
