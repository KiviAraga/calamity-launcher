use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::time::Instant;

use crate::app::{LauncherApp, View};
use crate::art::outlined_text;
use crate::config::IdeEntry;

const BUILTIN: [(&str, &str); 4] = [
    ("Firefox", "firefox"),
    ("Редактор файлов", "kate"),
    ("Файловый менеджер", "dolphin"),
    ("Терминал", "konsole"),
];

impl LauncherApp {
    pub(crate) fn ui_tools(&mut self, ctx: &egui::Context) {
        let s = (ctx.screen_rect().height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let pw = 900.0 * s;
        let ph = 640.0 * s;
        let user = self.cfg.tools.clone();
        let font = FontId::proportional(20.0 * s);
        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            let pr = self.ws_shell(ui, "Инструменты", s, pw, ph, View::Menu);
            let pad = 18.0 * s;
            let mut launch: Option<String> = None;
            let mut del: Option<usize> = None;
            let mut add = false;
            let region = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.top() + 20.0 * s), Vec2::new(pw - pad * 2.0, ph - pad * 2.0 - 150.0 * s));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(region), |ui| {
                egui::ScrollArea::vertical().id_salt("tools_list").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(region.width() - 12.0 * s);
                    outlined_text(ui, Pos2::new(region.left(), ui.cursor().top() + 14.0 * s), Align2::LEFT_CENTER, "Стандартные", 24.0 * s, Color32::WHITE);
                    ui.add_space(34.0 * s);
                    for (name, exec) in BUILTIN.iter() {
                        let (rr, rresp) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 48.0 * s), egui::Sense::click());
                        ui.painter().rect_filled(rr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        if rresp.hovered() {
                            ui.painter().rect_stroke(rr, 4.0 * s, egui::Stroke::new(2.0_f32 * s, Color32::from_rgb(255, 210, 60)));
                        }
                        ui.painter().text(Pos2::new(rr.left() + 12.0 * s, rr.center().y), Align2::LEFT_CENTER, *name, FontId::proportional(21.0 * s), Color32::WHITE);
                        ui.painter().text(Pos2::new(rr.right() - 12.0 * s, rr.center().y), Align2::RIGHT_CENTER, exec, FontId::proportional(15.0 * s), Color32::from_gray(170));
                        if rresp.clicked() { launch = Some(exec.to_string()); }
                    }
                    ui.add_space(14.0 * s);
                    outlined_text(ui, Pos2::new(region.left(), ui.cursor().top() + 14.0 * s), Align2::LEFT_CENTER, "Свои программы", 24.0 * s, Color32::WHITE);
                    ui.add_space(34.0 * s);
                    if user.is_empty() {
                        ui.label(egui::RichText::new("Пока пусто. Добавь свою программу ниже (Discord, VPN, ярлык .desktop…).").size(18.0 * s).color(Color32::from_gray(170)));
                    }
                    for (i, t) in user.iter().enumerate() {
                        let (rr, rresp) = ui.allocate_exact_size(Vec2::new(region.width() - 12.0 * s, 48.0 * s), egui::Sense::click());
                        ui.painter().rect_filled(rr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
                        if rresp.hovered() {
                            ui.painter().rect_stroke(rr, 4.0 * s, egui::Stroke::new(2.0_f32 * s, Color32::from_rgb(255, 210, 60)));
                        }
                        ui.painter().text(Pos2::new(rr.left() + 12.0 * s, rr.center().y), Align2::LEFT_CENTER, &t.name, FontId::proportional(21.0 * s), Color32::WHITE);
                        ui.painter().text(Pos2::new(rr.right() - 210.0 * s, rr.center().y), Align2::RIGHT_CENTER, &t.exec, FontId::proportional(15.0 * s), Color32::from_gray(170));
                        let ob = Rect::from_min_size(Pos2::new(rr.right() - 190.0 * s, rr.center().y - 18.0 * s), Vec2::new(90.0 * s, 36.0 * s));
                        if self.ws_btn(ui, ob, s, "Запуск", 1300 + i as u32).clicked() { launch = Some(t.exec.clone()); }
                        let xb = Rect::from_min_size(Pos2::new(rr.right() - 90.0 * s, rr.center().y - 18.0 * s), Vec2::new(40.0 * s, 36.0 * s));
                        let pend = self.ws_pending_is(&format!("tool:{}", i));
                        let xr = ui.interact(xb, egui::Id::new(("tool_del", i)), egui::Sense::click());
                        crate::art::draw_trash(ui, xb.shrink(6.0 * s), pend || xr.hovered());
                        if xr.clicked() {
                            if pend { del = Some(i); self.ws_pending = None; } else { self.ws_pending = Some(format!("tool:{}", i)); }
                        } else if rresp.clicked() {
                            launch = Some(t.exec.clone());
                        }
                    }
                });
            });
            let fw = pw - pad * 2.0 - 160.0 * s;
            let nr = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.bottom() - 140.0 * s), Vec2::new(fw, 40.0 * s));
            ui.painter().rect_filled(nr, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
            ui.put(nr.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.tool_name).frame(false).hint_text("Название (Discord, VPN…)").font(font.clone()).text_color(Color32::WHITE));
            let er = Rect::from_min_size(Pos2::new(pr.left() + pad, pr.bottom() - 94.0 * s), Vec2::new(fw, 40.0 * s));
            ui.painter().rect_filled(er, 4.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
            ui.put(er.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.tool_exec).frame(false).hint_text("Команда или путь к .desktop").font(font.clone()).text_color(Color32::WHITE));
            let ab = Rect::from_min_size(Pos2::new(pr.right() - pad - 150.0 * s, pr.bottom() - 140.0 * s), Vec2::new(150.0 * s, 86.0 * s));
            if self.ws_btn(ui, ab, s, "Добавить", 1310).clicked() { add = true; }

            if let Some(cmd) = launch {
                let exec = if cmd.ends_with(".desktop") {
                    crate::desktop::read_desktop(&cmd).map(|(_, e, _)| e).unwrap_or(cmd)
                } else {
                    cmd
                };
                self.run_cmd(&format!("{} &", exec));
                self.log_event(&format!("Запущен инструмент: {}", exec));
            }
            if let Some(i) = del {
                let nm = user[i].name.clone();
                self.cfg.tools.remove(i);
                self.save_cfg();
                self.log_event(&format!("Инструмент удалён: {}", nm));
            }
            if add {
                let n = self.tool_name.trim().to_string();
                let mut e = self.tool_exec.trim().to_string();
                if e.ends_with(".desktop") {
                    if let Some((_, ex, _)) = crate::desktop::read_desktop(&e) {
                        e = ex;
                    }
                }
                if n.is_empty() || e.is_empty() {
                    self.library_msg = Some(("Заполни название и команду.".to_string(), Instant::now()));
                } else {
                    self.cfg.tools.push(IdeEntry { name: n.clone(), exec: e });
                    self.tool_name.clear();
                    self.tool_exec.clear();
                    self.save_cfg();
                    self.log_event(&format!("Добавлен инструмент: {}", n));
                }
            }
            self.ws_toast(ui, s);
        });
    }
}
