use eframe::egui;
use egui::{Align2, Color32, Pos2, Rect, Vec2};

const SPHERE: [(f32, f32, f32); 15] = [
    (0.0,6.0,10.0),(1.0,4.0,12.0),(2.0,3.0,13.0),(3.0,2.0,14.0),(4.0,2.0,14.0),
    (5.0,1.0,15.0),(6.0,1.0,15.0),(7.0,1.0,15.0),(8.0,1.0,15.0),(9.0,1.0,15.0),
    (10.0,2.0,14.0),(11.0,2.0,14.0),(12.0,3.0,13.0),(13.0,4.0,12.0),(14.0,6.0,10.0),
];

fn hsh(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(374761393).wrapping_add(b.wrapping_mul(668265263));
    x = (x ^ (x >> 13)).wrapping_mul(1274126177);
    x ^ (x >> 16)
}

pub(crate) fn px(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    let sub = 4.0_f32;
    let sk = k / sub;
    let nw = (w * sub).round() as i32;
    let nh = (h * sub).round() as i32;
    for iy in 0..nh {
        for ix in 0..nw {
            let gx = x * sub + ix as f32;
            let gy = y * sub + iy as f32;
            let hh = hsh(gx as u32 + 11, gy as u32 + 7);
            let f = if iy == 0 || ix == 0 { 1.12 } else if iy == nh - 1 || ix == nw - 1 { 0.86 } else if hh % 13 == 0 { 0.94 } else if hh % 17 == 0 { 1.06 } else { 1.0 };
            let col = Color32::from_rgb((c.r() as f32 * f).min(255.0) as u8, (c.g() as f32 * f).min(255.0) as u8, (c.b() as f32 * f).min(255.0) as u8);
            ui.painter().rect_filled(Rect::from_min_size(o + Vec2::new(gx * sk, gy * sk), Vec2::new(sk, sk)), 0.0, col);
        }
    }
}

fn tex_px(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, base: Color32, dark: Color32, light: Color32, seed: u32) {
    px(ui, o, k, x, y, w, h, base);
    if w < 2.0 || h < 2.0 { return; }
    let n = ((w * h) / 3.0).clamp(2.0, 14.0) as u32;
    for i in 0..n {
        let r = hsh(seed, i);
        let sx = x + (r % w as u32) as f32;
        let sy = y + ((r >> 8) % h as u32) as f32;
        let c = if (r >> 16) & 1 == 0 { dark } else { light };
        px(ui, o, k, sx, sy, 1.0, 1.0, c);
    }
}

pub(crate) fn frame_panel(ui: &egui::Ui, r: Rect, s: f32, _seed: u32) {
    ui.painter().rect_filled(r, 6.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 220));
    ui.painter().rect_stroke(r, 6.0 * s, egui::Stroke::new(2.5_f32 * s, Color32::from_rgb(16, 20, 40)));
    ui.painter().rect_stroke(r.shrink(3.0 * s), 4.0 * s, egui::Stroke::new(1.0_f32 * s, Color32::from_rgba_unmultiplied(150, 160, 210, 110)));
}

pub(crate) fn frame_field(ui: &egui::Ui, r: Rect, s: f32, _seed: u32, hot: bool) {
    ui.painter().rect_filled(r, 3.0 * s, Color32::from_rgba_unmultiplied(36, 44, 84, 210));
    ui.painter().rect_stroke(r, 3.0 * s, egui::Stroke::new(2.0_f32 * s, if hot { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(16, 20, 40) }));
    ui.painter().rect_stroke(r.shrink(2.0 * s), 2.0 * s, egui::Stroke::new(1.0_f32 * s, Color32::from_rgba_unmultiplied(150, 160, 210, 70)));
}

pub(crate) fn frame_button(ui: &egui::Ui, r: Rect, s: f32, hot: bool, _seed: u32, base: Color32) {
    let fill = if hot {
        Color32::from_rgb((base.r() as f32 * 1.25).min(255.0) as u8, (base.g() as f32 * 1.25).min(255.0) as u8, (base.b() as f32 * 1.25).min(255.0) as u8)
    } else {
        base
    };
    ui.painter().rect_filled(r, 8.0 * s, fill);
    ui.painter().rect_stroke(r, 8.0 * s, egui::Stroke::new(if hot { 3.5_f32 * s } else { 2.0_f32 * s }, if hot { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(150, 160, 210) }));
}

