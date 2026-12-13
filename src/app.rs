use eframe::egui;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config::{Config, Draft, GameEntry, PROFILE_NAMES};
use crate::desktop::{game_weight, read_desktop};
use crate::util::now_secs;

const MUSIC_SUBDIR: &str = "MusicOgg";
const MPV_SOCK: &str = "/tmp/calamity_mpv.sock";

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum View { Menu, Library, Games, GameCreate, Workshop, SettingsHub, Tools, WsWallpapers, WsLogos, WsMusic, WsGames, WsDiag, WsBackups, WsLogs, SettingsVisibility, SettingsPosition, Playlist }

pub(crate) struct LauncherApp {
    pub(crate) view: View,
    pub(crate) hidden: bool,
    pub(crate) show_exit: bool,
    pub(crate) player_open: bool,
    pub(crate) home: String,
    pub(crate) base: String,
    pub(crate) cfg: Config,
    pub(crate) backup_cfg: Option<Config>,
    pub(crate) wallpapers: Vec<PathBuf>,
    pub(crate) playlist: Vec<PathBuf>,
    pub(crate) logo_paths: Vec<Option<PathBuf>>,
    pub(crate) icon_tex: HashMap<String, egui::TextureHandle>,
    pub(crate) logo_tex: Option<egui::TextureHandle>,
    pub(crate) logo_loaded_idx: isize,
    pub(crate) logo_thumbs: Vec<Option<egui::TextureHandle>>,
    pub(crate) bg_tex: Option<egui::TextureHandle>,
    pub(crate) bg_name: String,
    pub(crate) thumbs: Vec<Option<egui::TextureHandle>>,
    pub(crate) track_idx: usize,
    pub(crate) playing: bool,
    pub(crate) child: Option<std::process::Child>,
    pub(crate) rng: u64,
    pub(crate) pos: f64,
    pub(crate) dur: f64,
    pub(crate) last_ipc: Instant,
    pub(crate) uuid_multiplayer: String,
    pub(crate) uuid_singleplayer: String,
    pub(crate) uuid_multitasking: String,
    pub(crate) uuid_workshop: String,
    pub(crate) hover_index: Option<usize>,
    pub(crate) last_autosave: Instant,
    pub(crate) library_msg: Option<(String, Instant)>,
    pub(crate) reset_confirm: Option<Instant>,
    pub(crate) games_profile: usize,
    pub(crate) draft: Draft,
    pub(crate) size_job: Option<(String, std::sync::mpsc::Receiver<u64>)>,
    pub(crate) game_icons: HashMap<String, egui::TextureHandle>,
    pub(crate) pending_delete: Option<usize>,
    pub(crate) desktop_list: Vec<(String, String)>,
    pub(crate) show_picker: bool,
    pub(crate) ws_pending: Option<String>,
    pub(crate) ws_picker: Option<usize>,
    pub(crate) diag: Vec<(String, bool, String)>,
    pub(crate) backups: Vec<(String, String, u64)>,
    pub(crate) logs: Vec<String>,
    pub(crate) mp3_list: Vec<(String, String)>,
    pub(crate) zoom_msg: Option<(String, Instant)>,
    pub(crate) ide_name: String,
    pub(crate) ide_exec: String,
    pub(crate) tool_name: String,
    pub(crate) tool_exec: String,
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

impl LauncherApp {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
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
            desktop_list: Vec::new(),
            show_picker: false,
            ws_pending: None,
            ws_picker: None,
            diag: Vec::new(),
            backups: Vec::new(),
            logs: Vec::new(),
            mp3_list: Vec::new(),
            zoom_msg: None,
            ide_name: String::new(),
            ide_exec: String::new(),
            tool_name: String::new(),
            tool_exec: String::new(),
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

    pub(crate) fn save_cfg(&self) {
        let dir = format!("{}/.config/calamity_launcher", self.home);
        let _ = fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(&self.cfg) {
            let _ = fs::write(format!("{}/config.json", dir), s);
        }
    }

