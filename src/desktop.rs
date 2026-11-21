use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn read_desktop(path: &str) -> Option<(String, String, String)> {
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

pub(crate) fn resolve_icon(icon: &str) -> Option<PathBuf> {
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

pub(crate) fn game_weight(desktop: &str) -> u64 {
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
