use eframe::egui;
use egui::{Color32, RichText};

use crate::app::{LauncherApp, View};
use crate::util::display_name;

impl LauncherApp {
    pub(crate) fn wallpaper_grid(&mut self, ui: &mut egui::Ui) {
        let names: Vec<String> = self.wallpapers.iter().map(|p| p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()).collect();
        ui.horizontal_wrapped(|ui| {
            for (i, name) in names.iter().enumerate() {
                let th = self.thumbs.get(i).cloned().flatten();
                if let Some(t) = th {
                    let resp = ui.add(egui::Button::image(egui::Image::new(&t).max_width(260.0)).frame(false));
                    if resp.clicked() {
                        self.cfg.wallpaper = name.clone();
                        self.save_cfg();
                    }
                    if &self.cfg.wallpaper == name {
                        ui.label("✅");
                    }
                }
            }
        });
    }

    pub(crate) fn logo_grid(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for i in 0..5 {
                if let Some(t) = &self.logo_thumbs[i] {
                    let resp = ui.add(egui::Button::image(egui::Image::new(t).max_height(120.0)).frame(false));
                    if resp.clicked() {
                        self.cfg.logo_index = i;
                        self.save_cfg();
                    }
                    if self.cfg.logo_index == i {
                        ui.label("✅");
                    }
                }
            }
        });
    }

    pub(crate) fn ui_settings_tabs(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("settings_tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 15.0;
                ui.spacing_mut().item_spacing.y = 10.0;
                let mut tab_style = |label: &str, view: View| {
                    let is_active = self.view == view;
                    let btn = egui::Button::new(RichText::new(label).size(20.0))
                    .fill(if is_active { Color32::from_rgb(80, 120, 160) } else { Color32::TRANSPARENT })
                    .rounding(8.0);
                    if ui.add(btn).clicked() {
                        self.view = view;
                    }
                };
                tab_style("Видимость", View::SettingsVisibility);
                tab_style("Позиции", View::SettingsPosition);
                tab_style("Логотип", View::LogoGallery);
                tab_style("Обои", View::WallpaperGallery);
            });
            ui.add_space(5.0);
        });

        match self.view {
            View::SettingsVisibility => {
                egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_black_alpha(190))).show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.heading(RichText::new("Настройки видимости").size(64.0));
                            ui.add_space(30.0);
                            ui.heading(RichText::new("Элементы интерфейса:").size(48.0));
                            ui.add_space(15.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 12.0;
                                if ui.checkbox(&mut self.cfg.clock_on, RichText::new("Часы").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.show_logo, RichText::new("Логотип").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.show_menu, RichText::new("Меню").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.show_bar, RichText::new("Панель").size(40.0)).changed() { self.save_cfg(); }
                            });
                            ui.add_space(25.0);
                            ui.heading(RichText::new("Кнопки панели:").size(48.0));
                            ui.add_space(15.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 12.0;
                                if ui.checkbox(&mut self.cfg.b_gallery, RichText::new("Галерея").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.b_logo, RichText::new("Логотип").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.b_music, RichText::new("Музыка").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.b_playlist, RichText::new("Плейлист").size(40.0)).changed() { self.save_cfg(); }
                                if ui.checkbox(&mut self.cfg.b_hide, RichText::new("Скрыть").size(40.0)).changed() { self.save_cfg(); }
                            });
                        });
                    });
                });
            }
            View::SettingsPosition => {
                egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_black_alpha(190))).show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.heading(RichText::new("Настройка позиций").size(64.0));
                            ui.add_space(20.0);
                            if ui.button(RichText::new("Редактировать положение элементов").size(22.0)).clicked() {
                                self.backup_cfg = Some(self.cfg.clone());
                                self.cfg.edit_mode = true;
                                self.view = View::Menu;
                            }
                            ui.add_space(15.0);
                            ui.label(RichText::new("Нажмите кнопку выше, чтобы перетаскивать элементы мышью").size(16.0).color(Color32::from_gray(200)));
                        });
                    });
                });
            }
            View::LogoGallery => {
                for i in 0..5 { self.load_logo_thumb(ctx, i); }
                egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_black_alpha(190))).show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.heading(RichText::new("Выбор логотипа").size(64.0));
                            ui.add_space(25.0);
                            self.logo_grid(ui);
                        });
                    });
                });
            }
            View::WallpaperGallery => {
                for i in 0..self.wallpapers.len() { self.load_thumb(ctx, i); }
                egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_black_alpha(190))).show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(20.0);
                            ui.heading(RichText::new("Выбор обоев").size(64.0));
                            ui.add_space(25.0);
                            self.wallpaper_grid(ui);
                        });
                    });
                });
            }
            View::Playlist => {
                let list = self.playlist.clone();
                egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::from_black_alpha(190))).show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.heading(RichText::new("Плейлист").size(64.0));
                            ui.add_space(15.0);
                            for (i, p) in list.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let mark = if i == self.track_idx && self.playing { "▶" } else { "  " };
                                    ui.label(RichText::new(mark).size(18.0));
                                    if ui.button(RichText::new(display_name(p)).size(36.0)).clicked() {
                                        self.track_idx = i;
                                        self.spawn_track();
                                    }
                                });
                            }
                        });
                    });
                });
            }
            _ => {}
        }

        let r = ctx.screen_rect();
        egui::Area::new(egui::Id::new("exit_settings_btn"))
        .fixed_pos(egui::Pos2::new(r.center().x - 180.0, r.max.y - 90.0))
        .show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_rgb(180, 50, 50)).rounding(14.0).show(ui, |ui| {
                if ui.add_sized([360.0, 70.0], egui::Button::new(RichText::new("Выйти из настроек").size(26.0).color(Color32::WHITE)).frame(false)).clicked() {
                    self.view = View::Menu;
                }
            });
        });
    }
}