pub(crate) fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
                      (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
                      (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

pub(crate) fn outlined_text(ui: &egui::Ui, pos: Pos2, align: Align2, label: &str, size: f32, fill: Color32) {
    let font = egui::FontId::proportional(size);
    for (dx, dy) in [(-1.5,-1.5),(-1.5,0.0),(-1.5,1.5),(0.0,-1.5),(0.0,1.5),(1.5,-1.5),(1.5,0.0),(1.5,1.5)] {
        ui.painter().text(pos + Vec2::new(dx, dy), align, label, font.clone(), Color32::BLACK);
    }
    ui.painter().text(pos, align, label, font, fill);
}

pub(crate) fn draw_sign(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let ol = Color32::from_rgb(20, 14, 8);
    let wood = Color32::from_rgb(150, 100, 50);
    let wood_d = Color32::from_rgb(104, 68, 32);
    let wood_l = Color32::from_rgb(190, 138, 80);
    let metal = Color32::from_rgb(214, 200, 160);
    px(ui, o, k, 0.0, 0.0, 16.0, 9.0, ol);
    px(ui, o, k, 6.0, 7.0, 4.0, 9.0, ol);
    tex_px(ui, o, k, 1.0, 1.0, 14.0, 7.0, wood, wood_d, wood_l, 22);
    px(ui, o, k, 1.0, 1.0, 14.0, 1.0, wood_l);
    px(ui, o, k, 1.0, 7.0, 14.0, 1.0, wood_d);
    px(ui, o, k, 3.0, 3.0, 10.0, 1.0, wood_d);
    px(ui, o, k, 3.0, 5.0, 8.0, 1.0, wood_d);
    px(ui, o, k, 10.0, 4.0, 1.0, 1.0, ol);
    px(ui, o, k, 11.0, 5.0, 1.0, 1.0, wood_d);
    px(ui, o, k, 2.0, 2.0, 1.0, 1.0, metal);
    px(ui, o, k, 13.0, 2.0, 1.0, 1.0, metal);
    px(ui, o, k, 2.0, 6.0, 1.0, 1.0, metal);
    px(ui, o, k, 13.0, 6.0, 1.0, 1.0, metal);
    tex_px(ui, o, k, 7.0, 8.0, 2.0, 7.0, wood_d, ol, wood, 11);
    px(ui, o, k, 7.0, 8.0, 1.0, 7.0, wood);
    px(ui, o, k, 4.0, 15.0, 8.0, 1.0, Color32::from_rgb(40, 28, 16));
}

pub(crate) fn draw_sprout(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let ol = Color32::from_rgb(18, 24, 14);
    let green = Color32::from_rgb(90, 180, 80);
    let green_d = Color32::from_rgb(52, 120, 46);
    let green_l = Color32::from_rgb(146, 226, 116);
    let seed = Color32::from_rgb(120, 80, 40);
    let seed_d = Color32::from_rgb(86, 56, 26);
    let seed_l = Color32::from_rgb(164, 116, 66);
    let dirt = Color32::from_rgb(110, 78, 48);
    px(ui, o, k, 2.0, 12.0, 12.0, 4.0, ol);
    px(ui, o, k, 5.0, 9.0, 6.0, 4.0, ol);
    px(ui, o, k, 6.0, 5.0, 4.0, 5.0, ol);
    px(ui, o, k, 2.0, 3.0, 6.0, 5.0, ol);
    px(ui, o, k, 8.0, 2.0, 6.0, 5.0, ol);
    tex_px(ui, o, k, 3.0, 13.0, 10.0, 2.0, dirt, seed_d, seed_l, 61);
    tex_px(ui, o, k, 6.0, 10.0, 4.0, 3.0, seed, seed_d, seed_l, 33);
    px(ui, o, k, 6.0, 10.0, 1.0, 1.0, seed_l);
    px(ui, o, k, 8.0, 12.0, 1.0, 1.0, seed_d);
    px(ui, o, k, 7.0, 6.0, 2.0, 4.0, green);
    px(ui, o, k, 7.0, 6.0, 1.0, 4.0, green_l);
    tex_px(ui, o, k, 3.0, 4.0, 4.0, 3.0, green, green_d, green_l, 44);
    px(ui, o, k, 4.0, 5.0, 2.0, 1.0, green_d);
    px(ui, o, k, 3.0, 4.0, 1.0, 1.0, green_l);
    tex_px(ui, o, k, 9.0, 3.0, 4.0, 3.0, green, green_d, green_l, 55);
    px(ui, o, k, 10.0, 4.0, 2.0, 1.0, green_d);
    px(ui, o, k, 12.0, 3.0, 1.0, 1.0, green_l);
    px(ui, o, k, 7.0, 4.0, 2.0, 2.0, green_l);
}

pub(crate) fn draw_scroll(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let ol = Color32::from_rgb(30, 24, 16);
    let paper = Color32::from_rgb(220, 205, 170);
    let paper_d = Color32::from_rgb(186, 168, 130);
    let paper_l = Color32::from_rgb(242, 230, 200);
    let roll = Color32::from_rgb(160, 140, 100);
    let roll_d = Color32::from_rgb(120, 102, 70);
    px(ui, o, k, 1.0, 0.0, 14.0, 16.0, ol);
    tex_px(ui, o, k, 2.0, 1.0, 12.0, 2.0, roll, roll_d, paper_l, 77);
    px(ui, o, k, 2.0, 2.0, 12.0, 1.0, roll_d);
    tex_px(ui, o, k, 2.0, 13.0, 12.0, 2.0, roll, roll_d, paper_l, 88);
    px(ui, o, k, 2.0, 14.0, 12.0, 1.0, roll_d);
    tex_px(ui, o, k, 3.0, 3.0, 10.0, 10.0, paper, paper_d, paper_l, 66);
    px(ui, o, k, 3.0, 3.0, 1.0, 10.0, paper_d);
    px(ui, o, k, 12.0, 3.0, 1.0, 10.0, paper_l);
    px(ui, o, k, 5.0, 5.0, 6.0, 1.0, Color32::from_rgb(90, 74, 50));
    px(ui, o, k, 5.0, 7.0, 6.0, 1.0, Color32::from_rgb(90, 74, 50));
    px(ui, o, k, 5.0, 9.0, 4.0, 1.0, Color32::from_rgb(90, 74, 50));
    px(ui, o, k, 10.0, 10.0, 2.0, 2.0, Color32::from_rgb(180, 60, 60));
    px(ui, o, k, 10.0, 10.0, 1.0, 1.0, Color32::from_rgb(230, 110, 110));
}

pub(crate) fn draw_trash(ui: &egui::Ui, r: Rect, hot: bool) {
    let k = r.height() / 16.0;
    let o = r.min;
    let body = if hot { Color32::from_rgb(220, 70, 70) } else { Color32::from_rgb(150, 160, 180) };
    let body_l = if hot { Color32::from_rgb(250, 120, 120) } else { Color32::from_rgb(196, 206, 226) };
    let dark = Color32::from_rgb(60, 66, 84);
    px(ui, o, k, 6.0, 0.0, 4.0, 2.0, body);
    tex_px(ui, o, k, 3.0, 2.0, 10.0, 2.0, body, dark, body_l, 99);
    tex_px(ui, o, k, 4.0, 4.0, 8.0, 10.0, body, dark, body_l, 101);
    px(ui, o, k, 6.0, 6.0, 1.0, 6.0, dark);
    px(ui, o, k, 9.0, 6.0, 1.0, 6.0, dark);
}

pub(crate) fn draw_gamepad(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let body = Color32::from_rgb(70, 78, 100);
    let body_l = Color32::from_rgb(104, 114, 142);
    let light = Color32::from_rgb(200, 210, 230);
    tex_px(ui, o, k, 2.0, 5.0, 12.0, 7.0, body, Color32::from_rgb(48, 54, 72), body_l, 111);
    px(ui, o, k, 1.0, 7.0, 1.0, 3.0, body);
    px(ui, o, k, 14.0, 7.0, 1.0, 3.0, body);
    px(ui, o, k, 4.0, 8.0, 3.0, 1.0, light);
    px(ui, o, k, 5.0, 7.0, 1.0, 3.0, light);
    px(ui, o, k, 10.0, 7.0, 1.0, 1.0, Color32::from_rgb(230, 90, 90));
    px(ui, o, k, 12.0, 9.0, 1.0, 1.0, Color32::from_rgb(120, 220, 120));
}

pub(crate) fn draw_world(ui: &egui::Ui, r: Rect, level: usize) {
    let scale = [0.62_f32, 0.82, 1.0][level.min(2)];
    let k = (r.height() / 16.0) * scale;
    let o = r.center() - Vec2::new(8.0 * k, 8.0 * k);
    let outline = Color32::from_rgb(18, 26, 52);
    let ocean = Color32::from_rgb(50, 110, 200);
    let ocean_d = Color32::from_rgb(30, 70, 140);
    let ocean_l = Color32::from_rgb(120, 180, 240);
    let land = Color32::from_rgb(90, 180, 80);
    let land_d = Color32::from_rgb(56, 128, 50);
    let land_l = Color32::from_rgb(140, 220, 110);
    let sand = Color32::from_rgb(220, 200, 140);
    for (y, x0, x1) in SPHERE { px(ui, o, k, x0 - 1.0, y, (x1 - x0) + 2.0, 1.0, outline); }
    for (y, x0, x1) in SPHERE { px(ui, o, k, x0, y, x1 - x0, 1.0, ocean); }
    let mut patches: Vec<(f32, f32, f32, f32)> = vec![(5.0,4.0,3.0,2.0),(9.0,8.0,3.0,2.0)];
    if level >= 1 { patches.extend([(3.0,7.0,4.0,2.0),(8.0,3.0,3.0,3.0),(10.0,10.0,3.0,2.0)]); }
    if level >= 2 { patches.extend([(2.0,6.0,5.0,2.0),(6.0,10.0,4.0,3.0),(11.0,5.0,4.0,2.0),(7.0,2.0,2.0,3.0)]); }
    for (i, (x, y, w, h)) in patches.iter().enumerate() {
        tex_px(ui, o, k, *x, *y, *w, *h, land, land_d, land_l, 200 + i as u32);
    }
    px(ui, o, k, 5.0, 6.0, 3.0, 1.0, sand);
    px(ui, o, k, 9.0, 10.0, 3.0, 1.0, sand);
    if level >= 2 {
        px(ui, o, k, 6.0, 0.0, 4.0, 1.0, Color32::from_rgb(235, 245, 250));
        px(ui, o, k, 6.0, 14.0, 4.0, 1.0, Color32::from_rgb(235, 245, 250));
    }
    px(ui, o, k, 4.0, 3.0, 1.0, 1.0, ocean_l);
    px(ui, o, k, 5.0, 2.0, 1.0, 1.0, ocean_l);
    px(ui, o, k, 3.0, 5.0, 1.0, 1.0, ocean_l);
    px(ui, o, k, 10.0, 11.0, 1.0, 1.0, ocean_d);
    px(ui, o, k, 11.0, 10.0, 1.0, 1.0, ocean_d);
    px(ui, o, k, 12.0, 12.0, 1.0, 1.0, ocean_d);
}

pub(crate) fn draw_preview(ui: &egui::Ui, r: Rect) {
    let dark_f = Color32::from_rgb(36, 26, 16);
    let tan = Color32::from_rgb(201, 162, 107);
    let tan_d = Color32::from_rgb(150, 116, 70);
    ui.painter().rect_filled(r, 2.0, dark_f);
    ui.painter().rect_filled(r.shrink(2.0), 1.0, tan);
    ui.painter().rect_stroke(r.shrink(2.0), 1.0, egui::Stroke::new(1.5_f32, tan_d));
    ui.painter().rect_filled(r.shrink(5.0), 1.0, dark_f);
    let sc = r.shrink(7.0);
    let k = sc.height() / 32.0;
    let o = sc.min;

    let sky = Color32::from_rgb(126, 154, 178);
    let sky_l = Color32::from_rgb(139, 166, 189);
    let cloud = Color32::from_rgb(169, 189, 201);
    let cloud_d = Color32::from_rgb(159, 180, 194);
    let sun_c = Color32::from_rgb(246, 242, 198);
    let sun_g = Color32::from_rgb(233, 229, 171);
    let mount = Color32::from_rgb(100, 128, 156);
    let mount_l = Color32::from_rgb(112, 140, 166);
    let green = Color32::from_rgb(74, 158, 63);
    let green_d = Color32::from_rgb(47, 122, 42);
    let green_l = Color32::from_rgb(108, 196, 90);
    let dirt = Color32::from_rgb(150, 96, 60);
    let dirt_d = Color32::from_rgb(110, 69, 41);
    let dirt_l = Color32::from_rgb(176, 122, 76);
    let water = Color32::from_rgb(127, 180, 217);
    let water_l = Color32::from_rgb(168, 207, 232);
    let water_d = Color32::from_rgb(95, 146, 184);
    let trunk = Color32::from_rgb(122, 74, 42);

    px(ui, o, k, 0.0, 0.0, 32.0, 20.0, sky);
    px(ui, o, k, 0.0, 0.0, 32.0, 3.0, sky_l);
    px(ui, o, k, 7.0, 2.0, 6.0, 6.0, sun_g);
    px(ui, o, k, 8.0, 3.0, 4.0, 4.0, sun_c);
    px(ui, o, k, 14.0, 3.0, 8.0, 1.0, cloud);
    px(ui, o, k, 18.0, 5.0, 9.0, 1.0, cloud);
    px(ui, o, k, 24.0, 2.0, 6.0, 1.0, cloud_d);
    px(ui, o, k, 3.0, 7.0, 6.0, 1.0, cloud_d);
    let tops: [i32; 32] = [16,15,14,13,12,11,11,12,13,14,15,15,14,13,12,11,10,10,11,12,13,14,14,13,12,11,12,13,14,15,15,16];
    for (x, t) in tops.iter().enumerate() {
        px(ui, o, k, x as f32, *t as f32, 1.0, (20 - *t) as f32, mount);
        px(ui, o, k, x as f32, *t as f32, 1.0, 1.0, mount_l);
    }
    tex_px(ui, o, k, 0.0, 8.0, 6.0, 5.0, green, green_d, green_l, 401);
    px(ui, o, k, 0.0, 8.0, 6.0, 1.0, green_l);
    px(ui, o, k, 2.0, 13.0, 2.0, 4.0, trunk);
    tex_px(ui, o, k, 0.0, 13.0, 5.0, 9.0, dirt, dirt_d, dirt_l, 402);
    px(ui, o, k, 4.0, 13.0, 1.0, 9.0, dirt_d);
    tex_px(ui, o, k, 0.0, 22.0, 32.0, 10.0, dirt, dirt_d, dirt_l, 403);
    px(ui, o, k, 0.0, 22.0, 7.0, 5.0, water);
    px(ui, o, k, 0.0, 22.0, 7.0, 1.0, water_l);
    px(ui, o, k, 0.0, 26.0, 7.0, 1.0, water_d);
    tex_px(ui, o, k, 4.0, 19.0, 28.0, 3.0, green, green_d, green_l, 404);
    px(ui, o, k, 4.0, 21.0, 28.0, 1.0, green_d);
    for bx in [5.0, 9.0, 13.0, 17.0, 21.0, 25.0, 29.0] { px(ui, o, k, bx, 18.0, 1.0, 1.0, green); }
    for tx in [6.0, 12.0, 20.0, 27.0] { px(ui, o, k, tx, 19.0, 1.0, 1.0, green_l); }
    let stone = Color32::from_rgb(143, 143, 143);
    let stone_d = Color32::from_rgb(111, 111, 111);
    px(ui, o, k, 8.0, 26.0, 2.0, 2.0, stone);
    px(ui, o, k, 9.0, 27.0, 1.0, 1.0, stone_d);
    px(ui, o, k, 14.0, 29.0, 2.0, 1.0, stone);
    px(ui, o, k, 21.0, 27.0, 2.0, 2.0, stone_d);
    px(ui, o, k, 27.0, 30.0, 2.0, 1.0, stone);
    px(ui, o, k, 3.0, 28.0, 2.0, 1.0, stone_d);
    px(ui, o, k, 26.0, 12.0, 1.0, 7.0, trunk);
    px(ui, o, k, 25.0, 14.0, 1.0, 1.0, trunk);
    px(ui, o, k, 27.0, 16.0, 1.0, 1.0, trunk);
    tex_px(ui, o, k, 24.0, 10.0, 5.0, 3.0, green, green_d, green_l, 405);
    px(ui, o, k, 24.0, 10.0, 5.0, 1.0, green_l);
    tex_px(ui, o, k, 25.0, 13.0, 3.0, 2.0, green, green_d, green_l, 406);

    let rabbit: [(i32, i32); 26] = [
        (17,13),(19,13),
        (17,14),(19,14),
        (16,15),(17,15),(18,15),(19,15),(20,15),
        (16,16),(18,16),(19,16),(20,16),(21,16),
        (16,17),(17,17),(18,17),(19,17),(20,17),(21,17),(22,17),
        (17,18),(18,18),(19,18),(20,18),(21,18),
    ];
    let in_r = |x: i32, y: i32| rabbit.iter().any(|c| c.0 == x && c.1 == y);
    let fur_o = Color32::from_rgb(85, 96, 108);
    for y in 12..20 {
        for x in 15..24 {
            if in_r(x, y) { continue; }
            let mut touch = false;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if in_r(x + dx, y + dy) { touch = true; }
                }
            }
            if touch { px(ui, o, k, x as f32, y as f32, 1.0, 1.0, fur_o); }
        }
    }
    let white = Color32::from_rgb(242, 244, 246);
    let shade = Color32::from_rgb(216, 220, 226);
    for (x, y) in rabbit {
        let c = if y == 18 { shade } else { white };
        px(ui, o, k, x as f32, y as f32, 1.0, 1.0, c);
    }
    px(ui, o, k, 22.0, 17.0, 1.0, 1.0, Color32::from_rgb(255, 255, 255));
    px(ui, o, k, 17.0, 16.0, 1.0, 1.0, Color32::from_rgb(42, 38, 38));
}

