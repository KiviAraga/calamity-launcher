use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Vec2};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MUSIC_SUBDIR: &str = "MusicOgg";
const MPV_SOCK: &str = "/tmp/calamity_mpv.sock";
const MONTHS: [&str; 12] = ["января","февраля","марта","апреля","мая","июня","июля","августа","сентября","октября","ноября","декабря"];
const PROFILE_NAMES: [&str; 2] = ["Синглплеер", "Мультиплеер"];
const DIFF_NAMES: [&str; 5] = ["Пацифизм", "Путешествие", "Классика", "Эксперт", "Мастер"];
const DIFF_COLORS: [Color32; 5] = [
    Color32::from_rgb(90, 220, 180),
    Color32::from_rgb(230, 90, 200),
    Color32::from_rgb(230, 230, 230),
    Color32::from_rgb(240, 160, 60),
    Color32::from_rgb(230, 60, 60),
];
const SIZE_NAMES: [&str; 3] = ["Маленький", "Средний", "Большой"];

fn d_true() -> bool { true }
fn d_logo_pos() -> [f32; 2] { [0.05, 0.15] }
fn d_clock_pos() -> [f32; 2] { [0.5, 0.1] }
fn d_menu_pos() -> [f32; 2] { [0.07, 0.25] }
fn d_bar_pos() -> [f32; 2] { [0.015, 0.92] }

fn now_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn fmt_playtime(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

fn fmt_size(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 { format!("{:.1} ГБ", b as f64 / 1073741824.0) }
    else if b >= 1024 * 1024 { format!("{:.0} МБ", b as f64 / 1048576.0) }
    else { format!("{} КБ", b / 1024) }
}

fn size_class(b: u64) -> usize {
    if b < 1024 * 1024 * 1024 { 0 } else if b < 10 * 1024 * 1024 * 1024 { 1 } else { 2 }
}

fn fmt_date(ts: f64) -> String {
    let st = UNIX_EPOCH + Duration::from_secs_f64(ts.max(0.0));
    chrono::DateTime::<chrono::Local>::from(st).format("%d.%m.%Y").to_string()
}

fn read_desktop(path: &str) -> Option<(String, String, String)> {
    let txt = fs::read_to_string(path).ok()?;
    let mut name = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    for line in txt.lines() {
        let l = line.trim();
        if let Some(v) = l.strip_prefix("Name=") { if name.is_empty() { name = v.trim().to_string(); } }
        else if let Some(v) = l.strip_prefix("Exec=") { if exec.is_empty() { exec = v.trim().to_string(); } }
        else if let Some(v) = l.strip_prefix("Icon=") { if icon.is_empty() { icon = v.trim().to_string(); } }
    }
    if exec.is_empty() { return None; }
    let clean = exec.split_whitespace().filter(|t| !t.starts_with('%')).collect::<Vec<_>>().join(" ");
    Some((name, clean, icon))
}

fn resolve_icon(icon: &str) -> Option<PathBuf> {
    if icon.is_empty() { return None; }
    let p = Path::new(icon);
    if p.is_file() { return Some(p.to_path_buf()); }
    let home = std::env::var("HOME").unwrap_or_default();
    let stem = icon.trim_end_matches(".png");
    let bases = [
        "/usr/share/pixmaps".to_string(),
        "/usr/share/icons/hicolor/48x48/apps".to_string(),
        "/usr/share/icons/hicolor/64x64/apps".to_string(),
        "/usr/share/icons/hicolor/128x128/apps".to_string(),
        "/usr/share/icons/hicolor/256x256/apps".to_string(),
        "/usr/share/icons/breeze/apps/48".to_string(),
        "/usr/share/icons/breeze-dark/apps/48".to_string(),
        format!("{}/.local/share/icons/hicolor/48x48/apps", home),
            format!("{}/.local/share/icons/hicolor/128x128/apps", home),
    ];
    for base in bases {
        for ext in ["png", "xpm"] {
            let c = Path::new(&base).join(format!("{}.{}", stem, ext));
            if c.is_file() { return Some(c); }
        }
    }
    None
}

fn game_weight(desktop: &str) -> u64 {
    let Some((_, exec, _)) = read_desktop(desktop) else { return 0; };
    let cmd0 = exec.split_whitespace().next().unwrap_or("");
    if cmd0.is_empty() { return 0; }
    let exe = if Path::new(cmd0).is_file() {
        PathBuf::from(cmd0)
    } else {
        Command::new("which").arg(cmd0).output().ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_default()
    };
    let s = exe.to_string_lossy().to_string();
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(pos) = s.find("/steamapps/common/") {
        let start = pos + "/steamapps/common/".len();
        if let Some(end) = s[start..].find('/') {
            cands.push(PathBuf::from(&s[..start + end]));
        }
    }
    let parent = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let pname = parent.to_string_lossy().to_string();
    if ["/usr/bin", "/bin", "/usr/local/bin", "/usr/games"].contains(&pname.as_str()) {
        if let Some(n) = exe.file_name() {
            let home = std::env::var("HOME").unwrap_or_default();
            cands.push(PathBuf::from("/opt").join(n));
            cands.push(PathBuf::from("/usr/share").join(n));
            cands.push(PathBuf::from("/usr/share/games").join(n));
            cands.push(PathBuf::from(format!("{}/.local/share/{}", home, n.to_string_lossy())));
            cands.push(PathBuf::from(format!("{}/.local/share/Steam/steamapps/common/{}", home, n.to_string_lossy())));
        }
    } else if !pname.is_empty() {
        cands.push(parent);
    }
    for d in cands {
        if d.is_dir() {
            if let Ok(o) = Command::new("du").arg("-sb").arg(&d).output() {
                if o.status.success() {
                    let t = String::from_utf8_lossy(&o.stdout);
                    if let Some(v) = t.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                        return v;
                    }
                }
            }
        }
    }
    0
}

fn outlined_text(ui: &egui::Ui, pos: Pos2, align: Align2, label: &str, size: f32, fill: Color32) {
    let font = FontId::proportional(size);
    for (dx, dy) in [(-1.5,-1.5),(-1.5,0.0),(-1.5,1.5),(0.0,-1.5),(0.0,1.5),(1.5,-1.5),(1.5,0.0),(1.5,1.5)] {
        ui.painter().text(pos + Vec2::new(dx, dy), align, label, font.clone(), Color32::BLACK);
    }
    ui.painter().text(pos, align, label, font, fill);
}

fn px(ui: &egui::Ui, o: Pos2, k: f32, x: f32, y: f32, w: f32, h: f32, c: Color32) {
    ui.painter().rect_filled(Rect::from_min_size(o + Vec2::new(x * k, y * k), Vec2::new(w * k, h * k)), 0.0, c);
}

