use eframe::egui;
use egui::{Color32, Pos2, Rect, RichText, Vec2};

use crate::app::{LauncherApp, View};
use crate::config::MONTHS;
use crate::util::{display_name, format_t};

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
                        if g.clicked() && !edit { self.view = View::WallpaperGallery; }
                        g.on_hover_ui(|ui| { ui.label(RichText::new("Галерея").strong()); ui.label("Просмотр обоев"); });
                    }
                    if self.cfg.b_logo {
                        let l = self.icon(ui, "ChangeLogo", 48.0);
                        if l.clicked() && !edit { self.view = View::LogoGallery; }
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
        egui::Area::new(egui::Id::new("exit_panel"))
        .fixed_pos(Pos2::new(r.center().x - 230.0, r.center().y - 130.0))
        .show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_black_alpha(220)).rounding(12.0).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading(RichText::new("Выход").size(40.0));
                    ui.horizontal(|ui| {
                        if ui.add_sized([140.0, 140.0], egui::Button::new(RichText::new("💤 Сон").size(24.0)).rounding(70.0)).clicked() {
                            self.run_cmd("systemctl suspend");
                        }
                        if ui.add_sized([140.0, 140.0], egui::Button::new(RichText::new("🔄 Ребут").size(24.0)).rounding(70.0)).clicked() {
                            self.run_cmd("systemctl reboot");
                        }
                        if ui.add_sized([140.0, 140.0], egui::Button::new(RichText::new("Выкл").size(24.0)).rounding(70.0)).clicked() {
                            self.run_cmd("systemctl poweroff");
                        }
                    });
                    if ui.button(RichText::new("Назад").size(20.0)).clicked() {
                        self.show_exit = false;
                    }
                });
            });
        });
    }
}
