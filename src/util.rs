use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) fn now_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub(crate) fn fmt_playtime(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

pub(crate) fn fmt_size(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 { format!("{:.1} ГБ", b as f64 / 1073741824.0) }
    else if b >= 1024 * 1024 { format!("{:.0} МБ", b as f64 / 1048576.0) }
    else { format!("{} КБ", b / 1024) }
}

pub(crate) fn size_class(b: u64) -> usize {
    if b < 1024 * 1024 * 1024 { 0 } else if b < 10 * 1024 * 1024 * 1024 { 1 } else { 2 }
}

pub(crate) fn fmt_date(ts: f64) -> String {
    let st = UNIX_EPOCH + Duration::from_secs_f64(ts.max(0.0));
    chrono::DateTime::<chrono::Local>::from(st).format("%d.%m.%Y").to_string()
}

pub(crate) fn format_t(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

pub(crate) fn display_name(p: &std::path::Path) -> String {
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
