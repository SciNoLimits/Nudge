use crate::config::Config;
use crate::engine::{Item, Kind};

type Rgb = (u8, u8, u8);

struct Theme {
    bg: Option<Rgb>,
    border: Rgb,
    fg: Rgb,
    sel_bg: Option<Rgb>,
    sel_fg: Rgb,
    sel_hint: Rgb,
    dim: Rgb,
    match_fg: Rgb,
    scroll_track: Rgb,
    scroll_thumb: Rgb,
}

fn fg_rgb((r, g, b): Rgb) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

fn bg_opt(c: Option<Rgb>) -> String {
    match c {
        Some((r, g, b)) => format!("\x1b[48;2;{r};{g};{b}m"),
        None => "\x1b[49m".to_string(),
    }
}

fn palette(name: &str) -> Theme {
    match name {
        "light" => Theme {
            bg: Some((243, 243, 243)),
            border: (180, 184, 190),
            fg: (36, 39, 44),
            sel_bg: Some((0, 122, 255)),
            sel_fg: (255, 255, 255),
            sel_hint: (224, 240, 255),
            dim: (110, 114, 120),
            match_fg: (0, 102, 204),
            scroll_track: (226, 228, 232),
            scroll_thumb: (150, 155, 162),
        },
        "monokai" => Theme {
            bg: Some((39, 40, 34)),
            border: (95, 96, 86),
            fg: (248, 248, 242),
            sel_bg: Some((102, 217, 239)),
            sel_fg: (20, 22, 24),
            sel_hint: (39, 40, 34),
            dim: (145, 142, 124),
            match_fg: (166, 226, 46),
            scroll_track: (52, 53, 45),
            scroll_thumb: (125, 122, 104),
        },
        "transparent" => Theme {
            bg: None,
            border: (68, 68, 74),
            fg: (242, 242, 247),
            sel_bg: Some((10, 132, 255)),
            sel_fg: (255, 255, 255),
            sel_hint: (215, 235, 255),
            dim: (142, 142, 147),
            match_fg: (100, 210, 255),
            scroll_track: (38, 38, 42),
            scroll_thumb: (135, 140, 150),
        },
        _ => Theme {
            bg: Some((28, 28, 30)),
            border: (72, 72, 78),
            fg: (242, 242, 247),
            sel_bg: Some((10, 132, 255)),
            sel_fg: (255, 255, 255),
            sel_hint: (215, 235, 255),
            dim: (142, 142, 147),
            match_fg: (100, 210, 255),
            scroll_track: (44, 44, 46),
            scroll_thumb: (124, 124, 132),
        },
    }
}

fn badge(kind: Kind, set: &str) -> (&'static str, Rgb) {
    let (nerd, unicode, ascii, color) = match kind {
        Kind::Cmd => ("\u{ea8c}", "⬡", "$", (177, 128, 215)),
        Kind::Sub => ("\u{ea8c}", "⬡", "$", (177, 128, 215)),
        Kind::Flag => ("\u{f024}", "◈", "?", (117, 190, 255)),
        Kind::Short => ("\u{eb66}", "ϟ", "!", (238, 157, 40)),
        Kind::File => ("\u{ea7b}", "≡", "f", (117, 190, 255)),
        Kind::Dir => ("\u{ea83}", "▸", "d", (220, 182, 122)),
        Kind::Branch => ("\u{e725}", "⎇", "b", (241, 76, 76)),
        Kind::Current => ("\u{f005}", "★", "*", (204, 167, 0)),
        Kind::Target => ("\u{f04fe}", "◎", "t", (244, 135, 113)),
        Kind::Value => ("\u{ea71}", "●", "v", (78, 201, 176)),
        Kind::Var => ("\u{ea88}", "$", "$", (78, 201, 176)),
    };
    let icon = match set {
        "nerd" => nerd,
        "ascii" => ascii,
        _ => unicode,
    };
    (icon, color)
}

fn fit(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width {
        return format!("{s}{}", " ".repeat(width - n));
    }
    if width == 0 {
        return String::new();
    }
    s.chars()
        .take(width.saturating_sub(1))
        .chain(['…'])
        .collect()
}

