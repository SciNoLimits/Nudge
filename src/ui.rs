use crate::config::Config;
use crate::engine::{Item, Kind};

/// bg, fg, selected bg, selected fg, dim, match bg
fn palette(theme: &str) -> [u8; 6] {
    match theme {
        "light" => [254, 236, 26, 231, 244, 250],
        "monokai" => [235, 231, 59, 231, 245, 241],
        _ => [236, 252, 26, 231, 245, 240],
    }
}

fn badge(kind: Kind, set: &str) -> (&'static str, u8) {
    let (glyph, ascii, color) = match kind {
        Kind::Cmd | Kind::Sub => ("$", "$", 97),
        Kind::Flag => ("?", "?", 71),
        Kind::Short => ("ϟ", "!", 208),
        Kind::File => ("≡", "f", 67),
        Kind::Dir => ("▸", "d", 32),
        Kind::Branch => ("⎇", "b", 166),
        Kind::Current => ("★", "*", 178),
        Kind::Target => ("◎", "t", 160),
        Kind::Value => ("●", "v", 66),
        Kind::Var => ("$", "$", 66),
    };
    (if set == "ascii" { ascii } else { glyph }, color)
}

fn fit(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width { return format!("{s}{}", " ".repeat(width - n)) }
    s.chars().take(width.saturating_sub(1)).chain(['…']).collect()
}

/// Text before the name, in columns.
pub fn gutter(cfg: &Config) -> usize { if cfg.icons == "none" { 1 } else { 4 } }

/// Returns the panel width and one styled string per line.
pub fn panel(items: &[Item], hints: &[String], sel: usize, rows: usize, cfg: &Config, cols: usize) -> (usize, Vec<String>) {
    let [bg, fg, sbg, sfg, dim, mbg] = palette(&cfg.theme);
    let style = |f: u8, b: u8| format!("\x1b[0;38;5;{f};48;5;{b}m");
    let rows = rows.min(items.len()).max(1);
    let top = sel.saturating_sub(rows - 1);
    // paths show only their last part, shortcuts show a placeholder
    let label = |i: &Item| -> (usize, String) {
        let skip = if matches!(i.kind, Kind::File | Kind::Dir) {
            i.value.trim_end_matches('/').rfind('/').map_or(0, |p| i.value[..=p].chars().count())
        } else { 0 };
        (skip, i.value.chars().skip(skip).collect::<String>().replace('|', "msg"))
    };
    let longest = items.iter().zip(hints).map(|(i, h)| label(i).1.chars().count() + if h.is_empty() { 0 } else { h.len() + 1 }).max().unwrap_or(0);
    let footer = if cfg.desc { items[sel].desc.chars().count() + 10 } else { 0 };
    let g = gutter(cfg);
    let limit = cfg.width.min(cols.saturating_sub(1)).max(20);
    let width = (longest + g + 2).max(footer).max(32).min(limit);
    let mut out = vec![];
    for (n, i) in items.iter().enumerate().skip(top).take(rows) {
        let (row_bg, text) = if n == sel { (sbg, sfg) } else { (bg, fg) };
        let mut line = style(text, row_bg);
        if cfg.icons != "none" {
            let (glyph, color) = badge(i.kind, &cfg.icons);
            line += &format!("\x1b[1m{} {glyph} {} ", style(231, color), style(text, row_bg));
        } else {
            line.push(' ');
        }
        let (skip, name) = label(i);
        let room = width - g - 1;
        let shown = fit(&name, name.chars().count().min(room));
        for (k, c) in shown.chars().enumerate() {
            if i.hits.contains(&(k + skip)) && n != sel { line += &format!("{}{c}{}", style(fg, mbg), style(text, row_bg)) }
            else { line.push(c) }
        }
        let used = shown.chars().count();
        let hint = fit(&hints[n], hints[n].len().min(room.saturating_sub(used + 1)));
        let mut pad = room - used;
        if !hint.is_empty() {
            line += &format!(" {}{hint}", style(if n == sel { 252 } else { dim }, row_bg));
            pad = pad.saturating_sub(hint.chars().count() + 1);
        }
        line += &format!("{}{}\x1b[0m", style(text, row_bg), " ".repeat(pad + 1));
        out.push(line);
    }
    if cfg.desc {
        let count = format!("{}/{}", sel + 1, items.len());
        out.push(format!("{}{}\x1b[0m", style(mbg, bg), "─".repeat(width)));
        let text: String = items[sel].desc.chars().filter(|c| !c.is_control()).collect();
        out.push(format!("{}\x1b[3m {}{}\x1b[23m {count} \x1b[0m", style(fg, bg), fit(&text, width.saturating_sub(count.len() + 3)), style(dim, bg)));
    }
    (width, out)
}
