use eframe::egui::Color32;

pub(crate) const PROFILE_NAMES: [&str; 2] = ["Синглплеер", "Мультиплеер"];
pub(crate) const DIFF_NAMES: [&str; 5] = ["Пацифизм", "Путешествие", "Классика", "Эксперт", "Мастер"];
pub(crate) const DIFF_COLORS: [Color32; 5] = [
    Color32::from_rgb(90, 220, 180),
    Color32::from_rgb(230, 90, 200),
    Color32::from_rgb(230, 230, 230),
    Color32::from_rgb(240, 160, 60),
    Color32::from_rgb(230, 60, 60),
];
pub(crate) const SIZE_NAMES: [&str; 3] = ["Маленький", "Средний", "Большой"];
pub(crate) const MONTHS: [&str; 12] = ["января","февраля","марта","апреля","мая","июня","июля","августа","сентября","октября","ноября","декабря"];

fn d_true() -> bool { true }
fn d_zoom() -> f32 { 1.0 }
fn d_logo_pos() -> [f32; 2] { [0.05, 0.15] }
fn d_clock_pos() -> [f32; 2] { [0.5, 0.1] }
fn d_menu_pos() -> [f32; 2] { [0.07, 0.25] }
fn d_bar_pos() -> [f32; 2] { [0.015, 0.92] }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct GameEntry {
    pub(crate) name: String,
    pub(crate) desktop: String,
    #[serde(default)] pub(crate) icon: String,
    #[serde(default)] pub(crate) difficulty: usize,
    #[serde(default)] pub(crate) size_bytes: u64,
    #[serde(default)] pub(crate) description: String,
    #[serde(default)] pub(crate) created: f64,
    #[serde(default)] pub(crate) profile: usize,
}

#[derive(Clone)]
pub(crate) struct Draft {
    pub(crate) name: String,
    pub(crate) desktop: String,
    pub(crate) icon: String,
    pub(crate) difficulty: usize,
    pub(crate) description: String,
    pub(crate) size_bytes: u64,
    pub(crate) size_known: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Self { name: String::new(), desktop: String::new(), icon: String::new(), difficulty: 2, description: String::new(), size_bytes: 0, size_known: false }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Config {
    #[serde(default)] pub(crate) logo_index: usize,
    #[serde(default)] pub(crate) wallpaper: String,
    #[serde(default)] pub(crate) shuffle: bool,
    #[serde(default)] pub(crate) repeat: bool,
    #[serde(default = "d_true")] pub(crate) clock_on: bool,
    #[serde(default = "d_true")] pub(crate) show_logo: bool,
    #[serde(default = "d_true")] pub(crate) show_menu: bool,
    #[serde(default = "d_true")] pub(crate) show_bar: bool,
    #[serde(default = "d_true")] pub(crate) b_gallery: bool,
    #[serde(default = "d_true")] pub(crate) b_logo: bool,
    #[serde(default = "d_true")] pub(crate) b_music: bool,
    #[serde(default = "d_true")] pub(crate) b_playlist: bool,
    #[serde(default = "d_true")] pub(crate) b_hide: bool,
    #[serde(default)] pub(crate) edit_mode: bool,
    #[serde(default = "d_logo_pos")] pub(crate) logo_pos: [f32; 2],
    #[serde(default = "d_clock_pos")] pub(crate) clock_pos: [f32; 2],
    #[serde(default = "d_menu_pos")] pub(crate) menu_pos: [f32; 2],
    #[serde(default = "d_bar_pos")] pub(crate) bar_pos: [f32; 2],
    #[serde(default)] pub(crate) playtime_single: f64,
    #[serde(default)] pub(crate) playtime_multi: f64,
    #[serde(default)] pub(crate) active_profile: Option<usize>,
    #[serde(default)] pub(crate) session_start: f64,
    #[serde(default = "d_zoom")] pub(crate) zoom: f32,
    #[serde(default)] pub(crate) games: Vec<GameEntry>,
    #[serde(default)] pub(crate) ides: Vec<IdeEntry>,
    #[serde(default)] pub(crate) ide_choice: Option<usize>,
    #[serde(default)] pub(crate) tools: Vec<IdeEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            logo_index: 0, wallpaper: String::new(), shuffle: false, repeat: false,
            clock_on: true, show_logo: true, show_menu: true, show_bar: true,
            b_gallery: true, b_logo: true, b_music: true, b_playlist: true, b_hide: true,
            edit_mode: false,
            logo_pos: d_logo_pos(), clock_pos: d_clock_pos(), menu_pos: d_menu_pos(), bar_pos: d_bar_pos(),
            playtime_single: 0.0, playtime_multi: 0.0, active_profile: None, session_start: 0.0, zoom: 1.0,
            games: Vec::new(),
            ides: Vec::new(),
            ide_choice: None,
            tools: Vec::new(),
        }
    }
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct IdeEntry {
    pub(crate) name: String,
    pub(crate) exec: String,
}
