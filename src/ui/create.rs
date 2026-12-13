use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Vec2};
use std::time::Duration;

use crate::app::{LauncherApp, View};
use crate::art::{draw_preview, draw_scroll, draw_sign, draw_sprout, draw_world, frame_button, frame_field, frame_panel, outlined_text};
use crate::config::{DIFF_COLORS, DIFF_NAMES, SIZE_NAMES};
use crate::desktop::read_desktop;
use crate::util::{fmt_size, size_class};

impl LauncherApp {
    pub(crate) fn scan_desktops(&mut self) {
        let mut v: Vec<(String, String)> = Vec::new();
        let home = self.home.clone();
        let dirs = [
            format!("{}/.local/share/applications", home),
                "/usr/share/applications".to_string(),
                "/var/lib/flatpak/exports/share/applications".to_string(),
                format!("{}/.local/share/flatpak/exports/share/applications", home),
        ];
        for d in dirs {
            if let Ok(rd) = std::fs::read_dir(&d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_file() && p.extension().map(|x| x == "desktop").unwrap_or(false) {
                        let path = p.to_string_lossy().to_string();
                        let name = read_desktop(&path)
                        .map(|(n, _, _)| n)
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| p.file_stem().unwrap_or_default().to_string_lossy().to_string());
                        v.push((name, path));
                    }
                }
            }
        }
        v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        v.dedup_by(|a, b| a.1 == b.1);
        self.desktop_list = v;
    }

    pub(crate) fn ui_game_create(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0) * self.cfg.zoom;
        let gold = Color32::from_rgb(255, 210, 60);

        let panel_w = (1240.0 * s).min(r.width() * 0.94);
        let panel_h = (470.0 * s).min(r.height() - 190.0 * s);
        let panel_top = (r.center().y - panel_h / 2.0).max(20.0 * s);
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));
        let pad = 18.0 * s;
        let preview_sz = 116.0 * s;
        let left_w = panel_w - pad * 3.0 - preview_sz;
        let lx = pr.left() + pad;

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            {
                let st = ui.style_mut();
                st.visuals.override_text_color = Some(Color32::WHITE);
                st.visuals.selection.bg_fill = gold;
                st.visuals.selection.stroke = egui::Stroke::new(1.0_f32, Color32::from_rgb(40, 32, 10));
                st.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
            }

            frame_panel(ui, pr, s, 700);

            let preview = Rect::from_min_size(Pos2::new(pr.right() - pad - preview_sz, pr.top() + pad), Vec2::new(preview_sz, preview_sz));
            draw_preview(ui, preview);

            let font = FontId::proportional(26.0 * s);
            let font_mid = FontId::proportional(24.0 * s);
            let mut y = pr.top() + pad;

            let icon_r = Rect::from_min_size(Pos2::new(lx, y + 4.0 * s), Vec2::new(44.0 * s, 44.0 * s));
            draw_sign(ui, icon_r);
            let name_r = Rect::from_min_size(Pos2::new(lx + 48.0 * s, y), Vec2::new(left_w - 48.0 * s, 52.0 * s));
            frame_field(ui, name_r, s, 701, ui.rect_contains_pointer(name_r));
            let inner = name_r.shrink(7.0 * s);
            let old_clip = ui.clip_rect();
            ui.set_clip_rect(inner);
            ui.put(inner, egui::TextEdit::singleline(&mut self.draft.name).frame(false).hint_text("Имя игры").font(font.clone()).text_color(Color32::WHITE));
            ui.set_clip_rect(old_clip);
            y += 58.0 * s;

            let icon_r2 = Rect::from_min_size(Pos2::new(lx, y + 4.0 * s), Vec2::new(44.0 * s, 44.0 * s));
            draw_sprout(ui, icon_r2);
            let path_w = left_w - 48.0 * s - 120.0 * s;
            let path_r = Rect::from_min_size(Pos2::new(lx + 48.0 * s, y), Vec2::new(path_w, 52.0 * s));
            frame_field(ui, path_r, s, 702, ui.rect_contains_pointer(path_r));
            let inner = path_r.shrink(7.0 * s);
            let old_clip = ui.clip_rect();
            ui.set_clip_rect(inner);
            let path_resp = ui.put(inner, egui::TextEdit::singleline(&mut self.draft.desktop).frame(false).hint_text("Путь к ярлыку (.desktop)").font(font.clone()).text_color(Color32::WHITE));
            ui.set_clip_rect(old_clip);
            if path_resp.changed() {
                let p = self.draft.desktop.clone();
                self.apply_desktop(p);
            }
            let browse_r = Rect::from_min_size(Pos2::new(path_r.right() + 10.0 * s, y), Vec2::new(110.0 * s, 52.0 * s));
            let browse_resp = ui.interact(browse_r, egui::Id::new("create_browse"), egui::Sense::click());
            frame_button(ui, browse_r, s, browse_resp.hovered() || self.show_picker, 703, Color32::from_rgb(88, 100, 160));
            outlined_text(ui, browse_r.center(), Align2::CENTER_CENTER, "Обзор", 24.0 * s, Color32::WHITE);
            if browse_resp.clicked() {
                self.scan_desktops();
                self.show_picker = !self.show_picker;
            }
            let picker_top = y + 56.0 * s;
            y += 62.0 * s;

            let chip_w = (panel_w - pad * 2.0 - 16.0 * s) / 3.0;
            let auto_class = size_class(self.draft.size_bytes);
            for i in 0..3usize {
                let cr = Rect::from_min_size(Pos2::new(pr.left() + pad + i as f32 * (chip_w + 8.0 * s), y), Vec2::new(chip_w, 52.0 * s));
                let is_auto = self.draft.size_known && i == auto_class;
                frame_button(ui, cr, s, is_auto, 710 + i as u32, if is_auto { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(52, 62, 110) });
                let wr = Rect::from_min_size(cr.min + Vec2::new(6.0 * s, 4.0 * s), Vec2::new(44.0 * s, 44.0 * s));
                draw_world(ui, wr, i);
                let label = if is_auto { format!("{} · {}", SIZE_NAMES[i], fmt_size(self.draft.size_bytes)) } else { SIZE_NAMES[i].to_string() };
                outlined_text(ui, Pos2::new(cr.center().x + 20.0 * s, cr.center().y), Align2::CENTER_CENTER, &label, 24.0 * s, if is_auto { Color32::from_rgb(140, 220, 140) } else { Color32::from_gray(200) });
            }
            if !self.draft.size_known && !self.draft.desktop.is_empty() {
                ui.painter().text(Pos2::new(pr.right() - pad, y - 6.0 * s), Align2::RIGHT_BOTTOM, "вес считается…", FontId::proportional(18.0 * s), Color32::from_gray(190));
            }
            y += 60.0 * s;

            let dw = (panel_w - pad * 2.0 - 32.0 * s) / 5.0;
            for i in 0..5usize {
                let dr = Rect::from_min_size(Pos2::new(pr.left() + pad + i as f32 * (dw + 8.0 * s), y), Vec2::new(dw, 52.0 * s));
                let resp = ui.interact(dr, egui::Id::new(("diff", i)), egui::Sense::click());
                let sel = self.draft.difficulty == i;
                frame_button(ui, dr, s, sel || resp.hovered(), 720 + i as u32, if sel { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(52, 62, 110) });
                outlined_text(ui, dr.center(), Align2::CENTER_CENTER, DIFF_NAMES[i], 24.0 * s, DIFF_COLORS[i]);
                if resp.clicked() && !self.show_picker { self.draft.difficulty = i; }
            }
            y += 60.0 * s;

            let icon_r3 = Rect::from_min_size(Pos2::new(lx, y + 4.0 * s), Vec2::new(44.0 * s, 44.0 * s));
            draw_scroll(ui, icon_r3);
            let desc_r = Rect::from_min_size(Pos2::new(lx + 48.0 * s, y), Vec2::new(panel_w - pad * 2.0 - 48.0 * s, 126.0 * s));
            frame_field(ui, desc_r, s, 704, ui.rect_contains_pointer(desc_r) && !self.show_picker);
            if !self.show_picker {
                let inner = desc_r.shrink(7.0 * s);
                let old_clip = ui.clip_rect();
                ui.set_clip_rect(inner);
                ui.put(inner, egui::TextEdit::multiline(&mut self.draft.description).frame(false).hint_text("Описание").desired_rows(3).font(font_mid.clone()).text_color(Color32::WHITE));
                ui.set_clip_rect(old_clip);
            }
            y += 134.0 * s;

            let info_r = Rect::from_min_size(Pos2::new(pr.left() + pad, y), Vec2::new(panel_w - pad * 2.0, 56.0 * s));
            ui.painter().rect_filled(info_r, 4.0 * s, Color32::from_rgba_unmultiplied(90, 100, 140, 200));
            ui.painter().rect_stroke(info_r, 4.0 * s, egui::Stroke::new(2.0_f32 * s, Color32::from_rgb(16, 20, 40)));
            ui.painter().text(info_r.center(), Align2::CENTER_CENTER, "Укажи имя, ярлык и сложность. Вес игры определится сам по папке игры,\nа иконка возьмётся из ярлыка.", FontId::proportional(20.0 * s), Color32::from_gray(240));

            let btn_h = 78.0 * s;
            let btn_top = (pr.bottom() + 25.0 * s).min(r.height() - 100.0 * s);
            let btn_w = (panel_w - 40.0 * s) / 2.0;
            let back_rect = Rect::from_min_size(Pos2::new(pr.left(), btn_top), Vec2::new(btn_w, btn_h));
            let create_rect = Rect::from_min_size(Pos2::new(pr.left() + btn_w + 40.0 * s, btn_top), Vec2::new(btn_w, btn_h));
            let back_resp = ui.interact(back_rect, egui::Id::new("create_back"), egui::Sense::click());
            let create_resp = ui.interact(create_rect, egui::Id::new("create_ok"), egui::Sense::click());
            frame_button(ui, back_rect, s, back_resp.hovered(), 706, Color32::from_rgb(70, 82, 140));
            outlined_text(ui, back_rect.center(), Align2::CENTER_CENTER, "Назад", 36.0 * s, Color32::WHITE);
            frame_button(ui, create_rect, s, create_resp.hovered(), 707, Color32::from_rgb(70, 82, 140));
            outlined_text(ui, create_rect.center(), Align2::CENTER_CENTER, "Создать", 36.0 * s, Color32::WHITE);
            if back_resp.clicked() { self.show_picker = false; self.view = View::Games; }
            if create_resp.clicked() { self.show_picker = false; self.create_game(); }

            if self.show_picker {
                let pk_w = left_w;
                let pk_h = 320.0 * s;
                let pk_r = Rect::from_min_size(Pos2::new(lx + 48.0 * s, picker_top), Vec2::new(pk_w, pk_h));
                ui.painter().rect_filled(pk_r, 4.0 * s, Color32::from_rgba_unmultiplied(30, 36, 70, 235));
                ui.painter().rect_stroke(pk_r, 4.0 * s, egui::Stroke::new(2.5_f32 * s, gold));
                let head_r = Rect::from_min_size(pk_r.min, Vec2::new(pk_w, 40.0 * s));
                outlined_text(ui, Pos2::new(head_r.left() + 12.0 * s, head_r.center().y), Align2::LEFT_CENTER, "Выбор ярлыка", 22.0 * s, Color32::WHITE);
                let x_r = Rect::from_min_size(Pos2::new(pk_r.right() - 40.0 * s, head_r.top()), Vec2::new(40.0 * s, 40.0 * s));
                let x_resp = ui.interact(x_r, egui::Id::new("picker_close"), egui::Sense::click());
                outlined_text(ui, x_r.center(), Align2::CENTER_CENTER, "X", 22.0 * s, if x_resp.hovered() { gold } else { Color32::from_gray(200) });
                if x_resp.clicked() { self.show_picker = false; }
                let list = self.desktop_list.clone();
                let body_r = Rect::from_min_size(Pos2::new(pk_r.left(), head_r.bottom()), Vec2::new(pk_w, pk_h - 40.0 * s));
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body_r), |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                        ui.set_width(body_r.width() - 12.0 * s);
                        for (name, path) in list.iter() {
                            let (row_r, row_resp) = ui.allocate_exact_size(Vec2::new(body_r.width() - 12.0 * s, 40.0 * s), egui::Sense::click());
                            if row_resp.hovered() {
                                ui.painter().rect_filled(row_r, 3.0 * s, Color32::from_rgb(70, 82, 140));
                            }
                            ui.painter().text(Pos2::new(row_r.left() + 10.0 * s, row_r.center().y), Align2::LEFT_CENTER, name, FontId::proportional(20.0 * s), Color32::WHITE);
                            if row_resp.clicked() {
                                let p = path.clone();
                                self.apply_desktop(p);
                                self.show_picker = false;
                            }
                        }
                    });
                });
            }

            if let Some((m, t0)) = &self.library_msg {
                if t0.elapsed() < Duration::from_secs(3) {
                    ui.painter().text(
                        Pos2::new(r.center().x, btn_top + btn_h + 30.0 * s),
                                      Align2::CENTER_CENTER,
                                      m,
                                      FontId::proportional(24.0 * s),
                                      gold,
                    );
                }
            }
        });
    }
}