fn draw_sign(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let wood = Color32::from_rgb(150, 100, 50);
    let dark = Color32::from_rgb(90, 60, 30);
    px(ui, o, k, 7.0, 6.0, 2.0, 10.0, dark);
    px(ui, o, k, 2.0, 2.0, 12.0, 6.0, wood);
    px(ui, o, k, 2.0, 2.0, 12.0, 1.0, dark);
    px(ui, o, k, 2.0, 7.0, 12.0, 1.0, dark);
    px(ui, o, k, 4.0, 4.0, 8.0, 1.0, dark);
    px(ui, o, k, 4.0, 6.0, 6.0, 1.0, dark);
}

fn draw_sprout(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let green = Color32::from_rgb(90, 180, 80);
    px(ui, o, k, 6.0, 10.0, 4.0, 4.0, Color32::from_rgb(120, 80, 40));
    px(ui, o, k, 7.0, 6.0, 2.0, 4.0, green);
    px(ui, o, k, 4.0, 4.0, 3.0, 2.0, green);
    px(ui, o, k, 9.0, 3.0, 3.0, 2.0, green);
}

fn draw_trash(ui: &egui::Ui, r: Rect, hot: bool) {
    let k = r.height() / 16.0;
    let o = r.min;
    let body = if hot { Color32::from_rgb(220, 70, 70) } else { Color32::from_rgb(150, 160, 180) };
    let dark = Color32::from_rgb(60, 66, 84);
    px(ui, o, k, 6.0, 0.0, 4.0, 2.0, body);
    px(ui, o, k, 3.0, 2.0, 10.0, 2.0, body);
    px(ui, o, k, 4.0, 4.0, 8.0, 10.0, body);
    px(ui, o, k, 6.0, 6.0, 1.0, 6.0, dark);
    px(ui, o, k, 9.0, 6.0, 1.0, 6.0, dark);
}

fn draw_gamepad(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 16.0;
    let o = r.min;
    let body = Color32::from_rgb(70, 78, 100);
    let light = Color32::from_rgb(200, 210, 230);
    px(ui, o, k, 2.0, 5.0, 12.0, 7.0, body);
    px(ui, o, k, 1.0, 7.0, 1.0, 3.0, body);
    px(ui, o, k, 14.0, 7.0, 1.0, 3.0, body);
    px(ui, o, k, 4.0, 8.0, 3.0, 1.0, light);
    px(ui, o, k, 5.0, 7.0, 1.0, 3.0, light);
    px(ui, o, k, 10.0, 7.0, 1.0, 1.0, Color32::from_rgb(230, 90, 90));
    px(ui, o, k, 12.0, 9.0, 1.0, 1.0, Color32::from_rgb(120, 220, 120));
}

fn draw_preview(ui: &egui::Ui, r: Rect) {
    let k = r.height() / 24.0;
    let o = r.min;
    let white = Color32::from_rgb(245, 245, 245);
    px(ui, o, k, 0.0, 0.0, 32.0, 14.0, Color32::from_rgb(120, 180, 230));
    px(ui, o, k, 0.0, 0.0, 32.0, 4.0, Color32::from_rgb(150, 205, 240));
    px(ui, o, k, 25.0, 2.0, 4.0, 4.0, Color32::from_rgb(250, 220, 90));
    px(ui, o, k, 4.0, 3.0, 6.0, 2.0, white);
    px(ui, o, k, 14.0, 5.0, 5.0, 2.0, white);
    px(ui, o, k, 0.0, 14.0, 32.0, 2.0, Color32::from_rgb(90, 170, 80));
    px(ui, o, k, 0.0, 16.0, 32.0, 8.0, Color32::from_rgb(120, 85, 55));
    px(ui, o, k, 3.0, 18.0, 2.0, 1.0, Color32::from_rgb(95, 66, 42));
    px(ui, o, k, 12.0, 20.0, 2.0, 1.0, Color32::from_rgb(95, 66, 42));
    px(ui, o, k, 24.0, 17.0, 2.0, 1.0, Color32::from_rgb(95, 66, 42));
    px(ui, o, k, 5.0, 10.0, 2.0, 4.0, Color32::from_rgb(110, 70, 40));
    px(ui, o, k, 3.0, 6.0, 6.0, 4.0, Color32::from_rgb(70, 140, 70));
    px(ui, o, k, 4.0, 5.0, 4.0, 1.0, Color32::from_rgb(70, 140, 70));
    // кролик
    px(ui, o, k, 19.0, 8.0, 1.0, 3.0, white);
    px(ui, o, k, 22.0, 8.0, 1.0, 3.0, white);
    px(ui, o, k, 19.0, 9.0, 1.0, 1.0, Color32::from_rgb(240, 170, 180));
    px(ui, o, k, 22.0, 9.0, 1.0, 1.0, Color32::from_rgb(240, 170, 180));
    px(ui, o, k, 18.0, 10.0, 5.0, 3.0, white);
    px(ui, o, k, 21.0, 11.0, 1.0, 1.0, Color32::from_rgb(40, 40, 40));
    px(ui, o, k, 23.0, 12.0, 1.0, 1.0, Color32::from_rgb(240, 170, 180));
    px(ui, o, k, 16.0, 12.0, 7.0, 2.0, white);
    px(ui, o, k, 15.0, 12.0, 1.0, 2.0, white);
    px(ui, o, k, 17.0, 14.0, 1.0, 1.0, white);
    px(ui, o, k, 21.0, 14.0, 1.0, 1.0, white);
    ui.painter().rect_stroke(r, 2.0, egui::Stroke::new(2.0_f32, Color32::from_rgb(200, 180, 120)));
}

fn draw_person(ui: &egui::Ui, c: Pos2, k: f32, shirt: Color32) {
    let skin = Color32::from_rgb(232, 190, 150);
    let hair = Color32::from_rgb(122, 62, 22);
    let eye = Color32::from_rgb(30, 24, 24);
    ui.painter().circle_filled(c + Vec2::new(0.0, -15.0 * k), 9.0 * k, hair);
    ui.painter().circle_filled(c + Vec2::new(0.0, -11.0 * k), 7.5 * k, skin);
    ui.painter().circle_filled(c + Vec2::new(-3.0 * k, -11.0 * k), 1.2 * k, eye);
    ui.painter().circle_filled(c + Vec2::new(3.0 * k, -11.0 * k), 1.2 * k, eye);
    let body = Rect::from_center_size(c + Vec2::new(0.0, 10.0 * k), Vec2::new(28.0 * k, 24.0 * k));
    ui.painter().rect_filled(body, 7.0 * k, shirt);
}

