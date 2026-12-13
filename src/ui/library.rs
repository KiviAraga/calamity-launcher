use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::time::{Duration, Instant};

use crate::app::{LauncherApp, View};
use crate::art::{draw_category_icon, outlined_text};
use crate::config::PROFILE_NAMES;
use crate::util::{fmt_playtime, now_secs};

impl LauncherApp {
    pub(crate) fn ui_library(&mut self, ctx: &egui::Context) {
        let now = now_secs();
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let gold = Color32::from_rgb(255, 210, 60);
        let panel_border = Color32::from_rgb(18, 22, 44);
        let light_border = Color32::from_rgb(150, 160, 210);

        let panel_w = (1040.0 * s).min(r.width() * 0.92);
        let panel_h = (910.0 * s).min(r.height() - 190.0 * s);
        let panel_top = (r.center().y - panel_h / 2.0).max(20.0 * s);
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            ui.painter().rect_filled(pr, 10.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 235));
            ui.painter().rect_stroke(pr, 10.0 * s, egui::Stroke::new(2.5_f32 * s, panel_border));
            ui.painter().rect_stroke(pr.shrink(3.0 * s), 8.0 * s, egui::Stroke::new(1.0_f32 * s, Color32::from_rgba_unmultiplied(150, 160, 210, 90)));

            let bh = 80.0 * s;
            let tr = Rect::from_center_size(Pos2::new(r.center().x, panel_top - bh * 0.3), Vec2::new(690.0 * s, bh));
            ui.painter().rect_filled(tr, 8.0 * s, Color32::from_rgba_unmultiplied(62, 74, 126, 245));
            ui.painter().rect_stroke(tr, 8.0 * s, egui::Stroke::new(2.5_f32 * s, light_border));
            outlined_text(ui, tr.center(), Align2::CENTER_CENTER, "Выбор профиля", 34.0 * s, Color32::WHITE);

            let pad = 20.0 * s;
            let card_h = 145.0 * s;
            let gap = 12.0 * s;

            for i in 0..2usize {
                let cr = Rect::from_min_size(
                    Pos2::new(pr.left() + pad, pr.top() + pad + i as f32 * (card_h + gap)),
                                             Vec2::new(panel_w - pad * 2.0, card_h),
                );
                let resp = ui.interact(cr, egui::Id::new(("profile", i)), egui::Sense::click());
                let hovered = resp.hovered();
                let active = self.cfg.active_profile == Some(i);

                let fill = if hovered { Color32::from_rgb(92, 106, 170) } else { Color32::from_rgb(70, 82, 140) };
                ui.painter().rect_filled(cr, 6.0 * s, fill);
                let border = if hovered { gold } else if active { Color32::from_rgb(90, 210, 130) } else { Color32::from_rgb(28, 32, 64) };
                ui.painter().rect_stroke(cr, 6.0 * s, egui::Stroke::new(if hovered { 3.5_f32 * s } else { 2.0_f32 * s }, border));

                let slot = Rect::from_min_size(cr.min + Vec2::new(12.0 * s, 12.0 * s), Vec2::new(90.0 * s, 110.0 * s));
                ui.painter().rect_filled(slot, 4.0 * s, Color32::from_rgb(40, 48, 92));
                draw_category_icon(ui, slot, i);

                outlined_text(ui, Pos2::new(cr.left() + 120.0 * s, cr.top() + 30.0 * s), Align2::LEFT_CENTER, PROFILE_NAMES[i], 26.0 * s, Color32::WHITE);

                let t = self.playtime_of(i, now);
                let chip = Rect::from_min_size(Pos2::new(cr.left() + 120.0 * s, cr.top() + 62.0 * s), Vec2::new(230.0 * s, 44.0 * s));
                ui.painter().rect_filled(chip, 4.0 * s, Color32::from_rgb(40, 48, 92));
                ui.painter().text(chip.center(), Align2::CENTER_CENTER, fmt_playtime(t), FontId::monospace(26.0 * s), Color32::WHITE);
                ui.painter().text(Pos2::new(chip.right() + 14.0 * s, chip.center().y), Align2::LEFT_CENTER, "время игры", FontId::proportional(18.0 * s), Color32::from_gray(190));

                let (status, sc) = if active {
                    ("Идёт отсчёт", Color32::from_rgb(120, 230, 150))
                } else {
                    ("Нажми, чтобы открыть", Color32::from_gray(180))
                };
                if active {
                    let pulse = ((now * 3.0).sin() * 0.5 + 0.5) as f32;
                    ui.painter().circle_filled(Pos2::new(cr.right() - 260.0 * s, cr.center().y), (4.0 + pulse * 2.5) * s, sc);
                }
                ui.painter().text(Pos2::new(cr.right() - 24.0 * s, cr.center().y), Align2::RIGHT_CENTER, status, FontId::proportional(22.0 * s), sc);

                if resp.clicked() {
                    self.open_games(i);
                }
            }

