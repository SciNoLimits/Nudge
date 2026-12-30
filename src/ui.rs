use crate::config::Config;
use crate::engine::{Item, Kind};

type Rgb = (u8, u8, u8);

struct Theme {
    bg: Rgb,
    border: Rgb,
    fg: Rgb,
    sel_bg: Rgb,
    sel_fg: Rgb,
    dim: Rgb,
    match_fg: Rgb,
    scroll_track: Rgb,
    scroll_thumb: Rgb,
}

fn palette(theme: &str) -> Theme {
    match theme {
        "light" => Theme {
            bg: (243, 243, 243),
            border: (200, 200, 200),
            fg: (51, 51, 51),
            sel_bg: (214, 235, 255),
            sel_fg: (0, 0, 0),
            dim: (110, 110, 110),
            match_fg: (0, 102, 191),
            scroll_track: (230, 230, 230),
            scroll_thumb: (166, 166, 166),
        },
        "monokai" => Theme {
            bg: (39, 40, 34),
            border: (85, 85, 75),
            fg: (248, 248, 242),
            sel_bg: (73, 72, 62),
            sel_fg: (255, 255, 255),
            dim: (130, 126, 108),
            match_fg: (102, 217, 239),
            scroll_track: (52, 53, 45),
            scroll_thumb: (117, 113, 94),
        },
        _ => Theme {
            // VS Code Dark Modern
            bg: (37, 37, 38),
            border: (69, 69, 69),
            fg: (204, 204, 204),
            sel_bg: (4, 57, 94),
            sel_fg: (255, 255, 255),
            dim: (133, 133, 133),
            match_fg: (47, 170, 255),
            scroll_track: (48, 48, 50),
            scroll_thumb: (95, 95, 100),
        },
    }
}

fn fg_rgb((r, g, b): Rgb) -> String { format!("\x1b[38;2;{r};{g};{b}m") }
fn bg_rgb((r, g, b): Rgb) -> String { format!("\x1b[48;2;{r};{g};{b}m") }

fn badge(kind: Kind, set: &str) -> (&'static str, Rgb) {
    let (glyph, ascii, color) = match kind {
        Kind::Cmd | Kind::Sub => ("⬡", "$", (177, 128, 215)), // VS Code purple cube
        Kind::Flag => ("◈", "?", (117, 190, 255)),            // VS Code blue icon
        Kind::Short => ("ϟ", "!", (238, 157, 40)),            // Amber
        Kind::File => ("≡", "f", (117, 190, 255)),            // File blue
        Kind::Dir => ("▸", "d", (220, 182, 122)),             // Folder tan
        Kind::Branch => ("⎇", "b", (241, 76, 76)),            // Git red/orange
        Kind::Current => ("★", "*", (204, 167, 0)),           // Gold
        Kind::Target => ("◎", "t", (244, 135, 113)),          // Coral
        Kind::Value => ("●", "v", (78, 201, 176)),            // Teal
        Kind::Var => ("$", "$", (78, 201, 176)),              // Teal
    };
    (if set == "ascii" { ascii } else { glyph }, color)
}

fn fit(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width { return format!("{s}{}", " ".repeat(width - n)) }
    if width == 0 { return String::new() }
    s.chars().take(width.saturating_sub(1)).chain(['…']).collect()
}

fn wrap_text(s: &str, width: usize, max_lines: usize) -> Vec<String> {
    if width == 0 { return vec![] }
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut cur_len = 0;

    for word in s.split_whitespace() {
        let wlen = word.chars().count();
        if cur_len == 0 {
            if wlen > width {
                lines.push(fit(word, width));
            } else {
                cur.push_str(word);
                cur_len = wlen;
            }
        } else if cur_len + 1 + wlen <= width {
            cur.push(' ');
            cur.push_str(word);
            cur_len += 1 + wlen;
        } else {
            lines.push(fit(&cur, width));
            cur.clear();
            if wlen > width {
                lines.push(fit(word, width));
                cur_len = 0;
            } else {
                cur.push_str(word);
                cur_len = wlen;
            }
        }
        if lines.len() >= max_lines { break }
    }
    if !cur.is_empty() && lines.len() < max_lines {
        lines.push(fit(&cur, width));
    }
    if lines.is_empty() {
        lines.push(" ".repeat(width));
    }
    lines
}

/// Text before the name, in columns (1 left border + icon width).
pub fn gutter(cfg: &Config) -> usize { if cfg.icons == "none" { 2 } else { 4 } }

