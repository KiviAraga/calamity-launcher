use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Vec2};
use std::time::Duration;

use crate::app::{LauncherApp, View};
use crate::art::lerp_color;

impl LauncherApp {
    pub(crate) fn ui_menu_list(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let p = self.cfg.menu_pos;
        let edit = self.cfg.edit_mode;

        let time = ctx.input(|i| i.time);
        let color_t = ((time * 2.1).sin() * 0.5 + 0.5) as f32;

        let light_blue = Color32::from_rgb(173, 216, 230);
        let dark_blue = Color32::from_rgb(25, 25, 112);
        let hover_fill = lerp_color(light_blue, dark_blue, color_t);
        let normal_fill = Color32::from_rgb(180, 180, 180);
        let outline = Color32::BLACK;

        let base_size = 34.0_f32;
        let hover_size = 42.0_f32;

        egui::Area::new(egui::Id::new("menu")).fixed_pos(Pos2::new(p[0] * r.width(), p[1] * r.height())).show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;

                let items = vec![
                    "Библиотека",
                    "Инструменты",
                    "Мультизадачное",
                    "Мастерская",
                    "Настройки",
                    "Выход",
                ];

                for (i, label) in items.iter().enumerate() {
                    let is_hovered = self.hover_index == Some(i);
                    let size = if is_hovered { hover_size } else { base_size };
                    let fill = if is_hovered { hover_fill } else { normal_fill };

                    let resp = ui.add_sized([520.0, size + 12.0], egui::Button::new("").frame(false));

                    if resp.hovered() && !edit {
                        self.hover_index = Some(i);
                    }

                    let font_id = FontId::proportional(size);
                    let text_pos = Pos2::new(resp.rect.left() + 240.0, resp.rect.center().y);

                    let outline_offsets = [
                        (-1.5, -1.5), (-1.5, 0.0), (-1.5, 1.5),
                        (0.0, -1.5),                 (0.0, 1.5),
                        (1.5, -1.5),  (1.5, 0.0),  (1.5, 1.5),
                        (-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0),
                    ];

                    for (dx, dy) in outline_offsets {
                        ui.painter().text(text_pos + Vec2::new(dx, dy), Align2::CENTER_CENTER, *label, font_id.clone(), outline);
                    }
                    ui.painter().text(text_pos, Align2::CENTER_CENTER, *label, font_id, fill);

                    if resp.clicked() && !edit {
                        match i {
                            0 => { self.view = View::Library; }
                            1 => {
                                self.switch_activity(&self.uuid_multiplayer);
                                self.run_cmd("steam &");
                                self.kill_child();
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            2 => {
                                self.switch_activity(&self.uuid_multitasking);
                                self.run_cmd("firefox &");
                                self.run_cmd("discord &");
                                self.kill_child();
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            3 => {
                                self.switch_activity(&self.uuid_workshop);
                                self.run_cmd("kate &");
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            4 => { self.view = View::SettingsVisibility; }
                            5 => { self.show_exit = true; }
                            _ => {}
                        }
                    }
                }

                if !ui.rect_contains_pointer(ui.min_rect()) {
                    self.hover_index = None;
                }
            });
            self.drag_elem(ui, "menu");
        });

        if self.hover_index.is_some() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}