            ui.painter().text(
                Pos2::new(pr.center().x, pr.bottom() - 20.0 * s),
                              Align2::CENTER_CENTER,
                              "Профиль открывает список своих игр. Отсчёт времени идёт, пока профиль активен.",
                              FontId::proportional(16.0 * s),
                              Color32::from_gray(170),
            );

            let btn_h = 70.0 * s;
            let btn_top = (pr.bottom() + 25.0 * s).min(r.height() - 100.0 * s);
            let btn_w = (panel_w - 40.0 * s) / 2.0;
            let back_rect = Rect::from_min_size(Pos2::new(pr.left(), btn_top), Vec2::new(btn_w, btn_h));
            let reset_rect = Rect::from_min_size(Pos2::new(pr.left() + btn_w + 40.0 * s, btn_top), Vec2::new(btn_w, btn_h));
            let back_resp = ui.interact(back_rect, egui::Id::new("lib_back"), egui::Sense::click());
            let reset_resp = ui.interact(reset_rect, egui::Id::new("lib_reset"), egui::Sense::click());
            let confirming = self.reset_confirm.map(|t| t.elapsed() < Duration::from_secs(3)).unwrap_or(false);

            let bhov = back_resp.hovered();
            ui.painter().rect_filled(back_rect, 8.0 * s, if bhov { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(70, 82, 140) });
            ui.painter().rect_stroke(back_rect, 8.0 * s, egui::Stroke::new(if bhov { 3.5_f32 * s } else { 2.0_f32 * s }, if bhov { gold } else { light_border }));
            outlined_text(ui, back_rect.center(), Align2::CENTER_CENTER, "Назад", 30.0 * s, Color32::WHITE);
            if back_resp.clicked() {
                self.reset_confirm = None;
                self.view = View::Menu;
            }

            let rhov = reset_resp.hovered();
            let rfill = if confirming { Color32::from_rgb(150, 50, 50) } else if rhov { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(70, 82, 140) };
            let rborder = if confirming { Color32::from_rgb(255, 90, 90) } else if rhov { gold } else { light_border };
            ui.painter().rect_filled(reset_rect, 8.0 * s, rfill);
            ui.painter().rect_stroke(reset_rect, 8.0 * s, egui::Stroke::new(if rhov || confirming { 3.5_f32 * s } else { 2.0_f32 * s }, rborder));
            outlined_text(ui, reset_rect.center(), Align2::CENTER_CENTER, if confirming { "Точно сбросить?" } else { "Сброс времени" }, 30.0 * s, Color32::WHITE);
            if reset_resp.clicked() {
                if confirming {
                    self.fold_time();
                    self.cfg.playtime_single = 0.0;
                    self.cfg.playtime_multi = 0.0;
                    self.reset_confirm = None;
                    self.save_cfg();
                    self.library_msg = Some(("Время игры сброшено.".to_string(), Instant::now()));
                } else {
                    self.reset_confirm = Some(Instant::now());
                }
            }

            if let Some((m, t0)) = &self.library_msg {
                if t0.elapsed() < Duration::from_secs(3) {
                    ui.painter().text(
                        Pos2::new(r.center().x, btn_top + btn_h + 30.0 * s),
                                      Align2::CENTER_CENTER,
                                      m,
                                      FontId::proportional(22.0 * s),
                                      Color32::from_rgb(255, 220, 120),
                    );
                }
            }
        });
    }
}