fn draw_category_icon(ui: &egui::Ui, slot: Rect, i: usize) {
    let c = slot.center() + Vec2::new(0.0, 2.0);
    if i == 0 {
        draw_person(ui, c, slot.height() / 48.0, Color32::from_rgb(70, 140, 80));
    } else {
        let k = slot.height() / 56.0;
        let dark = Color32::from_rgb(120, 45, 45);
        draw_person(ui, c + Vec2::new(-14.0 * k, 3.0 * k), k * 0.78, dark);
        draw_person(ui, c + Vec2::new(14.0 * k, 3.0 * k), k * 0.78, dark);
        draw_person(ui, c, k, Color32::from_rgb(190, 60, 60));
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct GameEntry {
    name: String,
    desktop: String,
    #[serde(default)] icon: String,
    #[serde(default)] difficulty: usize,
    #[serde(default)] size_bytes: u64,
    #[serde(default)] description: String,
    #[serde(default)] created: f64,
    #[serde(default)] profile: usize,
}

#[derive(Clone)]
struct Draft {
    name: String,
    desktop: String,
    icon: String,
    difficulty: usize,
    description: String,
    size_bytes: u64,
    size_known: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Self { name: String::new(), desktop: String::new(), icon: String::new(), difficulty: 2, description: String::new(), size_bytes: 0, size_known: false }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Config {
    #[serde(default)] logo_index: usize,
    #[serde(default)] wallpaper: String,
    #[serde(default)] shuffle: bool,
    #[serde(default)] repeat: bool,
    #[serde(default = "d_true")] clock_on: bool,
    #[serde(default = "d_true")] show_logo: bool,
    #[serde(default = "d_true")] show_menu: bool,
    #[serde(default = "d_true")] show_bar: bool,
    #[serde(default = "d_true")] b_gallery: bool,
    #[serde(default = "d_true")] b_logo: bool,
    #[serde(default = "d_true")] b_music: bool,
    #[serde(default = "d_true")] b_playlist: bool,
    #[serde(default = "d_true")] b_hide: bool,
    #[serde(default)] edit_mode: bool,
    #[serde(default = "d_logo_pos")] logo_pos: [f32; 2],
    #[serde(default = "d_clock_pos")] clock_pos: [f32; 2],
    #[serde(default = "d_menu_pos")] menu_pos: [f32; 2],
    #[serde(default = "d_bar_pos")] bar_pos: [f32; 2],
    #[serde(default)] playtime_single: f64,
    #[serde(default)] playtime_multi: f64,
    #[serde(default)] active_profile: Option<usize>,
    #[serde(default)] session_start: f64,
    #[serde(default)] games: Vec<GameEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            logo_index: 0, wallpaper: String::new(), shuffle: false, repeat: false,
            clock_on: true, show_logo: true, show_menu: true, show_bar: true,
            b_gallery: true, b_logo: true, b_music: true, b_playlist: true, b_hide: true,
            edit_mode: false,
            logo_pos: d_logo_pos(), clock_pos: d_clock_pos(), menu_pos: d_menu_pos(), bar_pos: d_bar_pos(),
            playtime_single: 0.0, playtime_multi: 0.0, active_profile: None, session_start: 0.0,
            games: Vec::new(),
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum View { Menu, Library, Games, GameCreate, SettingsVisibility, SettingsPosition, LogoGallery, WallpaperGallery, Playlist }

struct LauncherApp {
    view: View,
    hidden: bool,
    show_exit: bool,
    player_open: bool,
    home: String,
    base: String,
    cfg: Config,
    backup_cfg: Option<Config>,
    wallpapers: Vec<PathBuf>,
    playlist: Vec<PathBuf>,
    logo_paths: Vec<Option<PathBuf>>,
    icon_tex: HashMap<String, egui::TextureHandle>,
    logo_tex: Option<egui::TextureHandle>,
    logo_loaded_idx: isize,
    logo_thumbs: Vec<Option<egui::TextureHandle>>,
    bg_tex: Option<egui::TextureHandle>,
    bg_name: String,
    thumbs: Vec<Option<egui::TextureHandle>>,
    track_idx: usize,
    playing: bool,
    child: Option<std::process::Child>,
    rng: u64,
    pos: f64,
    dur: f64,
    last_ipc: Instant,
    uuid_multiplayer: String,
    uuid_singleplayer: String,
    uuid_multitasking: String,
    uuid_workshop: String,
    hover_index: Option<usize>,
    last_autosave: Instant,
    library_msg: Option<(String, Instant)>,
    reset_confirm: Option<Instant>,
    games_profile: usize,
    draft: Draft,
    size_job: Option<(String, std::sync::mpsc::Receiver<u64>)>,
    game_icons: HashMap<String, egui::TextureHandle>,
    pending_delete: Option<usize>,
}

fn is_image(p: &Path) -> bool {
    match p.extension().and_then(|s| s.to_str()).map(|s| s.to_lowercase()) {
        Some(e) => e == "png" || e == "jpg" || e == "jpeg",
        None => false,
    }
}

fn is_music(p: &Path) -> bool {
    match p.extension().and_then(|s| s.to_str()).map(|s| s.to_lowercase()) {
        Some(e) => e == "mp3" || e == "ogg" || e == "flac" || e == "wav",
        None => false,
    }
}

fn scan_files(dir: &Path, music: bool) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                let ok = if music { is_music(&p) } else { is_image(&p) };
                if ok { v.push(p); }
            }
        }
    }
    v.sort();
    v
}

fn display_name(p: &Path) -> String {
    let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
    if stem.ends_with("Menu") {
        let base = &stem[..stem.len() - 4];
        let mut out = String::new();
        for (i, ch) in base.chars().enumerate() {
            if ch.is_uppercase() && i != 0 { out.push(' '); }
            out.push(ch);
        }
        out
    } else {
        stem
    }
}

