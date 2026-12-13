use eframe::egui;
use egui::{Align2, Color32, Pos2, Rect, RichText, Vec2};

use crate::app::{LauncherApp, View};
use crate::art::{frame_button, frame_panel, outlined_text};
use crate::config::MONTHS;
use crate::util::{display_name, format_t};

fn pxw(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    crate::art::px(ui, o, k, x, y, w, h, c);
}

fn draw_px_icon(ui: &egui::Ui, r: Rect, sil: &[(i32, i32, i32, i32, Color32)], detail: &[(i32, i32, i32, i32, Color32)]) {
    let k = r.height() / 16.0;
    let o = r.min;
    let outline = Color32::from_rgb(16, 18, 30);
    for (x, y, w, h, _c) in sil {
        pxw(ui, o, k, (x - 1) as f32, (y - 1) as f32, (w + 2) as f32, (h + 2) as f32, outline);
    }
    for (x, y, w, h, c) in sil {
        pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c);
    }
    for (x, y, w, h, c) in detail {
        pxw(ui, o, k, *x as f32, *y as f32, *w as f32, *h as f32, *c);
    }
}

fn draw_icon_sleep(ui: &egui::Ui, r: Rect) {
    let moon = Color32::from_rgb(240, 230, 180);
    let moon_d = Color32::from_rgb(200, 190, 140);
    let z = Color32::from_rgb(180, 200, 235);
    let star = Color32::from_rgb(235, 245, 255);
    let sil: [(i32, i32, i32, i32, Color32); 16] = [
        (6,2,3,1,moon),(4,3,3,1,moon),(3,4,2,1,moon),(2,6,2,2,moon),
        (3,8,2,1,moon),(4,9,3,1,moon),(6,10,3,1,moon),(9,3,1,6,moon),
        (11,8,4,1,z),(14,9,1,1,z),(13,10,1,1,z),(12,11,1,1,z),(11,12,4,1,z),
        (12,3,3,1,z),(14,4,1,1,z),(12,6,3,1,z),
    ];
    let detail: [(i32, i32, i32, i32, Color32); 8] = [
        (8,4,1,1,moon_d),(8,6,1,2,moon_d),(8,9,1,1,moon_d),(5,2,1,1,star),
        (10,5,1,1,star),(15,7,1,1,star),(13,5,1,1,z),(6,3,1,1,star),
    ];
    draw_px_icon(ui, r, &sil, &detail);
}

fn draw_icon_reboot(ui: &egui::Ui, r: Rect) {
    let c = Color32::from_rgb(140, 220, 140);
    let sil: [(i32, i32, i32, i32, Color32); 11] = [
        (6,2,4,1,c),(4,3,2,1,c),(10,3,2,1,c),(3,5,1,4,c),(12,5,1,4,c),
        (4,9,2,1,c),(10,9,2,1,c),(6,10,4,1,c),
        (12,1,2,1,c),(14,2,1,3,c),(11,3,1,1,c),
    ];
    let c_d = Color32::from_rgb(90, 170, 90);
    let c_l = Color32::from_rgb(190, 250, 190);
    let detail: [(i32, i32, i32, i32, Color32); 6] = [
        (10,9,2,1,c_d),(6,10,4,1,c_d),(12,7,1,2,c_d),
        (6,2,2,1,c_l),(4,3,1,1,c_l),(3,5,1,2,c_l),
    ];
    draw_px_icon(ui, r, &sil, &detail);
}

fn draw_icon_power(ui: &egui::Ui, r: Rect) {
    let c = Color32::from_rgb(230, 90, 90);
    let sil: [(i32, i32, i32, i32, Color32); 8] = [
        (7,1,2,6,c),
        (5,4,2,1,c),(9,4,2,1,c),(4,6,1,4,c),(11,6,1,4,c),
        (5,10,2,1,c),(9,10,2,1,c),(6,11,4,1,c),
    ];
    let c_d = Color32::from_rgb(180, 60, 60);
    let c_l = Color32::from_rgb(255, 140, 140);
    let detail: [(i32, i32, i32, i32, Color32); 5] = [
        (11,6,1,4,c_d),(9,10,2,1,c_d),(9,4,2,1,c_d),
        (4,6,1,4,c_l),(7,1,1,6,c_l),
    ];
    draw_px_icon(ui, r, &sil, &detail);
}