    pub(crate) fn fold_time(&mut self) {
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

    pub(crate) fn playtime_of(&self, i: usize, now: f64) -> f64 {
        let base = if i == 0 { self.cfg.playtime_single } else { self.cfg.playtime_multi };
        if self.cfg.active_profile == Some(i) && self.cfg.session_start > 0.0 {
            base + (now - self.cfg.session_start).max(0.0)
        } else {
            base
        }
    }

    pub(crate) fn ensure_timer(&mut self, profile: usize) {
        if self.cfg.active_profile != Some(profile) {
            self.fold_time();
            self.cfg.active_profile = Some(profile);
            self.cfg.session_start = now_secs();
            self.save_cfg();
        }
    }

    pub(crate) fn open_games(&mut self, profile: usize) {
        self.ensure_timer(profile);
        self.games_profile = profile;
        self.pending_delete = None;
        self.view = View::Games;
    }

    pub(crate) fn toggle_timer(&mut self) {
        let p = self.games_profile;
        if self.cfg.active_profile == Some(p) {
            self.fold_time();
            self.cfg.active_profile = None;
            self.cfg.session_start = 0.0;
            self.library_msg = Some((format!("Отсчёт для «{}» остановлен.", PROFILE_NAMES[p]), Instant::now()));
            self.log_event("Отсчёт времени остановлен.");
        } else {
            self.ensure_timer(p);
            self.library_msg = Some((format!("Отсчёт для «{}» запущен.", PROFILE_NAMES[p]), Instant::now()));
            self.log_event("Отсчёт времени запущен.");
        }
        self.save_cfg();
    }

    pub(crate) fn launch_game(&mut self, idx: usize, ctx: &egui::Context) {
        let Some(g) = self.cfg.games.get(idx).cloned() else { return; };
        let Some((_, exec, _)) = read_desktop(&g.desktop) else {
            self.library_msg = Some(("Ярлык больше не читается.".to_string(), Instant::now()));
            return;
        };
        self.ensure_timer(g.profile);
        if g.profile == 0 { self.switch_activity(&self.uuid_singleplayer); } else { self.switch_activity(&self.uuid_multiplayer); }
        self.run_cmd(&format!("{} &", exec));
        self.log_event(&format!("Запуск игры: {}", g.name));
        self.save_cfg();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    pub(crate) fn apply_desktop(&mut self, path: String) {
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

    pub(crate) fn create_game(&mut self) {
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
        self.log_event("Игра добавлена в библиотеку.");
        self.view = View::Games;
    }

    pub(crate) fn game_icon_tex(&mut self, ctx: &egui::Context, key: &str, desktop: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.game_icons.get(key) { return Some(t.clone()); }
        let p = crate::desktop::resolve_icon_full(key, desktop)?;
        let img = image::open(&p).ok()?;
        let small = img.thumbnail(96, 96).to_rgba8();
        let size = [small.width() as usize, small.height() as usize];
        let tex = ctx.load_texture(format!("gi{}", key), egui::ColorImage::from_rgba_unmultiplied(size, small.as_raw()), Default::default());
        self.game_icons.insert(key.to_string(), tex.clone());
        Some(tex)
    }

    pub(crate) fn load_bg(&mut self, ctx: &egui::Context) {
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

    pub(crate) fn load_logo(&mut self, ctx: &egui::Context) {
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

    pub(crate) fn load_thumb(&mut self, ctx: &egui::Context, i: usize) {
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

    pub(crate) fn load_logo_thumb(&mut self, ctx: &egui::Context, i: usize) {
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

    pub(crate) fn run_cmd(&self, cmd: &str) {
        let _ = Command::new("sh").arg("-c").arg(cmd).spawn();
    }

    pub(crate) fn switch_activity(&self, uuid: &str) {
        let c = format!("qdbus6 org.kde.ActivityManager /ActivityManager/Activities SetCurrentActivity {}", uuid);
        self.run_cmd(&c);
    }

    pub(crate) fn rand_u64(&mut self) -> u64 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.rng >> 33
    }

    pub(crate) fn kill_child(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
        }
    }

    pub(crate) fn spawn_track(&mut self) {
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

    pub(crate) fn next_track(&mut self) {
        let len = self.playlist.len();
        if len == 0 { return; }
        if self.cfg.shuffle && len > 1 {
            self.track_idx = (self.rand_u64() as usize) % len;
        } else {
            self.track_idx = (self.track_idx + 1) % len;
        }
        self.spawn_track();
    }

    pub(crate) fn prev_track(&mut self) {
        let len = self.playlist.len();
        if len == 0 { return; }
        self.track_idx = (self.track_idx + len - 1) % len;
        self.spawn_track();
    }

    pub(crate) fn seek(&self, frac: f64) {
        if self.dur > 0.0 {
            mpv_cmd(serde_json::json!({"command": ["seek", frac * self.dur, "absolute"], "request_id": 1}));
        }
    }

    pub(crate) fn poll_ipc(&mut self) {
        if !self.playing || self.last_ipc.elapsed() < Duration::from_millis(400) { return; }
        self.last_ipc = Instant::now();
        if let Some(v) = mpv_cmd(serde_json::json!({"command": ["get_property", "time-pos"], "request_id": 1})) {
            if let Some(d) = v.get("data").and_then(|d| d.as_f64()) { self.pos = d; }
        }
        if let Some(v) = mpv_cmd(serde_json::json!({"command": ["get_property", "duration"], "request_id": 1})) {
            if let Some(d) = v.get("data").and_then(|d| d.as_f64()) { self.dur = d; }
        }
    }

    pub(crate) fn poll_music(&mut self) {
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

    pub(crate) fn toggle_player(&mut self) {
        if self.playing {
            self.kill_child();
            self.playing = false;
        } else {
            self.spawn_track();
        }
    }

    pub(crate) fn upload_song(&mut self) {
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

    pub(crate) fn icon(&self, ui: &mut egui::Ui, name: &str, size: f32) -> egui::Response {
        match self.icon_tex.get(name) {
            Some(t) => {
                let t = t.clone();
                ui.add(egui::Button::image(egui::Image::new(&t).fit_to_exact_size(egui::vec2(size, size))).frame(false))
            }
            None => ui.button(name),
        }
    }

    pub(crate) fn drag_elem(&mut self, ui: &mut egui::Ui, key: &str) {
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
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        let (ctrl, dy) = ctx.input(|i| (i.modifiers.ctrl || i.modifiers.mac_cmd, i.smooth_scroll_delta.y));
        if ctrl && dy.abs() > 0.5 {
            let step = if dy > 0.0 { 1.1 } else { 1.0 / 1.1 };
            self.cfg.zoom = (self.cfg.zoom * step).clamp(0.5, 1.5);
            self.save_cfg();
            self.zoom_msg = Some((format!("Масштаб: {}%", (self.cfg.zoom * 100.0).round() as i32), Instant::now()));
            ctx.input_mut(|i| { i.smooth_scroll_delta = egui::Vec2::ZERO; });
        }
        ctx.set_zoom_factor(self.cfg.zoom);
        self.load_bg(ctx);
        self.load_logo(ctx);
        let rect = ctx.screen_rect();
        if let Some(t) = &self.bg_tex {
            let t = t.clone();
            ctx.layer_painter(egui::LayerId::background()).image(
                t.id(),
                                                                 rect,
                                                                 egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                                 egui::Color32::WHITE,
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
                        egui::Area::new(egui::Id::new("logo")).fixed_pos(egui::Pos2::new(p[0] * rect.width(), p[1] * rect.height())).show(ctx, |ui| {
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
            View::Workshop => { self.ui_workshop(ctx); }
            View::WsWallpapers => { self.ui_ws_wallpapers(ctx); }
            View::WsLogos => { self.ui_ws_logos(ctx); }
            View::WsMusic => { self.ui_ws_music(ctx); }
            View::WsGames => { self.ui_ws_games(ctx); }
            View::WsDiag => { self.ui_ws_diag(ctx); }
            View::WsBackups => { self.ui_ws_backups(ctx); }
            View::WsLogs => { self.ui_ws_logs(ctx); }
            View::Tools => { self.ui_tools(ctx); }
            View::SettingsHub => { self.ui_settings_hub(ctx); }
            View::SettingsVisibility => { self.ui_set_visibility(ctx); }
            View::SettingsPosition => { self.ui_set_position(ctx); }
            View::Playlist => { self.ui_playlist(ctx); }
        }

        if self.show_exit {
            self.ui_exit(ctx);
        }

        if let Some((m, t0)) = &self.zoom_msg {
            if t0.elapsed() < Duration::from_millis(1200) {
                let rr = ctx.screen_rect();
                ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("zoom_toast"))).text(
                    egui::Pos2::new(rr.center().x, rr.bottom() - 30.0),
                                                                                                                 egui::Align2::CENTER_CENTER,
                                                                                                                 m,
                                                                                                                 egui::FontId::proportional(22.0),
                                                                                                                 egui::Color32::from_rgb(255, 220, 120),
                );
            }
        }

        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.fold_time();
        self.save_cfg();
    }
}