/// Returns the main list panel width and one styled string per line (including top/bottom borders).
pub fn panel(
    items: &[Item],
    hints: &[String],
    sel: usize,
    rows: usize,
    cfg: &Config,
    cols: usize,
) -> (usize, Vec<String>) {
    let t = palette(&cfg.theme);
    let rows = rows.min(items.len()).max(1);
    let top = sel.saturating_sub(rows - 1);

    let label = |i: &Item| -> (usize, String) {
        let skip = if matches!(i.kind, Kind::File | Kind::Dir) {
            i.value.trim_end_matches('/').rfind('/').map_or(0, |p| i.value[..=p].chars().count())
        } else { 0 };
        (skip, i.value.chars().skip(skip).collect::<String>().replace('|', "msg"))
    };

    let longest = items.iter().zip(hints)
        .map(|(i, h)| label(i).1.chars().count() + if h.is_empty() { 0 } else { h.chars().count() + 1 })
        .max()
        .unwrap_or(0);

    let g = gutter(cfg);
    let limit = cfg.width.min(cols.saturating_sub(2)).max(24);
    let width = (longest + g + 3).max(32).min(limit);
    let inner = width - 2;

    let has_scroll = items.len() > rows;
    let thumb_len = if has_scroll { ((rows * rows) / items.len()).max(1) } else { 0 };
    let thumb_start = if has_scroll && items.len() > rows {
        (top * (rows - thumb_len)) / (items.len() - rows)
    } else { 0 };

    let mut out = Vec::with_capacity(rows + 2);
    let border_style = format!("\x1b[0m{}{}", bg_rgb(t.bg), fg_rgb(t.border));

    // Top rounded border
    out.push(format!("{border_style}╭{}╮\x1b[0m", "─".repeat(inner)));

    for (idx, (n, i)) in items.iter().enumerate().skip(top).take(rows).enumerate() {
        let selected = n == sel;
        let row_bg = if selected { t.sel_bg } else { t.bg };
        let row_fg = if selected { t.sel_fg } else { t.fg };

        let mut line = format!("{border_style}│{}{}", bg_rgb(row_bg), fg_rgb(row_fg));

        if cfg.icons != "none" {
            let (glyph, icon_color) = badge(i.kind, &cfg.icons);
            let ic = if selected { t.sel_fg } else { icon_color };
            line += &format!(" {}{} ", fg_rgb(ic), glyph);
            line += &fg_rgb(row_fg);
        } else {
            line.push(' ');
        }

        let (skip, name) = label(i);
        let content_gutter = if cfg.icons == "none" { 1 } else { 3 };
        let room = inner - content_gutter - 1; // 1 col for scrollbar/padding
        let shown = fit(&name, name.chars().count().min(room));

        for (k, c) in shown.chars().enumerate() {
            if i.hits.contains(&(k + skip)) && !selected {
                line += &format!("{}\x1b[1m{c}\x1b[22m{}", fg_rgb(t.match_fg), fg_rgb(row_fg));
            } else {
                line.push(c);
            }
        }

        let used = shown.chars().count();
        let hint_room = room.saturating_sub(used + 1);
        let hint = if !hints[n].is_empty() && hint_room > 0 {
            fit(&hints[n], hints[n].chars().count().min(hint_room))
        } else {
            String::new()
        };

        let mut pad = room - used;
        if !hint.is_empty() {
            let h_fg = if selected { (180, 215, 245) } else { t.dim };
            line += &format!(" {}{hint}{}", fg_rgb(h_fg), fg_rgb(row_fg));
            pad = pad.saturating_sub(hint.chars().count() + 1);
        }

        line.push_str(&" ".repeat(pad));

        if has_scroll {
            let is_thumb = idx >= thumb_start && idx < thumb_start + thumb_len;
            let sc = if is_thumb { t.scroll_thumb } else { t.scroll_track };
            line += &format!("{}┃", fg_rgb(sc));
        } else {
            line.push(' ');
        }

        line += &format!("{border_style}│\x1b[0m");
        out.push(line);
    }

    // Bottom rounded border
    out.push(format!("{border_style}╰{}╯\x1b[0m", "─".repeat(inner)));

    (width, out)
}

/// Builds the VS Code-style side documentation box for the selected item.
pub fn doc_card(item: &Item, max_width: usize, max_rows: usize, cfg: &Config) -> Option<(usize, Vec<String>)> {
    if max_width < 18 || max_rows < 3 { return None }
    let t = palette(&cfg.theme);
    let clean_desc: String = item.desc.chars().filter(|c| !c.is_control()).collect();
    let title = item.value.replace('|', "msg");

    let card_w = max_width.min(46);
    let inner = card_w - 2;
    let text_w = inner.saturating_sub(2);

    let body = if clean_desc.is_empty() {
        "No documentation available.".to_string()
    } else {
        clean_desc
    };

    let body_lines = wrap_text(&body, text_w, max_rows.saturating_sub(3).max(1));
    let border_style = format!("\x1b[0m{}{}", bg_rgb(t.bg), fg_rgb(t.border));
    let mut out = Vec::with_capacity(body_lines.len() + 3);

    // Top border with close hint
    out.push(format!("{border_style}╭{}╮\x1b[0m", "─".repeat(inner)));

    // Header line: command/flag name in bright accent + subtle close glyph
    let header_title = fit(&title, text_w.saturating_sub(2));
    out.push(format!(
        "{border_style}│{}{} \x1b[1m{header_title}\x1b[22m {}× {border_style}│\x1b[0m",
        bg_rgb(t.bg),
        fg_rgb(t.match_fg),
        fg_rgb(t.dim),
    ));

    // Wrapped description lines
    for wline in body_lines {
        out.push(format!(
            "{border_style}│{}{} {wline} {border_style}│\x1b[0m",
            bg_rgb(t.bg),
            fg_rgb(t.fg),
        ));
    }

    // Bottom border
    out.push(format!("{border_style}╰{}╯\x1b[0m", "─".repeat(inner)));

    Some((card_w, out))
}