impl LauncherApp {
    pub(crate) fn ui_edit_controls(&mut self, ctx: &egui::Context) {
        if !self.cfg.edit_mode { return; }
        let r = ctx.screen_rect();
        egui::Area::new(egui::Id::new("edit_controls"))
        .fixed_pos(Pos2::new(r.max.x - 500.0, r.max.y - 90.0))
        .show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_black_alpha(230)).rounding(12.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if ui.button(RichText::new("Сохранить").size(18.0)).clicked() {
                        self.cfg.edit_mode = false;
                        self.backup_cfg = None;
                        self.save_cfg();
                    }
                    if ui.button(RichText::new("Отменить").size(18.0)).clicked() {
                        if let Some(b) = self.backup_cfg.take() {
                            self.cfg = b;
                            self.save_cfg();
                        }
                        self.cfg.edit_mode = false;
                    }
                    if ui.button(RichText::new("Выйти").size(18.0)).clicked() {
                        self.cfg.edit_mode = false;
                        self.backup_cfg = None;
                        self.save_cfg();
                    }
                });
            });
        });
    }

    pub(crate) fn ui_clock(&mut self, ctx: &egui::Context) {
        let now = chrono::Local::now();
        use chrono::{Datelike, Timelike};
        let tstr = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
        let dstr = format!("{} {} {} г.", now.day(), MONTHS[now.month0() as usize], now.year());
        let r = ctx.screen_rect();
        let p = self.cfg.clock_pos;
        egui::Area::new(egui::Id::new("clock")).fixed_pos(Pos2::new(p[0] * r.width(), p[1] * r.height())).show(ctx, |ui| {
            let tgal = ctx.fonts(|f| f.layout_no_wrap(tstr.clone(), egui::FontId::monospace(56.0), Color32::WHITE));
            let dgal = ctx.fonts(|f| f.layout_no_wrap(dstr.clone(), egui::FontId::proportional(26.0), Color32::from_gray(200)));
            let w = tgal.size().x.max(dgal.size().x) + 44.0;
            let h = tgal.size().y + dgal.size().y + 30.0;
            let (rect, _resp) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
            ui.painter().rect_filled(rect, 10.0, Color32::from_rgba_unmultiplied(20, 26, 50, 235));
            ui.painter().rect_stroke(rect, 10.0, egui::Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(150, 160, 210, 90)));
            let tpos = Pos2::new(rect.center().x - tgal.size().x / 2.0, rect.top() + 12.0);
            ui.painter().galley(tpos, tgal.clone(), Color32::WHITE);
            let dpos = Pos2::new(rect.center().x - dgal.size().x / 2.0, tpos.y + tgal.size().y + 6.0);
            ui.painter().galley(dpos, dgal, Color32::from_gray(200));
            self.drag_elem(ui, "clock");
        });
    }

    pub(crate) fn ui_player(&mut self, ctx: &egui::Context, bar_pos: Pos2) {
        let r = ctx.screen_rect();
        let w = 512.0;
        let h = 170.0;
        let y = (bar_pos.y - 12.0 - h).max(10.0);
        let x = bar_pos.x.clamp(10.0, r.max.x - w - 10.0);
        egui::Area::new(egui::Id::new("player")).fixed_pos(Pos2::new(x, y)).show(ctx, |ui| {
            let fr = egui::Frame::default()
            .fill(Color32::from_rgba_unmultiplied(25, 30, 55, 235))
            .rounding(12.0)
            .stroke(egui::Stroke::new(2.5_f32, Color32::from_rgb(16, 20, 40)))
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let name = self.playlist.get(self.track_idx).map(|p| display_name(p)).unwrap_or_else(|| "нет треков".to_string());
                    ui.label(RichText::new(&name).size(20.0).family(egui::FontFamily::Monospace).color(Color32::WHITE));
                    ui.add_space(6.0);
                    let (bar, resp) = ui.allocate_at_least(Vec2::new(480.0, 14.0), egui::Sense::click());
                    let frac = if self.dur > 0.0 { (self.pos / self.dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
                    ui.painter().rect_filled(bar, 4.0, Color32::from_gray(50));
                    let fill = Rect::from_min_max(bar.min, Pos2::new(bar.min.x + bar.width() * frac, bar.max.y));
                    ui.painter().rect_filled(fill, 4.0, Color32::from_gray(220));
                    ui.painter().circle_filled(Pos2::new(bar.min.x + bar.width() * frac, bar.center().y), 7.0, Color32::WHITE);
                    if resp.clicked() {
                        if let Some(pp) = resp.interact_pointer_pos() {
                            let f = ((pp.x - bar.min.x) / bar.width()).clamp(0.0, 1.0) as f64;
                            self.seek(f);
                        }
                    }
                    ui.allocate_ui(Vec2::new(480.0, 22.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format_t(self.pos)).size(14.0).color(Color32::from_gray(200)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format_t(self.dur)).size(14.0).color(Color32::from_gray(200)));
                            });
                        });
                    });
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let sh = self.icon(ui, "Shuffle", 34.0);
                        if sh.clicked() { self.cfg.shuffle = !self.cfg.shuffle; self.save_cfg(); }
                        sh.on_hover_text("Шафл");
                        if ui.button("📋").clicked() { self.view = View::Playlist; }
                        if ui.button("⏮").clicked() { self.prev_track(); }
                        let picon = if self.playing { "PlayerOn" } else { "PlayerOff" };
                        if self.icon(ui, picon, 34.0).clicked() { self.toggle_player(); }
                        if ui.button("⏭").clicked() { self.next_track(); }
                        if self.icon(ui, "UploadSong", 34.0).clicked() { self.upload_song(); }
                        ui.add_space(40.0);
                        let licon = if self.cfg.repeat { "UnlockSong" } else { "LockSong" };
                        let lr = self.icon(ui, licon, 34.0);
                        if lr.clicked() { self.cfg.repeat = !self.cfg.repeat; self.save_cfg(); }
                        lr.on_hover_text(if self.cfg.repeat { "Повтор: выкл" } else { "Повтор: вкл" });
                    });
                });
            });
            ui.painter().rect_stroke(fr.response.rect.shrink(3.0), 9.0, egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(150, 160, 210, 110)));
        });
    }

    pub(crate) fn ui_bar(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let p = self.cfg.bar_pos;
        let bar_pos = Pos2::new(p[0] * r.width(), p[1] * r.height());
        if self.player_open {
            self.ui_player(ctx, bar_pos);
        }
        let edit = self.cfg.edit_mode;
        egui::Area::new(egui::Id::new("bar")).fixed_pos(bar_pos).show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_rgba_unmultiplied(110, 130, 150, 210)).rounding(14.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if self.cfg.b_gallery {
                        let g = self.icon(ui, "Gallery", 48.0);
                        if g.clicked() && !edit { self.view = View::WsWallpapers; }
                        g.on_hover_ui(|ui| { ui.label(RichText::new("Галерея").strong()); ui.label("Просмотр обоев"); });
                    }
                    if self.cfg.b_logo {
                        let l = self.icon(ui, "ChangeLogo", 48.0);
                        if l.clicked() && !edit { self.view = View::WsLogos; }
                        l.on_hover_ui(|ui| { ui.label(RichText::new("Логотип").strong()); ui.label("Выбрать лого"); });
                    }
                    if self.cfg.b_music {
                        let m = self.icon(ui, "PlayerOn", 48.0);
                        if m.clicked() && !edit { self.player_open = !self.player_open; }
                        m.on_hover_ui(|ui| { ui.label(RichText::new("Музыка").strong()); ui.label("Изменить музыку"); });
                    }
                    if self.cfg.b_playlist {
                        let e = self.icon(ui, "EditPlaylist", 48.0);
                        if e.clicked() && !edit { self.view = View::Playlist; }
                        e.on_hover_ui(|ui| { ui.label(RichText::new("Плейлист").strong()); ui.label("Изменить плейлист"); });
                    }
                    if self.cfg.b_hide {
                        let h = self.icon(ui, "Hide", 48.0);
                        if h.clicked() && !edit { self.hidden = true; }
                        h.on_hover_ui(|ui| { ui.label(RichText::new("Скрыть").strong()); ui.label("Обои и музыка без кнопок"); });
                    }
                });
            });
            self.drag_elem(ui, "bar");
        });
    }

    pub(crate) fn ui_hidden(&mut self, ctx: &egui::Context) {
        let show_tex = self.icon_tex.get("Show").cloned();
        let r = ctx.screen_rect();
        egui::Area::new(egui::Id::new("showcorner"))
        .fixed_pos(Pos2::new(r.max.x - 80.0, r.max.y - 80.0))
        .show(ctx, |ui| {
            if let Some(t) = &show_tex {
                if ui.add(egui::Button::image(egui::Image::new(t).fit_to_exact_size(egui::vec2(56.0, 56.0))).frame(false)).clicked() {
                    self.hidden = false;
                }
            }
        });
    }

    pub(crate) fn ui_exit(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let panel_w = 820.0 * s;
        let panel_h = 440.0 * s;
        let pr = Rect::from_center_size(r.center(), Vec2::new(panel_w, panel_h));

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            frame_panel(ui, pr, s, 800);
            outlined_text(ui, Pos2::new(pr.center().x, pr.top() + 46.0 * s), Align2::CENTER_CENTER, "Выход", 40.0 * s, Color32::WHITE);

            let bw = 220.0 * s;
            let bh = 190.0 * s;
            let gap = 26.0 * s;
            let total = bw * 3.0 + gap * 2.0;
            let y = pr.top() + 92.0 * s;
            let actions: [(&str, u32, fn(&egui::Ui, Rect), &str); 3] = [
                ("Сон", 801, draw_icon_sleep, "systemctl suspend"),
                                                                                                    ("Ребут", 802, draw_icon_reboot, "systemctl reboot"),
                                                                                                    ("Выкл", 803, draw_icon_power, "systemctl poweroff"),
            ];
            for (i, (label, seed, icon, cmd)) in actions.iter().enumerate() {
                let br = Rect::from_min_size(
                    Pos2::new(pr.center().x - total / 2.0 + i as f32 * (bw + gap), y),
                                             Vec2::new(bw, bh),
                );
                let resp = ui.interact(br, egui::Id::new(("exit_act", *seed)), egui::Sense::click());
                frame_button(ui, br, s, resp.hovered(), *seed, Color32::from_rgb(70, 82, 140));
                let icon_r = Rect::from_min_size(Pos2::new(br.center().x - 44.0 * s, br.top() + 16.0 * s), Vec2::new(88.0 * s, 88.0 * s));
                icon(ui, icon_r);
                outlined_text(ui, Pos2::new(br.center().x, br.top() + 132.0 * s), Align2::CENTER_CENTER, label, 30.0 * s, Color32::WHITE);
                if resp.clicked() {
                    self.run_cmd(cmd);
                }
            }

            let back_r = Rect::from_min_size(Pos2::new(pr.center().x - 170.0 * s, pr.bottom() - 86.0 * s), Vec2::new(340.0 * s, 60.0 * s));
            let back_resp = ui.interact(back_r, egui::Id::new("exit_back"), egui::Sense::click());
            frame_button(ui, back_r, s, back_resp.hovered(), 804, Color32::from_rgb(70, 82, 140));
            outlined_text(ui, back_r.center(), Align2::CENTER_CENTER, "Назад", 30.0 * s, Color32::WHITE);
            if back_resp.clicked() {
                self.show_exit = false;
            }
        });
    }
}
