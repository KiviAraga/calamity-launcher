use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::time::{Duration, Instant};

use crate::app::{LauncherApp, View};
use crate::art::{draw_trash, draw_world, outlined_text};
use crate::config::{DIFF_COLORS, DIFF_NAMES, PROFILE_NAMES, SIZE_NAMES};
use crate::util::{fmt_date, fmt_size, size_class};

impl LauncherApp {
    pub(crate) fn ui_games(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let gold = Color32::from_rgb(255, 210, 60);
        let panel_border = Color32::from_rgb(18, 22, 44);
        let light_border = Color32::from_rgb(150, 160, 210);
        let profile = self.games_profile;

        let panel_w = (1040.0 * s).min(r.width() * 0.92);
        let panel_h = (910.0 * s).min(r.height() - 190.0 * s);
        let panel_top = (r.center().y - panel_h / 2.0).max(20.0 * s);
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));

        let indices: Vec<usize> = self.cfg.games.iter().enumerate()
        .filter(|(_, g)| g.profile == profile).map(|(i, _)| i).collect();
        let games: Vec<crate::config::GameEntry> = indices.iter().map(|i| self.cfg.games[*i].clone()).collect();
        let icons: Vec<Option<egui::TextureHandle>> = games.iter()
        .map(|g| self.game_icon_tex(ctx, &g.icon, &g.desktop)).collect();

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            ui.painter().rect_filled(pr, 10.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 235));
            ui.painter().rect_stroke(pr, 10.0 * s, egui::Stroke::new(2.5_f32 * s, panel_border));
            ui.painter().rect_stroke(pr.shrink(3.0 * s), 8.0 * s, egui::Stroke::new(1.0_f32 * s, Color32::from_rgba_unmultiplied(150, 160, 210, 90)));

            let bh = 80.0 * s;
            let tr = Rect::from_center_size(Pos2::new(r.center().x, panel_top - bh * 0.3), Vec2::new(760.0 * s, bh));
            ui.painter().rect_filled(tr, 8.0 * s, Color32::from_rgba_unmultiplied(62, 74, 126, 245));
            ui.painter().rect_stroke(tr, 8.0 * s, egui::Stroke::new(2.5_f32 * s, light_border));
            outlined_text(ui, tr.center(), Align2::CENTER_CENTER, &format!("Выбор игры — {}", PROFILE_NAMES[profile]), 32.0 * s, Color32::WHITE);

            let pad = 20.0 * s;
            let card_h = 150.0 * s;
            let gap = 12.0 * s;

            if games.is_empty() {
                ui.painter().text(pr.center(), Align2::CENTER_CENTER, "Пока нет игр. Добавь первую кнопкой снизу.", FontId::proportional(24.0 * s), Color32::from_gray(190));
            }

            for (k, g) in games.iter().enumerate() {
                let gi = indices[k];
                let cr = Rect::from_min_size(
                    Pos2::new(pr.left() + pad, pr.top() + pad + k as f32 * (card_h + gap)),
                                             Vec2::new(panel_w - pad * 2.0, card_h),
                );
                if cr.bottom() > pr.bottom() - 40.0 * s { break; }
                let resp = ui.interact(cr, egui::Id::new(("game", gi)), egui::Sense::click());
                let hovered = resp.hovered();
                let pending = self.pending_delete == Some(gi);

                let fill = if hovered { Color32::from_rgb(92, 106, 170) } else { Color32::from_rgb(70, 82, 140) };
                ui.painter().rect_filled(cr, 6.0 * s, fill);
                let border = if pending { Color32::from_rgb(255, 90, 90) } else if hovered { gold } else { Color32::from_rgb(28, 32, 64) };
                ui.painter().rect_stroke(cr, 6.0 * s, egui::Stroke::new(if hovered || pending { 3.5_f32 * s } else { 2.0_f32 * s }, border));

                let slot = Rect::from_min_size(cr.min + Vec2::new(12.0 * s, 12.0 * s), Vec2::new(90.0 * s, 110.0 * s));
                ui.painter().rect_filled(slot, 4.0 * s, Color32::from_rgb(40, 48, 92));
                if let Some(t) = &icons[k] {
                    let t = t.clone();
                    ui.painter().image(t.id(), slot, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                } else {
                    let letter = g.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".to_string());
                    outlined_text(ui, slot.center(), Align2::CENTER_CENTER, &letter, 48.0 * s, Color32::from_rgb(150, 160, 210));
                }

                outlined_text(ui, Pos2::new(cr.left() + 120.0 * s, cr.top() + 28.0 * s), Align2::LEFT_CENTER, &g.name, 26.0 * s, Color32::WHITE);

                let mut cx = cr.left() + 120.0 * s;
                let cy = cr.top() + 60.0 * s;
                let ch = 42.0 * s;
                let dchip = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(170.0 * s, ch));
                ui.painter().rect_filled(dchip, 4.0 * s, Color32::from_rgb(40, 48, 92));
                ui.painter().text(dchip.center(), Align2::CENTER_CENTER, DIFF_NAMES[g.difficulty.min(4)], FontId::proportional(22.0 * s), DIFF_COLORS[g.difficulty.min(4)]);
                cx = dchip.right() + 10.0 * s;
                let schip = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(230.0 * s, ch));
                ui.painter().rect_filled(schip, 4.0 * s, Color32::from_rgb(40, 48, 92));
                let wr = Rect::from_min_size(schip.min + Vec2::new(6.0 * s, 5.0 * s), Vec2::new(32.0 * s, 32.0 * s));
                draw_world(ui, wr, size_class(g.size_bytes));
                ui.painter().text(Pos2::new(schip.center().x + 16.0 * s, schip.center().y), Align2::CENTER_CENTER, &format!("{} · {}", SIZE_NAMES[size_class(g.size_bytes)], fmt_size(g.size_bytes)), FontId::proportional(19.0 * s), Color32::from_rgb(140, 220, 140));
                cx = schip.right() + 10.0 * s;
                let cchip = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(260.0 * s, ch));
                ui.painter().rect_filled(cchip, 4.0 * s, Color32::from_rgb(40, 48, 92));
                ui.painter().text(cchip.center(), Align2::CENTER_CENTER, &format!("Создан: {}", fmt_date(g.created)), FontId::proportional(20.0 * s), Color32::from_gray(210));

                if !g.description.is_empty() {
                    let mut d = g.description.clone();
                    if d.chars().count() > 70 { d = d.chars().take(70).collect::<String>() + "…"; }
                    ui.painter().text(Pos2::new(cr.left() + 120.0 * s, cr.top() + 122.0 * s), Align2::LEFT_CENTER, &d, FontId::proportional(17.0 * s), Color32::from_gray(180));
                }

                let trash_r = Rect::from_min_size(Pos2::new(cr.right() - 46.0 * s, cr.top() + 112.0 * s), Vec2::new(26.0 * s, 26.0 * s));
                let trash_resp = ui.interact(trash_r, egui::Id::new(("trash", gi)), egui::Sense::click());
                draw_trash(ui, trash_r, pending || trash_resp.hovered());
                if trash_resp.clicked() {
                    if pending {
                        self.cfg.games.remove(gi);
                        self.pending_delete = None;
                        self.save_cfg();
                        self.library_msg = Some(("Игра удалена.".to_string(), Instant::now()));
                    } else {
                        self.pending_delete = Some(gi);
                    }
                } else if resp.clicked() {
                    self.pending_delete = None;
                    self.launch_game(gi, ctx);
                }
            }

            ui.painter().text(
                Pos2::new(pr.center().x, pr.bottom() - 20.0 * s),
                              Align2::CENTER_CENTER,
                              "Клик по карточке — запуск игры. Корзина — удалить (второй клик подтверждает).",
                              FontId::proportional(16.0 * s),
                              Color32::from_gray(170),
            );

            let btn_h = 70.0 * s;
            let btn_top = (pr.bottom() + 25.0 * s).min(r.height() - 100.0 * s);
            let btn_w = (panel_w - 80.0 * s) / 3.0;
            let back_rect = Rect::from_min_size(Pos2::new(pr.left(), btn_top), Vec2::new(btn_w, btn_h));
            let timer_rect = Rect::from_min_size(Pos2::new(pr.left() + btn_w + 40.0 * s, btn_top), Vec2::new(btn_w, btn_h));
            let add_rect = Rect::from_min_size(Pos2::new(pr.left() + (btn_w + 40.0 * s) * 2.0, btn_top), Vec2::new(btn_w, btn_h));
            let back_resp = ui.interact(back_rect, egui::Id::new("games_back"), egui::Sense::click());
            let timer_resp = ui.interact(timer_rect, egui::Id::new("games_timer"), egui::Sense::click());
            let add_resp = ui.interact(add_rect, egui::Id::new("games_add"), egui::Sense::click());
            let active = self.cfg.active_profile == Some(profile);

            for (rect, resp, label) in [
                (back_rect, back_resp.hovered(), "Назад"),
                                                                                                    (timer_rect, timer_resp.hovered(), if active { "Стоп отсчёта" } else { "Старт отсчёта" }),
                                                                                                    (add_rect, add_resp.hovered(), "Добавить"),
            ] {
                ui.painter().rect_filled(rect, 8.0 * s, if resp { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(70, 82, 140) });
                ui.painter().rect_stroke(rect, 8.0 * s, egui::Stroke::new(if resp { 3.5_f32 * s } else { 2.0_f32 * s }, if resp { gold } else { light_border }));
                outlined_text(ui, rect.center(), Align2::CENTER_CENTER, label, 28.0 * s, Color32::WHITE);
            }
            if back_resp.clicked() { self.view = View::Library; }
            if timer_resp.clicked() { self.toggle_timer(); }
            if add_resp.clicked() {
                self.draft = crate::config::Draft::default();
                self.size_job = None;
                self.show_picker = false;
                self.view = View::GameCreate;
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
