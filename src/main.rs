mod app;
mod art;
mod config;
mod desktop;
mod ui;
mod util;

use std::fs;
use std::path::Path;

use app::LauncherApp;
use eframe::egui;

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
        .with_decorations(false)
        .with_window_level(egui::WindowLevel::AlwaysOnBottom),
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
