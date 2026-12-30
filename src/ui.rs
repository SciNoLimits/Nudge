use crate::config::Config;
use crate::engine::{Item, Kind};

#[derive(Clone, Copy, PartialEq)]
pub enum Style { Border, Text, Dim, Hit, Sel, SelDim, SelHit }
pub type Line = Vec<(Style, String)>;

/// 256-colour values: bg, fg, selected bg, selected fg, dim, match, border.
pub fn palette(theme: &str) -> Option<[u8; 7]> {
    match theme {
        "dark" => Some([235, 252, 24, 231, 244, 75, 240]),
        "light" => Some([255, 236, 26, 231, 243, 25, 249]),
        "monokai" => Some([236, 231, 59, 231, 245, 148, 241]),
        _ => None,
    }
}

pub fn ansi(line: &Line, theme: &str) -> String {
    let p = palette(theme);
    let mut out = String::new();
    for (style, text) in line {
        let code = match p {
            None => match style { Style::Sel | Style::SelDim => "7".into(), Style::SelHit => "7;1".into(), Style::Hit => "1".into(), _ => "0".into() },
            Some([bg, fg, sbg, sfg, dim, hit, border]) => {
                let (f, b, bold) = match style {
                    Style::Border => (border, bg, false),
                    Style::Text => (fg, bg, false),
                    Style::Dim => (dim, bg, false),
                    Style::Hit => (hit, bg, true),
                    Style::Sel => (sfg, sbg, false),
                    Style::SelDim => (fg.max(250), sbg, false),
                    Style::SelHit => (sfg, sbg, true),
                };
                format!("{}38;5;{f};48;5;{b}", if bold { "1;" } else { "" })
            }
        };
        out.push_str(&format!("\x1b[0;{code}m{text}"));
    }
    out + "\x1b[0m"
}

fn icon(kind: Kind, set: &str) -> &'static str {
    let (u, a) = match kind {
        Kind::Cmd => ("❯", ">"), Kind::Sub => ("◆", "*"), Kind::Flag => ("⚑", "-"), Kind::File => ("≡", "f"),
        Kind::Dir => ("▸", "d"), Kind::Value => ("●", "v"), Kind::Var => ("$", "$"),
    };
    match set { "none" => "", "ascii" => a, _ => u }
}

fn fit(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width { return format!("{s}{}", " ".repeat(width - n)) }
    s.chars().take(width.saturating_sub(1)).chain(['…']).collect()
}

/// Lays out the suggestion box. Returns its lines and the index of the selected one.
pub fn popup(items: &[Item], sel: usize, cfg: &Config, cols: usize) -> (Vec<Line>, usize) {
    let rows = cfg.rows.min(items.len());
    let top = sel.saturating_sub(rows.saturating_sub(1));
    // paths show only their last part
    let cut = |i: &Item| -> usize {
        if !matches!(i.kind, Kind::File | Kind::Dir) { return 0 }
        i.value.trim_end_matches('/').rfind('/').map_or(0, |p| i.value[..=p].chars().count())
    };
    let width = cfg.width.min(cols.saturating_sub(2)).max(24);
    let name_w = items.iter().map(|i| i.value.chars().count() - cut(i)).max().unwrap_or(0).clamp(10, width - 8);
    let longest = items.iter().map(|i| i.desc.chars().count()).max().unwrap_or(0);
    let desc_w = if cfg.desc { longest.min(width.saturating_sub(name_w + 9)) } else { 0 };
    let icon_w = if cfg.icons == "none" { 0 } else { 2 };
    let inner = 1 + icon_w + name_w + if desc_w > 0 { desc_w + 2 } else { 0 } + 1;
    let mut out: Vec<Line> = vec![];
    if cfg.border { out.push(vec![(Style::Border, format!("╭{}╮", "─".repeat(inner)))]) }
    let first = out.len();
    let thumb = if items.len() > rows { sel * rows / items.len() } else { usize::MAX };
    for (row, i) in items.iter().enumerate().skip(top).take(rows) {
        let on = row == sel;
        let (text, dim, hit) = if on { (Style::Sel, Style::SelDim, Style::SelHit) } else { (Style::Text, Style::Dim, Style::Hit) };
        let mut line: Line = vec![];
        if cfg.border { line.push((Style::Border, "│".into())) }
        let ic = icon(i.kind, &cfg.icons);
        line.push((dim, if ic.is_empty() { " ".into() } else { format!(" {ic} ") }));
        let skip = cut(i);
        let name: String = i.value.chars().skip(skip).collect();
        for (n, c) in fit(&name, name_w).chars().enumerate() {
            let style = if i.hits.contains(&(n + skip)) { hit } else { text };
            match line.last_mut() {
                Some(last) if last.0 == style => last.1.push(c),
                _ => line.push((style, c.to_string())),
            }
        }
        if desc_w > 0 {
            let d: String = i.desc.chars().filter(|c| !c.is_control()).collect();
            line.push((dim, format!("  {}", fit(&d, desc_w))));
        }
        line.push((text, " ".into()));
        if cfg.border { line.push((Style::Border, if row - top == thumb { "┃" } else { "│" }.into())) }
        out.push(line);
    }
    if cfg.border {
        let count = format!(" {}/{} ", sel + 1, items.len());
        let pad = inner.saturating_sub(count.len() + 1);
        out.push(vec![(Style::Border, format!("╰{}{count}─╯", "─".repeat(pad)))]);
    }
    (out, first + sel - top)
}