fn person_spec(shirt: Color32) -> Vec<(i32, i32, i32, i32, Color32, u8)> {
    let skin = Color32::from_rgb(232, 190, 150);
    let hair = Color32::from_rgb(122, 62, 22);
    let pants = Color32::from_rgb(52, 62, 120);
    let shoe = Color32::from_rgb(70, 44, 24);
    let belt = Color32::from_rgb(40, 32, 24);
    vec![
        (3,0,6,2,hair,0),(2,1,2,3,hair,0),(8,1,2,3,hair,0),
        (3,2,6,4,skin,0),
        (3,6,6,4,shirt,0),(2,6,1,3,shirt,0),(9,6,1,3,shirt,0),
        (2,9,1,1,skin,0),(9,9,1,1,skin,0),
        (3,10,6,1,belt,0),
        (3,11,2,3,pants,1),(7,11,2,3,pants,2),
        (2,14,3,1,shoe,1),(7,14,3,1,shoe,2),
    ]
}

fn render_persons(ui: &egui::Ui, o: Pos2, k: f32, placements: &[(i32, i32, Color32, u32)]) {
    let outline = Color32::from_rgb(16, 18, 30);
    for (ox, oy, shirt, seed) in placements {
        let spec = person_spec(*shirt);
        for (x, y, w, h, _c, mode) in &spec {
            let r = match mode {
                1 => (*x - 1, *y - 1, *w + 1, *h + 2),
                2 => (*x, *y - 1, *w + 1, *h + 2),
                _ => (*x - 1, *y - 1, *w + 2, *h + 2),
            };
            px(ui, o, k, (ox + r.0) as f32, (oy + r.1) as f32, r.2 as f32, r.3 as f32, outline);
        }
        let skin = Color32::from_rgb(232, 190, 150);
        let skin_d = Color32::from_rgb(196, 150, 112);
        let hair = Color32::from_rgb(122, 62, 22);
        let hair_d = Color32::from_rgb(88, 42, 14);
        let hair_l = Color32::from_rgb(158, 88, 38);
        let shirt_d = Color32::from_rgb((shirt.r() as f32 * 0.62) as u8, (shirt.g() as f32 * 0.62) as u8, (shirt.b() as f32 * 0.62) as u8);
        let shirt_l = Color32::from_rgb((shirt.r() as f32 * 1.25).min(255.0) as u8, (shirt.g() as f32 * 1.25).min(255.0) as u8, (shirt.b() as f32 * 1.25).min(255.0) as u8);
        let pants = Color32::from_rgb(52, 62, 120);
        let pants_d = Color32::from_rgb(36, 44, 88);
        let pants_l = Color32::from_rgb(76, 88, 156);
        let shoe_l = Color32::from_rgb(104, 68, 38);
        let buckle = Color32::from_rgb(180, 150, 60);
        let eye = Color32::from_rgb(28, 22, 22);
        for (x, y, w, h, c, _mode) in &spec {
            let (d, l) = match *c {
                cc if cc == hair => (hair_d, hair_l),
                cc if cc == skin => (skin_d, skin),
                cc if cc == *shirt => (shirt_d, shirt_l),
                cc if cc == pants => (pants_d, pants_l),
                _ => (Color32::from_rgb((c.r() as f32 * 0.7) as u8, (c.g() as f32 * 0.7) as u8, (c.b() as f32 * 0.7) as u8),
                      Color32::from_rgb((c.r() as f32 * 1.2).min(255.0) as u8, (c.g() as f32 * 1.2).min(255.0) as u8, (c.b() as f32 * 1.2).min(255.0) as u8)),
            };
            tex_px(ui, o, k, (ox + *x) as f32, (oy + *y) as f32, *w as f32, *h as f32, *c, d, l, seed + (*x as u32) * 7 + (*y as u32));
        }
        px(ui, o, k, (ox + 3) as f32, (oy + 5) as f32, 6.0, 1.0, skin_d);
        px(ui, o, k, (ox + 4) as f32, (oy + 3) as f32, 1.0, 1.0, eye);
        px(ui, o, k, (ox + 7) as f32, (oy + 3) as f32, 1.0, 1.0, eye);
        px(ui, o, k, (ox + 5) as f32, (oy + 4) as f32, 2.0, 1.0, skin_d);
        px(ui, o, k, (ox + 5) as f32, (oy + 10) as f32, 2.0, 1.0, buckle);
        px(ui, o, k, (ox + 2) as f32, (oy + 14) as f32, 1.0, 1.0, shoe_l);
        px(ui, o, k, (ox + 7) as f32, (oy + 14) as f32, 1.0, 1.0, shoe_l);
    }
}

pub(crate) fn draw_category_icon(ui: &egui::Ui, slot: Rect, i: usize) {
    if i == 0 {
        let k = (slot.width() / 12.0).min(slot.height() / 17.0);
        let o = slot.center() - Vec2::new(6.0 * k, 7.5 * k);
        render_persons(ui, o, k, &[(0, 0, Color32::from_rgb(70, 140, 80), 41)]);
    } else {
        let k = (slot.width() / 21.0).min(slot.height() / 18.0);
        let c = slot.center();
        let oc = c - Vec2::new(6.0 * k, 7.5 * k);
        let side = Color32::from_rgb(120, 45, 45);
        render_persons(ui, oc + Vec2::new(-5.0 * k, 1.0 * k), k, &[(0, 0, side, 51)]);
        render_persons(ui, oc + Vec2::new(5.0 * k, 1.0 * k), k, &[(0, 0, side, 52)]);
        render_persons(ui, oc, k, &[(0, 0, Color32::from_rgb(190, 60, 60), 53)]);
    }
}