fn format_t(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn mpv_cmd(cmd: serde_json::Value) -> Option<serde_json::Value> {
    let mut stream = UnixStream::connect(MPV_SOCK).ok()?;
    stream.set_read_timeout(Some(Duration::from_millis(250))).ok()?;
    let mut s = cmd.to_string();
    s.push('\n');
    stream.write_all(s.as_bytes()).ok()?;
    let mut buf = Vec::new();
    let mut tmp = [0u8; 2048];
    for _ in 0..8 {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                for line in buf.split(|&b| b == b'\n') {
                    if let Ok(v) = serde_json::from_slice::<serde_json::Value>(line) {
                        if v.get("request_id").and_then(|r| r.as_i64()) == Some(1) {
                            return Some(v);
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }
    None
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
                      (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
                      (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/home/calamity".to_string());
        let base = format!("{}/DieWithASmile", home);

        let mut fonts = egui::FontDefinitions::default();
        for cand in ["font.ttf", "font.otf", "Font.ttf", "UI/font.ttf", "UI/font.otf"] {
            let p = Path::new(&base).join(cand);
            if let Ok(bytes) = fs::read(&p) {
                fonts.font_data.insert("custom".to_string(), egui::FontData::from_owned(bytes));
                fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "custom".to_string());
                fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "custom".to_string());
                break;
            }
        }
        cc.egui_ctx.set_fonts(fonts);

        let cfg_path = format!("{}/.config/calamity_launcher/config.json", home);
        let cfg: Config = fs::read_to_string(&cfg_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

        let wallpapers = scan_files(Path::new(&base).join("wallpaper").as_path(), false);
        let playlist = scan_files(Path::new(&base).join(MUSIC_SUBDIR).as_path(), true);
        let mut logo_paths = Vec::new();
        for i in 1..=5 {
            let v = scan_files(Path::new(&base).join("Logo").join(i.to_string()).as_path(), false);
            logo_paths.push(v.first().cloned());
        }

        let mut icon_tex = HashMap::new();
        let names = ["ChangeLogo","EditPlaylist","Gallery","Hide","LockSong","PlayerOff","PlayerOn","Show","Shuffle","UnlockSong","UploadSong"];
        for n in names {
            let p = Path::new(&base).join("UI").join(format!("{}.png", n));
            if let Ok(img) = image::open(&p) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let px = rgba.as_raw().clone();
                icon_tex.insert(n.to_string(), cc.egui_ctx.load_texture(n, egui::ColorImage::from_rgba_unmultiplied(size, &px), Default::default()));
            }
        }

        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(12345);

        let mut app = Self {
            view: View::Menu,
            hidden: false,
            show_exit: false,
            player_open: false,
            home,
            base,
            cfg,
            backup_cfg: None,
            wallpapers,
            playlist,
            logo_paths,
            icon_tex,
            logo_tex: None,
            logo_loaded_idx: -1,
            logo_thumbs: vec![None; 5],
            bg_tex: None,
            bg_name: String::new(),
            thumbs: Vec::new(),
            track_idx: 0,
            playing: false,
            child: None,
            rng: seed,
            pos: 0.0,
            dur: 0.0,
            last_ipc: Instant::now(),
            uuid_multiplayer: "644d4824-7694-4f34-911b-39ddefa297a4".to_string(),
            uuid_singleplayer: "73c68bd3-f026-494e-9ca0-d75a843ca66f".to_string(),
            uuid_multitasking: "12b195cc-b5fe-4c13-956b-49488f3a6b45".to_string(),
            uuid_workshop: "69dc0c38-aa3f-4f98-a201-a59af13fdf26".to_string(),
            hover_index: None,
            last_autosave: Instant::now(),
            library_msg: None,
            reset_confirm: None,
            games_profile: 0,
            draft: Draft::default(),
            size_job: None,
            game_icons: HashMap::new(),
            pending_delete: None,
        };
        app.thumbs = vec![None; app.wallpapers.len()];
        if app.cfg.wallpaper.is_empty() {
            if let Some(p) = app.wallpapers.first() {
                app.cfg.wallpaper = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            }
        }
        app.fold_time();
        app.save_cfg();
        app
    }

    fn save_cfg(&self) {
        let dir = format!("{}/.config/calamity_launcher", self.home);
        let _ = fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(&self.cfg) {
            let _ = fs::write(format!("{}/config.json", dir), s);
        }
    }

    fn fold_time(&mut self) {
        let now = now_secs();
        if let Some(i) = self.cfg.active_profile {
            if self.cfg.session_start > 0.0 {
                let d = (now - self.cfg.session_start).max(0.0);
                if i == 0 { self.cfg.playtime_single += d; } else { self.cfg.playtime_multi += d; }
            }
            self.cfg.session_start = now;
        } else {
            self.cfg.session_start = 0.0;
        }
    }

    fn playtime_of(&self, i: usize, now: f64) -> f64 {
        let base = if i == 0 { self.cfg.playtime_single } else { self.cfg.playtime_multi };
        if self.cfg.active_profile == Some(i) && self.cfg.session_start > 0.0 {
            base + (now - self.cfg.session_start).max(0.0)
        } else {
            base
        }
    }

    fn ensure_timer(&mut self, profile: usize) {
        if self.cfg.active_profile != Some(profile) {
            self.fold_time();
            self.cfg.active_profile = Some(profile);
            self.cfg.session_start = now_secs();
            self.save_cfg();
        }
    }

    fn open_games(&mut self, profile: usize) {
        self.ensure_timer(profile);
        self.games_profile = profile;
        self.pending_delete = None;
        self.view = View::Games;
    }

    fn toggle_timer(&mut self) {
        let p = self.games_profile;
        if self.cfg.active_profile == Some(p) {
            self.fold_time();
            self.cfg.active_profile = None;
            self.cfg.session_start = 0.0;
            self.library_msg = Some((format!("Отсчёт для «{}» остановлен.", PROFILE_NAMES[p]), Instant::now()));
        } else {
            self.ensure_timer(p);
            self.library_msg = Some((format!("Отсчёт для «{}» запущен.", PROFILE_NAMES[p]), Instant::now()));
        }
        self.save_cfg();
    }

    fn launch_game(&mut self, idx: usize, ctx: &egui::Context) {
        let Some(g) = self.cfg.games.get(idx).cloned() else { return; };
        let Some((_, exec, _)) = read_desktop(&g.desktop) else {
            self.library_msg = Some(("Ярлык больше не читается.".to_string(), Instant::now()));
            return;
        };
        self.ensure_timer(g.profile);
        if g.profile == 0 { self.switch_activity(&self.uuid_singleplayer); } else { self.switch_activity(&self.uuid_multiplayer); }
        self.run_cmd(&format!("{} &", exec));
        self.save_cfg();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn apply_desktop(&mut self, path: String) {
        self.draft.desktop = path.clone();
        if !Path::new(&path).is_file() { return; }
        if let Some((name, _, icon)) = read_desktop(&path) {
            if self.draft.name.trim().is_empty() { self.draft.name = name; }
            self.draft.icon = icon;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let d = path.clone();
        std::thread::spawn(move || { let _ = tx.send(game_weight(&d)); });
        self.size_job = Some((path, rx));
        self.draft.size_known = false;
    }

    fn create_game(&mut self) {
        if self.draft.name.trim().is_empty() {
            self.library_msg = Some(("Впиши название игры.".to_string(), Instant::now()));
            return;
        }
        if !Path::new(&self.draft.desktop).is_file() {
            self.library_msg = Some(("Ярлык не найден: укажи путь к .desktop.".to_string(), Instant::now()));
            return;
        }
        if read_desktop(&self.draft.desktop).is_none() {
            self.library_msg = Some(("В ярлыке нет строки Exec.".to_string(), Instant::now()));
            return;
        }
        self.cfg.games.push(GameEntry {
            name: self.draft.name.trim().to_string(),
                            desktop: self.draft.desktop.clone(),
                            icon: self.draft.icon.clone(),
                            difficulty: self.draft.difficulty.min(4),
                            size_bytes: self.draft.size_bytes,
                            description: self.draft.description.trim().to_string(),
                            created: now_secs(),
                            profile: self.games_profile,
        });
        self.save_cfg();
        self.library_msg = Some(("Игра добавлена.".to_string(), Instant::now()));
        self.view = View::Games;
    }

    fn game_icon_tex(&mut self, ctx: &egui::Context, key: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.game_icons.get(key) { return Some(t.clone()); }
        let p = resolve_icon(key)?;
        let img = image::open(p).ok()?;
        let small = img.thumbnail(96, 96).to_rgba8();
        let size = [small.width() as usize, small.height() as usize];
        let tex = ctx.load_texture(format!("gi{}", key), egui::ColorImage::from_rgba_unmultiplied(size, small.as_raw()), Default::default());
        self.game_icons.insert(key.to_string(), tex.clone());
        Some(tex)
    }

    fn load_bg(&mut self, ctx: &egui::Context) {
        let name = self.cfg.wallpaper.clone();
        if name == self.bg_name && self.bg_tex.is_some() { return; }
        if let Some(p) = self.wallpapers.iter().find(|p| p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default() == name) {
            if let Ok(img) = image::open(p) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let px = rgba.as_raw().clone();
                self.bg_tex = Some(ctx.load_texture("bg", egui::ColorImage::from_rgba_unmultiplied(size, &px), Default::default()));
                self.bg_name = name;
            }
        }
    }

    fn load_logo(&mut self, ctx: &egui::Context) {
        let idx = self.cfg.logo_index;
        if self.logo_loaded_idx == idx as isize && self.logo_tex.is_some() { return; }
        if let Some(Some(p)) = self.logo_paths.get(idx) {
            if let Ok(img) = image::open(p) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let px = rgba.as_raw().clone();
                self.logo_tex = Some(ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied(size, &px), Default::default()));
                self.logo_loaded_idx = idx as isize;
            }
        }
    }

    fn load_thumb(&mut self, ctx: &egui::Context, i: usize) {
        if self.thumbs.get(i).map(|t| t.is_some()).unwrap_or(true) { return; }
        if let Some(p) = self.wallpapers.get(i) {
            if let Ok(img) = image::open(p) {
                let small = img.resize(320, 320, image::imageops::FilterType::Triangle).to_rgba8();
                let size = [small.width() as usize, small.height() as usize];
                let px = small.as_raw().clone();
                self.thumbs[i] = Some(ctx.load_texture(format!("thumb{}", i), egui::ColorImage::from_rgba_unmultiplied(size, &px), Default::default()));
            }
        }
    }

    fn load_logo_thumb(&mut self, ctx: &egui::Context, i: usize) {
        if self.logo_thumbs.get(i).map(|t| t.is_some()).unwrap_or(true) { return; }
        if let Some(Some(p)) = self.logo_paths.get(i) {
            if let Ok(img) = image::open(p) {
                let small = img.resize(200, 200, image::imageops::FilterType::Triangle).to_rgba8();
                let size = [small.width() as usize, small.height() as usize];
                let px = small.as_raw().clone();
                self.logo_thumbs[i] = Some(ctx.load_texture(format!("logothumb{}", i), egui::ColorImage::from_rgba_unmultiplied(size, &px), Default::default()));
            }
        }
    }

    fn run_cmd(&self, cmd: &str) {
        let _ = Command::new("sh").arg("-c").arg(cmd).spawn();
    }

    fn switch_activity(&self, uuid: &str) {
        let c = format!("qdbus6 org.kde.ActivityManager /ActivityManager/Activities SetCurrentActivity {}", uuid);
        self.run_cmd(&c);
    }

    fn rand_u64(&mut self) -> u64 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.rng >> 33
    }

    fn kill_child(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
        }
    }

    fn spawn_track(&mut self) {
        self.kill_child();
        self.pos = 0.0;
        self.dur = 0.0;
        if let Some(p) = self.playlist.get(self.track_idx) {
            let path = p.clone();
            self.child = Command::new("mpv")
            .arg("--really-quiet")
            .arg("--no-video")
            .arg(format!("--input-ipc-server={}", MPV_SOCK))
            .arg(path)
            .spawn()
            .ok();
            self.playing = true;
        }
    }

    fn next_track(&mut self) {
        let len = self.playlist.len();
        if len == 0 { return; }
        if self.cfg.shuffle && len > 1 {
            self.track_idx = (self.rand_u64() as usize) % len;
        } else {
            self.track_idx = (self.track_idx + 1) % len;
        }
        self.spawn_track();
    }

    fn prev_track(&mut self) {
        let len = self.playlist.len();
        if len == 0 { return; }
        self.track_idx = (self.track_idx + len - 1) % len;
        self.spawn_track();
    }

    fn seek(&self, frac: f64) {
        if self.dur > 0.0 {
            mpv_cmd(serde_json::json!({"command": ["seek", frac * self.dur, "absolute"], "request_id": 1}));
        }
    }

    fn poll_ipc(&mut self) {
        if !self.playing || self.last_ipc.elapsed() < Duration::from_millis(400) { return; }
        self.last_ipc = Instant::now();
        if let Some(v) = mpv_cmd(serde_json::json!({"command": ["get_property", "time-pos"], "request_id": 1})) {
            if let Some(d) = v.get("data").and_then(|d| d.as_f64()) { self.pos = d; }
        }
        if let Some(v) = mpv_cmd(serde_json::json!({"command": ["get_property", "duration"], "request_id": 1})) {
            if let Some(d) = v.get("data").and_then(|d| d.as_f64()) { self.dur = d; }
        }
    }

    fn poll_music(&mut self) {
        if let Some(mut c) = self.child.take() {
            match c.try_wait() {
                Ok(None) => { self.child = Some(c); }
                Ok(Some(_)) => {
                    if self.playing {
                        if self.cfg.repeat { self.spawn_track(); } else { self.next_track(); }
                    }
                }
                Err(_) => {}
            }
        }
    }

    fn toggle_player(&mut self) {
        if self.playing {
            self.kill_child();
            self.playing = false;
        } else {
            self.spawn_track();
        }
    }

    fn upload_song(&mut self) {
        let start = format!("{}/MusicMP3", self.base);
        let out = Command::new("kdialog")
        .arg("--getopenfilename")
        .arg(start)
        .arg("*.mp3 *.ogg *.flac *.wav")
        .output();
        if let Ok(o) = out {
            if o.status.success() {
                let src = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if !src.is_empty() {
                    let sp = PathBuf::from(&src);
                    if let Some(fn_) = sp.file_name() {
                        let dest = Path::new(&self.base).join(MUSIC_SUBDIR).join(fn_);
                        let _ = fs::copy(&sp, &dest);
                        self.playlist = scan_files(Path::new(&self.base).join(MUSIC_SUBDIR).as_path(), true);
                    }
                }
            }
        }
    }

    fn icon(&self, ui: &mut egui::Ui, name: &str, size: f32) -> egui::Response {
        match self.icon_tex.get(name) {
            Some(t) => {
                let t = t.clone();
                ui.add(egui::Button::image(egui::Image::new(&t).fit_to_exact_size(egui::vec2(size, size))).frame(false))
            }
            None => ui.button(name),
        }
    }

    fn drag_elem(&mut self, ui: &mut egui::Ui, key: &str) {
        if !self.cfg.edit_mode { return; }
        let r = ui.min_rect();
        let resp = ui.allocate_rect(r.expand(8.0), egui::Sense::drag());
        if resp.dragged() {
            let d = resp.drag_delta();
            let screen = ui.ctx().screen_rect();
            let mut p = match key {
                "logo" => self.cfg.logo_pos,
                "clock" => self.cfg.clock_pos,
                "menu" => self.cfg.menu_pos,
                _ => self.cfg.bar_pos,
            };
            p[0] = (p[0] + d.x / screen.width()).clamp(0.0, 0.95);
            p[1] = (p[1] + d.y / screen.height()).clamp(0.0, 0.95);
            match key {
                "logo" => self.cfg.logo_pos = p,
                "clock" => self.cfg.clock_pos = p,
                "menu" => self.cfg.menu_pos = p,
                _ => self.cfg.bar_pos = p,
            }
            self.save_cfg();
        }
    }

    fn ui_edit_controls(&mut self, ctx: &egui::Context) {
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

    fn ui_clock(&mut self, ctx: &egui::Context) {
        let now = chrono::Local::now();
        use chrono::{Datelike, Timelike};
        let tstr = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
        let dstr = format!("{} {} {} г.", now.day(), MONTHS[now.month0() as usize], now.year());
        let r = ctx.screen_rect();
        let p = self.cfg.clock_pos;
        egui::Area::new(egui::Id::new("clock")).fixed_pos(Pos2::new(p[0] * r.width(), p[1] * r.height())).show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_rgba_unmultiplied(20, 26, 50, 235)).rounding(10.0).show(ui, |ui| {
                ui.set_max_width(250.0);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("");
                        ui.label(RichText::new(&tstr).size(56.0).family(egui::FontFamily::Monospace).color(Color32::WHITE));
                    });
                    ui.label(RichText::new(&dstr).size(26.0).color(Color32::from_gray(200)));
                });
            });
            self.drag_elem(ui, "clock");
        });
    }

    fn ui_menu_list(&mut self, ctx: &egui::Context) {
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

                    let resp = ui.add_sized(
                        [520.0, size + 12.0],
                        egui::Button::new("").frame(false),
                    );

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
                        ui.painter().text(
                            text_pos + Vec2::new(dx, dy),
                                          Align2::CENTER_CENTER,
                                          *label,
                                          font_id.clone(),
                                          outline,
                        );
                    }

                    ui.painter().text(
                        text_pos,
                        Align2::CENTER_CENTER,
                        *label,
                        font_id,
                        fill,
                    );

                    if resp.clicked() && !edit {
                        match i {
                            0 => {
                                self.view = View::Library;
                            }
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
                            4 => {
                                self.view = View::SettingsVisibility;
                            }
                            5 => {
                                self.show_exit = true;
                            }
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

        ctx.request_repaint();
    }

    fn ui_library(&mut self, ctx: &egui::Context) {
        let now = now_secs();
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0);
        let gold = Color32::from_rgb(255, 210, 60);
        let panel_border = Color32::from_rgb(18, 22, 44);
        let light_border = Color32::from_rgb(150, 160, 210);

        let panel_w = (1040.0 * s).min(r.width() * 0.92);
        let panel_h = r.height() * 0.632;
        let panel_top = r.height() * 0.2465;
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            ui.painter().rect_filled(pr, 10.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 235));
            ui.painter().rect_stroke(pr, 10.0 * s, egui::Stroke::new(2.5_f32 * s, panel_border));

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
            let btn_top = pr.bottom() + 25.0 * s;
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

    fn ui_games(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0);
        let gold = Color32::from_rgb(255, 210, 60);
        let panel_border = Color32::from_rgb(18, 22, 44);
        let light_border = Color32::from_rgb(150, 160, 210);
        let profile = self.games_profile;

        let panel_w = (1040.0 * s).min(r.width() * 0.92);
        let panel_h = r.height() * 0.632;
        let panel_top = r.height() * 0.2465;
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));

        let indices: Vec<usize> = self.cfg.games.iter().enumerate()
        .filter(|(_, g)| g.profile == profile).map(|(i, _)| i).collect();
        let games: Vec<GameEntry> = indices.iter().map(|i| self.cfg.games[*i].clone()).collect();
        let icons: Vec<Option<egui::TextureHandle>> = games.iter()
        .map(|g| self.game_icon_tex(ctx, &g.icon)).collect();

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            ui.painter().rect_filled(pr, 10.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 235));
            ui.painter().rect_stroke(pr, 10.0 * s, egui::Stroke::new(2.5_f32 * s, panel_border));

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
                    draw_gamepad(ui, slot);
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
                ui.painter().text(schip.center(), Align2::CENTER_CENTER, &format!("{} · {}", SIZE_NAMES[size_class(g.size_bytes)], fmt_size(g.size_bytes)), FontId::proportional(20.0 * s), Color32::from_rgb(140, 220, 140));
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
            let btn_top = pr.bottom() + 25.0 * s;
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
                self.draft = Draft::default();
                self.size_job = None;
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

    fn ui_game_create(&mut self, ctx: &egui::Context) {
        let r = ctx.screen_rect();
        let s = (r.height() / 1440.0).clamp(0.6, 2.0);
        let gold = Color32::from_rgb(255, 210, 60);
        let panel_border = Color32::from_rgb(18, 22, 44);
        let light_border = Color32::from_rgb(150, 160, 210);
        let field_fill = Color32::from_rgb(70, 82, 140);

        let panel_w = (980.0 * s).min(r.width() * 0.94);
        let panel_h = 380.0 * s;
        let panel_top = r.height() * 0.22;
        let pr = Rect::from_min_size(Pos2::new(r.center().x - panel_w / 2.0, panel_top), Vec2::new(panel_w, panel_h));
        let pad = 16.0 * s;
        let preview_w = 120.0 * s;
        let preview_h = 100.0 * s;
        let left_w = panel_w - pad * 3.0 - preview_w;
        let lx = pr.left() + pad;

        egui::CentralPanel::default().frame(egui::Frame::default().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
            ui.painter().rect_filled(pr, 10.0 * s, Color32::from_rgba_unmultiplied(46, 56, 102, 235));
            ui.painter().rect_stroke(pr, 10.0 * s, egui::Stroke::new(2.5_f32 * s, panel_border));

            let preview = Rect::from_min_size(Pos2::new(pr.right() - pad - preview_w, pr.top() + pad), Vec2::new(preview_w, preview_h));
            draw_preview(ui, preview);

            let font = FontId::proportional(20.0 * s);
            let mut y = pr.top() + pad;

            let icon_r = Rect::from_min_size(Pos2::new(lx, y + 6.0 * s), Vec2::new(32.0 * s, 32.0 * s));
            draw_sign(ui, icon_r);
            let name_r = Rect::from_min_size(Pos2::new(lx + 44.0 * s, y), Vec2::new(left_w - 44.0 * s, 44.0 * s));
            ui.painter().rect_filled(name_r, 4.0 * s, field_fill);
            ui.put(name_r.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.draft.name).hint_text("Имя игры").font(font.clone()).text_color(Color32::WHITE));
            y += 52.0 * s;

            let icon_r2 = Rect::from_min_size(Pos2::new(lx, y + 6.0 * s), Vec2::new(32.0 * s, 32.0 * s));
            draw_sprout(ui, icon_r2);
            let path_w = left_w - 44.0 * s - 100.0 * s;
            let path_r = Rect::from_min_size(Pos2::new(lx + 44.0 * s, y), Vec2::new(path_w, 44.0 * s));
            ui.painter().rect_filled(path_r, 4.0 * s, field_fill);
            let path_resp = ui.put(path_r.shrink(6.0 * s), egui::TextEdit::singleline(&mut self.draft.desktop).hint_text("Путь к ярлыку (.desktop)").font(font.clone()).text_color(Color32::WHITE));
            if path_resp.changed() {
                let p = self.draft.desktop.clone();
                self.apply_desktop(p);
            }
            let browse_r = Rect::from_min_size(Pos2::new(path_r.right() + 10.0 * s, y), Vec2::new(90.0 * s, 44.0 * s));
            let browse_resp = ui.put(browse_r, egui::Button::new(RichText::new("Обзор").size(18.0 * s).color(Color32::WHITE)).fill(Color32::from_rgb(88, 100, 160)).rounding(4.0 * s));
            if browse_resp.clicked() {
                let out = Command::new("kdialog")
                .arg("--getopenfilename")
                .arg(format!("{}/.local/share/applications", self.home))
                .arg("*.desktop|Ярлыки (*.desktop)")
                .output();
                if let Ok(o) = out {
                    if o.status.success() {
                        let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
                        if !p.is_empty() { self.apply_desktop(p); }
                    }
                }
            }
            y += 52.0 * s;

            let chip_w = (panel_w - pad * 2.0 - 16.0 * s) / 3.0;
            let auto_class = size_class(self.draft.size_bytes);
            for i in 0..3usize {
                let cr = Rect::from_min_size(Pos2::new(pr.left() + pad + i as f32 * (chip_w + 8.0 * s), y), Vec2::new(chip_w, 40.0 * s));
                let is_auto = self.draft.size_known && i == auto_class;
                ui.painter().rect_filled(cr, 4.0 * s, if is_auto { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(52, 62, 110) });
                ui.painter().rect_stroke(cr, 4.0 * s, egui::Stroke::new(if is_auto { 3.0_f32 * s } else { 1.5_f32 * s }, if is_auto { gold } else { Color32::from_rgb(28, 32, 64) }));
                let label = if is_auto { format!("{} · {}", SIZE_NAMES[i], fmt_size(self.draft.size_bytes)) } else { SIZE_NAMES[i].to_string() };
                ui.painter().text(cr.center(), Align2::CENTER_CENTER, &label, FontId::proportional(19.0 * s), if is_auto { Color32::from_rgb(140, 220, 140) } else { Color32::from_gray(150) });
            }
            if !self.draft.size_known && !self.draft.desktop.is_empty() {
                ui.painter().text(Pos2::new(pr.right() - pad, y - 6.0 * s), Align2::RIGHT_BOTTOM, "вес считается…", FontId::proportional(15.0 * s), Color32::from_gray(170));
            }
            y += 48.0 * s;

            let dw = (panel_w - pad * 2.0 - 32.0 * s) / 5.0;
            for i in 0..5usize {
                let dr = Rect::from_min_size(Pos2::new(pr.left() + pad + i as f32 * (dw + 8.0 * s), y), Vec2::new(dw, 40.0 * s));
                let resp = ui.interact(dr, egui::Id::new(("diff", i)), egui::Sense::click());
                let sel = self.draft.difficulty == i;
                ui.painter().rect_filled(dr, 4.0 * s, if sel { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(52, 62, 110) });
                ui.painter().rect_stroke(dr, 4.0 * s, egui::Stroke::new(if sel || resp.hovered() { 3.0_f32 * s } else { 1.5_f32 * s }, if sel { gold } else if resp.hovered() { light_border } else { Color32::from_rgb(28, 32, 64) }));
                ui.painter().text(dr.center(), Align2::CENTER_CENTER, DIFF_NAMES[i], FontId::proportional(18.0 * s), DIFF_COLORS[i]);
                if resp.clicked() { self.draft.difficulty = i; }
            }
            y += 48.0 * s;

            let desc_r = Rect::from_min_size(Pos2::new(pr.left() + pad, y), Vec2::new(panel_w - pad * 2.0, 84.0 * s));
            ui.painter().rect_filled(desc_r, 4.0 * s, field_fill);
            ui.put(desc_r.shrink(6.0 * s), egui::TextEdit::multiline(&mut self.draft.description).hint_text("Описание").desired_rows(3).font(font.clone()).text_color(Color32::WHITE));
            y += 92.0 * s;

            let info_r = Rect::from_min_size(Pos2::new(pr.left() + pad, y), Vec2::new(panel_w - pad * 2.0, 56.0 * s));
            ui.painter().rect_filled(info_r, 4.0 * s, Color32::from_rgb(90, 100, 140));
            ui.painter().text(info_r.center(), Align2::CENTER_CENTER, "Укажи имя, ярлык и сложность. Вес игры определится сам по папке игры,\nа иконка возьмётся из ярлыка.", FontId::proportional(16.0 * s), Color32::from_gray(230));

            let btn_h = 70.0 * s;
            let btn_top = pr.bottom() + 25.0 * s;
            let btn_w = (panel_w - 40.0 * s) / 2.0;
            let back_rect = Rect::from_min_size(Pos2::new(pr.left(), btn_top), Vec2::new(btn_w, btn_h));
            let create_rect = Rect::from_min_size(Pos2::new(pr.left() + btn_w + 40.0 * s, btn_top), Vec2::new(btn_w, btn_h));
            let back_resp = ui.interact(back_rect, egui::Id::new("create_back"), egui::Sense::click());
            let create_resp = ui.interact(create_rect, egui::Id::new("create_ok"), egui::Sense::click());
            for (rect, hov, label) in [(back_rect, back_resp.hovered(), "Назад"), (create_rect, create_resp.hovered(), "Создать")] {
                ui.painter().rect_filled(rect, 8.0 * s, if hov { Color32::from_rgb(88, 100, 160) } else { Color32::from_rgb(70, 82, 140) });
                ui.painter().rect_stroke(rect, 8.0 * s, egui::Stroke::new(if hov { 3.5_f32 * s } else { 2.0_f32 * s }, if hov { gold } else { light_border }));
                outlined_text(ui, rect.center(), Align2::CENTER_CENTER, label, 30.0 * s, Color32::WHITE);
            }
            if back_resp.clicked() { self.view = View::Games; }
            if create_resp.clicked() { self.create_game(); }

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

    fn ui_player(&mut self, ctx: &egui::Context, bar_pos: Pos2) {
        let r = ctx.screen_rect();
        let w = 540.0;
        let h = 160.0;
        let y = (bar_pos.y - 12.0 - h).max(10.0);
        let x = bar_pos.x.clamp(10.0, r.max.x - w - 10.0);
        egui::Area::new(egui::Id::new("player")).fixed_pos(Pos2::new(x, y)).show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_rgba_unmultiplied(25, 30, 55, 235)).rounding(12.0).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let name = self.playlist.get(self.track_idx).map(|p| display_name(p)).unwrap_or_else(|| "нет треков".to_string());
                    ui.add_space(6.0);
                    ui.label(RichText::new(&name).size(18.0).family(egui::FontFamily::Monospace).color(Color32::WHITE));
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
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format_t(self.pos)).size(12.0).color(Color32::from_gray(200)));
                        ui.add_space(400.0);
                        ui.label(RichText::new(format_t(self.dur)).size(12.0).color(Color32::from_gray(200)));
                    });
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
        });
    }

    fn ui_bar(&mut self, ctx: &egui::Context) {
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

    fn wallpaper_grid(&mut self, ui: &mut egui::Ui) {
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

    fn logo_grid(&mut self, ui: &mut egui::Ui) {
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

    fn ui_settings_tabs(&mut self, ctx: &egui::Context) {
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
        .fixed_pos(Pos2::new(r.center().x - 180.0, r.max.y - 90.0))
        .show(ctx, |ui| {
            egui::Frame::default().fill(Color32::from_rgb(180, 50, 50)).rounding(14.0).show(ui, |ui| {
                if ui.add_sized([360.0, 70.0], egui::Button::new(RichText::new("Выйти из настроек").size(26.0).color(Color32::WHITE)).frame(false)).clicked() {
                    self.view = View::Menu;
                }
            });
        });
    }

    fn ui_hidden(&mut self, ctx: &egui::Context) {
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

    fn ui_exit(&mut self, ctx: &egui::Context) {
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

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        self.load_bg(ctx);
        self.load_logo(ctx);
        let rect = ctx.screen_rect();
        if let Some(t) = &self.bg_tex {
            let t = t.clone();
            ctx.layer_painter(egui::LayerId::background()).image(
                t.id(),
                                                                 rect,
                                                                 egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                                 Color32::WHITE,
            );
        }
        self.poll_music();
        self.poll_ipc();

        if let Some(job) = self.size_job.take() {
            match job.1.try_recv() {
                Ok(v) => { self.draft.size_bytes = v; self.draft.size_known = true; }
                Err(std::sync::mpsc::TryRecvError::Empty) => self.size_job = Some(job),
                Err(_) => { self.draft.size_known = true; }
            }
        }

        if self.cfg.active_profile.is_some() && self.last_autosave.elapsed() > Duration::from_secs(5) {
            self.fold_time();
            self.save_cfg();
            self.last_autosave = Instant::now();
        }

        if self.hidden {
            self.ui_hidden(ctx);
            ctx.request_repaint_after(Duration::from_millis(300));
            return;
        }

        self.ui_edit_controls(ctx);

        match self.view {
            View::Menu => {
                if self.cfg.show_logo {
                    if let Some(t) = &self.logo_tex {
                        let t = t.clone();
                        let p = self.cfg.logo_pos;
                        egui::Area::new(egui::Id::new("logo")).fixed_pos(Pos2::new(p[0] * rect.width(), p[1] * rect.height())).show(ctx, |ui| {
                            ui.add(egui::Image::new(&t).max_width(520.0));
                            self.drag_elem(ui, "logo");
                        });
                    }
                }
                if self.cfg.clock_on { self.ui_clock(ctx); }
                if self.cfg.show_menu { self.ui_menu_list(ctx); }
                if self.cfg.show_bar { self.ui_bar(ctx); }
            }
            View::Library => { self.ui_library(ctx); }
            View::Games => { self.ui_games(ctx); }
            View::GameCreate => { self.ui_game_create(ctx); }
            View::SettingsVisibility | View::SettingsPosition | View::LogoGallery | View::WallpaperGallery | View::Playlist => {
                self.ui_settings_tabs(ctx);
            }
        }

        if self.show_exit {
            self.ui_exit(ctx);
        }

        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.fold_time();
        self.save_cfg();
    }
}

fn main() -> eframe::Result {
    let lock_path = "/tmp/calamity_launcher.lock";
    if Path::new(lock_path).exists() {
        if let Ok(pid_str) = fs::read_to_string(lock_path) {
            let pid = pid_str.trim().to_string();
            if Path::new(&format!("/proc/{}", pid)).exists() {
                eprintln!("Launcher already running (PID {})", pid);
                return Ok(());
            }
        }
    }
    let _ = fs::write(lock_path, std::process::id().to_string());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
        .with_fullscreen(true)
        .with_decorations(false),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Calamity Launcher",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    );

    let _ = fs::remove_file(lock_path);
    result
}