fn wrap_text(s: &str, width: usize, max_lines: usize) -> Vec<String> {
    if width == 0 || max_lines == 0 {
        return vec![];
    }
    let mut lines = Vec::new();

    for paragraph in s.lines() {
        if lines.len() >= max_lines {
            break;
        }
        let trimmed = paragraph.trim();
        if trimmed.is_empty() {
            if !lines.is_empty() {
                lines.push(" ".repeat(width));
            }
            continue;
        }

        let mut cur = String::new();
        let mut cur_len = 0;

        for word in trimmed.split_whitespace() {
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
            if lines.len() >= max_lines {
                break;
            }
        }
        if !cur.is_empty() && lines.len() < max_lines {
            lines.push(fit(&cur, width));
        }
    }

    if lines.is_empty() {
        lines.push(" ".repeat(width));
    }
    lines
}

/// Text before the name, in columns (border + margin + cap + icon width).
pub fn gutter(cfg: &Config) -> usize {
    if cfg.icons == "none" { 3 } else { 6 }
}

/// Thin rounded outline drawn on the terminal's own background, so the
/// corners stay round with any font and theme.
fn card_caps(width: usize, t: &Theme) -> (String, String) {
    let line = "\u{2500}".repeat(width.saturating_sub(2));
    let fg = fg_rgb(t.border);
    (
        format!("\x1b[0;49m{fg}\u{256d}{line}\u{256e}\x1b[0m"),
        format!("\x1b[0;49m{fg}\u{2570}{line}\u{256f}\x1b[0m"),
    )
}

fn side(t: &Theme) -> String {
    format!("\x1b[0;49m{}\u{2502}\x1b[0m", fg_rgb(t.border))
}

/// Returns the main list panel width and one styled string per line.
pub fn panel(
    items: &[Item],
    hints: &[String],
    sel: usize,
    rows: usize,
    cfg: &Config,
    cols: usize,
) -> (usize, Vec<String>) {
    let t = palette(&cfg.theme);
    let use_nerd = cfg.icons == "nerd";
    let rows = rows.min(items.len()).max(1);
    let top = sel.saturating_sub(rows - 1);

    let label = |i: &Item| -> (usize, String) {
        let skip = if matches!(i.kind, Kind::File | Kind::Dir) {
            i.value
                .trim_end_matches('/')
                .rfind('/')
                .map_or(0, |p| i.value[..=p].chars().count())
        } else {
            0
        };
        (
            skip,
            i.value
                .chars()
                .skip(skip)
                .collect::<String>()
                .replace('|', "msg"),
        )
    };

    let longest = items
        .iter()
        .zip(hints)
        .map(|(i, h)| {
            label(i).1.chars().count()
                + if h.is_empty() {
                    0
                } else {
                    h.chars().count() + 1
                }
        })
        .max()
        .unwrap_or(0);

    let g = gutter(cfg);
    let limit = cfg.width.min(cols.saturating_sub(2)).max(24);
    let width = (longest + g + 5).max(40).min(limit);
    let inner = width - 2;

    let has_scroll = items.len() > rows;
    let thumb_len = if has_scroll {
        ((rows * rows) / items.len()).max(1)
    } else {
        0
    };
    let thumb_start = if has_scroll && items.len() > rows {
        (top * (rows - thumb_len)) / (items.len() - rows)
    } else {
        0
    };

    let (top_cap, bot_cap) = card_caps(width, &t);
    let card_bg = bg_opt(t.bg);
    let edge = side(&t);
    let blank = format!("{edge}{card_bg}{}{edge}", " ".repeat(inner));

    // Top cap, rows, bottom padding, bottom cap.
    let mut out = Vec::with_capacity(rows + 3);
    out.push(top_cap);

    // margin + left cap + icon + content + right cap + scroll column
    let icon_cols = if cfg.icons == "none" { 0 } else { 4 };
    let content_w = inner.saturating_sub(icon_cols + 4);

    for (idx, (n, i)) in items.iter().enumerate().skip(top).take(rows).enumerate() {
        let selected = n == sel;
        let sel_bg = if selected { t.sel_bg } else { None };
        let row_bg = if selected { bg_opt(t.sel_bg) } else { card_bg.clone() };
        let row_fg = if selected { t.sel_fg } else { t.fg };
        // Rounded ends of the selection bar (need a Nerd Font).
        let cap = |glyph: char| match sel_bg {
            Some(c) if use_nerd => format!("{card_bg}{}{glyph}", fg_rgb(c)),
            _ => format!("{row_bg} "),
        };

        let mut line = format!(
            "{edge}{card_bg} {}{row_bg}{}",
            cap('\u{e0b6}'),
            fg_rgb(row_fg)
        );

        if cfg.icons != "none" {
            let (glyph, icon_color) = badge(i.kind, &cfg.icons);
            let ic = if selected { (222, 196, 255) } else { icon_color };
            line += &format!("{}{glyph} {}  ", fg_rgb(ic), fg_rgb(row_fg));
        }

        let (skip, name) = label(i);
        let name_len = name.chars().count();
        let hint_str = hints.get(n).map(String::as_str).unwrap_or("");
        let max_hint = if !hint_str.is_empty() && content_w > 8 {
            hint_str.chars().count().min(content_w / 2)
        } else {
            0
        };
        let name_cap = if max_hint > 0 {
            content_w.saturating_sub(max_hint + 1)
        } else {
            content_w
        };

        if selected {
            line.push_str("\x1b[1m");
        }
        let shown_name = fit(&name, name_len.min(name_cap));
        for (k, c) in shown_name.chars().enumerate() {
            if i.hits.contains(&(k + skip)) && !selected {
                line += &format!(
                    "{}\x1b[1m{c}\x1b[22m{}",
                    fg_rgb(t.match_fg),
                    fg_rgb(row_fg)
                );
            } else {
                line.push(c);
            }
        }
        if selected {
            line.push_str("\x1b[22m");
        }

        let remaining = content_w.saturating_sub(shown_name.chars().count());
        if max_hint > 0 && remaining >= 2 {
            let shown_hint = fit(hint_str, (remaining - 1).min(hint_str.chars().count()));
            let h_fg = if selected { t.sel_hint } else { t.dim };
            let pad = remaining - shown_hint.chars().count();
            line += &format!("{}{}{shown_hint}", " ".repeat(pad), fg_rgb(h_fg));
        } else {
            line.push_str(&" ".repeat(remaining));
        }

        line += &cap('\u{e0b4}');

        // Slim scrollbar: bright thumb on a barely visible track.
        if has_scroll {
            let is_thumb = idx >= thumb_start && idx < thumb_start + thumb_len;
            let c = if is_thumb { t.scroll_thumb } else { t.scroll_track };
            line += &format!("{card_bg}{}▐", fg_rgb(c));
        } else {
            line += &format!("{card_bg} ");
        }
        line += &edge;
        out.push(line);
    }

    out.push(blank);
    out.push(bot_cap);
    (width, out)
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Cmd => "Command",
        Kind::Sub => "Subcommand",
        Kind::Flag => "Option / Flag",
        Kind::Short => "Snippet",
        Kind::File => "File",
        Kind::Dir => "Directory",
        Kind::Branch => "Git Branch",
        Kind::Current => "Active Branch",
        Kind::Target => "Build Target",
        Kind::Value => "Argument",
        Kind::Var => "Env Variable",
    }
}

