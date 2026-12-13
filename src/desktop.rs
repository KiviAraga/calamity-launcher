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

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

pub(crate) fn raster_svg(svg: &Path) -> Option<PathBuf> {
    let out = std::env::temp_dir().join(format!("calamity_icon_{}.png", fnv(&svg.to_string_lossy())));
    if out.is_file() { return Some(out); }
    let o = out.to_string_lossy().to_string();
    let s = svg.to_string_lossy().to_string();
    let attempts: [(&str, Vec<String>); 4] = [
        ("rsvg-convert", vec!["-w".into(), "128".into(), "-h".into(), "128".into(), "-o".into(), o.clone(), s.clone()]),
        ("magick", vec![s.clone(), "-resize".into(), "128x128".into(), o.clone()]),
        ("convert", vec!["-background".into(), "none".into(), "-resize".into(), "128x128".into(), s.clone(), o.clone()]),
        ("inkscape", vec!["-w".into(), "128".into(), "-h".into(), "-o".into(), o.clone(), s.clone()]),
    ];
    for (bin, args) in attempts {
        if Command::new(bin).args(&args).output().map(|o| o.status.success()).unwrap_or(false) && out.is_file() {
            return Some(out);
        }
    }
    None
}

fn loadable(p: &Path) -> Option<PathBuf> {
    if p.extension().map(|e| e == "svg").unwrap_or(false) {
        raster_svg(p)
    } else {
        Some(p.to_path_buf())
    }
}

pub(crate) fn resolve_icon_full(icon: &str, desktop: &str) -> Option<PathBuf> {
    let icon = icon.trim();
    if icon.is_empty() { return None; }
    let p = Path::new(icon);
    if p.is_file() { return loadable(p); }
    let dpar = Path::new(desktop).parent().map(|x| x.to_path_buf()).unwrap_or_default();
    let rel = dpar.join(icon);
    if rel.is_file() { return loadable(&rel); }
    let stem = icon.trim_end_matches(".png").trim_end_matches(".svg").trim_end_matches(".xpm");
    let home = std::env::var("HOME").unwrap_or_default();
    let mut svg_found: Option<PathBuf> = None;

    let direct = [
        "/usr/share/pixmaps".to_string(),
        format!("{}/.local/share/pixmaps", home),
            "/var/lib/flatpak/exports/share/pixmaps".to_string(),
    ];
    for d in direct {
        for ext in ["png", "xpm"] {
            let c = Path::new(&d).join(format!("{}.{}", stem, ext));
            if c.is_file() { return Some(c); }
        }
        let c = Path::new(&d).join(format!("{}.svg", stem));
        if c.is_file() && svg_found.is_none() { svg_found = Some(c); }
    }
    for ext in ["png", "xpm"] {
        let c = dpar.join(format!("{}.{}", stem, ext));
        if c.is_file() { return Some(c); }
    }

    let bases = [
        "/usr/share/icons".to_string(),
        format!("{}/.local/share/icons", home),
            format!("{}/.icons", home),
                "/var/lib/flatpak/exports/share/icons".to_string(),
                format!("{}/.local/share/flatpak/exports/share/icons", home),
    ];
    let sizes = ["scalable", "512x512", "256x256", "128x128", "96x96", "64x64", "48x48", "32x32", "24x24", "16x16"];
    for base in bases {
        let themes: Vec<PathBuf> = fs::read_dir(&base)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
        for theme in themes {
            for size in sizes {
                for ext in ["png", "xpm"] {
                    let c = theme.join(size).join("apps").join(format!("{}.{}", stem, ext));
                    if c.is_file() { return Some(c); }
                }
                let c = theme.join(size).join("apps").join(format!("{}.svg", stem));
                if c.is_file() && svg_found.is_none() { svg_found = Some(c); }
            }
            for ext in ["png", "xpm"] {
                let c = theme.join(format!("{}.{}", stem, ext));
                if c.is_file() { return Some(c); }
            }
        }
    }
    if let Some(svg) = svg_found { return raster_svg(&svg); }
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