/// Builds the side documentation card for the selected item.
pub fn doc_card(
    item: &Item,
    hint: &str,
    rich_desc: &str,
    max_width: usize,
    max_rows: usize,
    cfg: &Config,
) -> Option<(usize, Vec<String>)> {
    if max_width < 22 || max_rows < 4 {
        return None;
    }

    let t = palette(&cfg.theme);
    let use_nerd = cfg.icons == "nerd";
    let title = item.value.replace('|', "msg");
    let card_w = max_width.min(58);
    let inner = card_w - 2;
    let text_w = inner.saturating_sub(2);

    let body = if rich_desc.trim().is_empty() {
        "No additional documentation available.".to_string()
    } else {
        rich_desc
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect()
    };
    let body_lines = wrap_text(&body, text_w, max_rows.saturating_sub(4).max(1));

    let (top_cap, bot_cap) = card_caps(card_w, &t);
    let mut out = Vec::with_capacity(body_lines.len() + 4);
    let card_bg = bg_opt(t.bg);
    let l_edge = format!("{}{card_bg}", side(&t));
    let r_edge = side(&t);
    out.push(top_cap);

    // let close_glyph = if use_nerd { "\u{f00d}" } else { "×" };
    let title_w = inner.saturating_sub(4);
    let header_title = fit(&title, title_w);
    out.push(format!(
        "{l_edge}{} \x1b[1m{header_title}\x1b[22m {} {r_edge}",
        fg_rgb(t.match_fg),
        fg_rgb(t.dim),
    ));

    let meta = if hint.is_empty() {
        kind_label(item.kind).to_string()
    } else {
        format!("{}  {}", kind_label(item.kind), hint)
    };
    let meta_fit = fit(&meta, text_w);
    out.push(format!(
        "{l_edge}{}\x1b[3m {meta_fit} \x1b[23m{r_edge}",
        fg_rgb(t.dim),
    ));

    for wline in body_lines {
        out.push(format!("{l_edge}{} {wline} {r_edge}", fg_rgb(t.fg)));
    }

    out.push(bot_cap);
    Some((card_w, out))
}