// Rounded box-drawing characters
pub const TL: char = '╭';
pub const TR: char = '╮';
pub const BL: char = '╰';
pub const BR: char = '╯';
pub const H: char = '─';
pub const V: char = '│';
pub const THUMB: char = '┃';

use crate::config::Config;
use crate::engine::{Item, Kind};

type Rgb = (u8, u8, u8);

struct Theme {
    bg: Rgb,
    border: Rgb,
    fg: Rgb,
    sel_bg: Rgb,
    sel_fg: Rgb,
    sel_hint: Rgb,
    dim: Rgb,
    match_fg: Rgb,
    scroll_track: Rgb,
    scroll_thumb: Rgb,
}

fn palette(theme: &str) -> Theme {
    match theme {
        "light" => Theme {
            bg: (243, 243, 243),
            border: (180, 184, 190),
            fg: (36, 39, 44),
            sel_bg: (0, 122, 255),
            sel_fg: (255, 255, 255),
            sel_hint: (224, 240, 255),
            dim: (110, 114, 120),
            match_fg: (0, 102, 204),
            scroll_track: (226, 228, 232),
            scroll_thumb: (150, 155, 162),
        },
        "monokai" => Theme {
            bg: (39, 40, 34),
            border: (95, 96, 86),
            fg: (248, 248, 242),
            sel_bg: (102, 217, 239),
            sel_fg: (20, 22, 24),
            sel_hint: (39, 40, 34),
            dim: (145, 142, 124),
            match_fg: (166, 226, 46),
            scroll_track: (52, 53, 45),
            scroll_thumb: (125, 122, 104),
        },
        _ => Theme {
            // Apple Dark / elevated charcoal
            bg: (28, 28, 30),
            border: (72, 72, 78),
            fg: (245, 245, 247),
            sel_bg: (10, 132, 255),
            sel_fg: (255, 255, 255),
            sel_hint: (215, 235, 255),
            dim: (142, 142, 147),
            match_fg: (100, 210, 255),
            scroll_track: (44, 44, 46),
            scroll_thumb: (124, 124, 132),
        },
    }
}

fn fg_rgb((r, g, b): Rgb) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}
fn bg_rgb((r, g, b): Rgb) -> String {
    format!("\x1b[48;2;{r};{g};{b}m")
}

fn badge(kind: Kind, set: &str) -> (&'static str, Rgb) {
    let (nerd, unicode, ascii, color) = match kind {
        Kind::Cmd     => ("\u{ea8c}", "⬡", "$", (177, 128, 215)), // nf-cod-symbol_method / purple
        Kind::Sub     => ("\u{eb51}", "⬡", "$", (177, 128, 215)), // nf-cod-symbol_function / purple
        Kind::Flag    => ("\u{f024}", "◈", "?", (117, 190, 255)), // nf-fa-flag / blue
        Kind::Short   => ("\u{eb66}", "ϟ", "!", (238, 157, 40)),  // nf-cod-zap / amber
        Kind::File    => ("\u{ea7b}", "≡", "f", (117, 190, 255)), // nf-cod-file / sky blue
        Kind::Dir     => ("\u{ea83}", "▸", "d", (220, 182, 122)), // nf-cod-folder / folder tan
        Kind::Branch  => ("\u{e725}", "⎇", "b", (241, 76, 76)),   // nf-dev-git_branch / git orange-red
        Kind::Current => ("\u{f005}", "★", "*", (204, 167, 0)),   // nf-fa-star / gold
        Kind::Target  => ("\u{f04fe}", "◎", "t", (244, 135, 113)), // nf-md-target / coral
        Kind::Value   => ("\u{ea71}", "●", "v", (78, 201, 176)),  // nf-cod-symbol_enum_member / teal
        Kind::Var     => ("\u{ea88}", "$", "$", (78, 201, 176)),  // nf-cod-symbol_variable / teal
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

/// Text before the name, in columns (1 left border + icon width).
pub fn gutter(cfg: &Config) -> usize {
    if cfg.icons == "none" { 2 } else { 4 }
}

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
    let width = (longest + g + 3).max(32).min(limit);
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

    let h_bar = H.to_string().repeat(inner);
    // Use default terminal bg on the outer border cells so there is no boxy outer slab
    let border_style = format!("\x1b[0m\x1b[49m{}", fg_rgb(t.border));
    let mut out = Vec::with_capacity(rows + 2);
    out.push(format!("{border_style}{TL}{h_bar}{TR}\x1b[0m"));

    let icon_cols = if cfg.icons == "none" { 1 } else { 3 }; // " " or " X "
    let scroll_cols = if has_scroll { 1 } else { 0 };
    let content_w = inner.saturating_sub(icon_cols + scroll_cols + 1); // 1 right padding col

    for (idx, (n, i)) in items.iter().enumerate().skip(top).take(rows).enumerate() {
        let selected = n == sel;
        let row_bg = if selected { t.sel_bg } else { t.bg };
        let row_fg = if selected { t.sel_fg } else { t.fg };

        let mut line = format!("{border_style}{V}{}{}", bg_rgb(row_bg), fg_rgb(row_fg));

        if cfg.icons != "none" {
            let (glyph, icon_color) = badge(i.kind, &cfg.icons);
            let ic = if selected { t.sel_fg } else { icon_color };
            line += &format!(" {}{glyph} {}", fg_rgb(ic), fg_rgb(row_fg));
        } else {
            line.push(' ');
        }

        let (skip, name) = label(i);
        let name_chars: Vec<char> = name.chars().collect();
        let hint_str = hints.get(n).map(String::as_str).unwrap_or("");

        // Reserve space for hint if it fits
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

        let shown_name = fit(&name, name_chars.len().min(name_cap));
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

        let used_name = shown_name.chars().count();
        let remaining = content_w.saturating_sub(used_name);
        if max_hint > 0 && remaining >= 2 {
            let shown_hint = fit(hint_str, (remaining - 1).min(hint_str.chars().count()));
            let h_fg = if selected { t.sel_hint } else { t.dim };
            let pad = remaining.saturating_sub(shown_hint.chars().count() + 1);
            line.push_str(&" ".repeat(pad));
            line += &format!(" {}{shown_hint}{}", fg_rgb(h_fg), fg_rgb(row_fg));
        } else {
            line.push_str(&" ".repeat(remaining));
        }

        // Right inner padding + optional scrollbar track/thumb
        if has_scroll {
            let is_thumb = idx >= thumb_start && idx < thumb_start + thumb_len;
            let (sc, glyph) = if is_thumb {
                (t.scroll_thumb, THUMB)
            } else {
                (t.scroll_track, V)
            };
            line += &format!(" {}{glyph}", fg_rgb(sc));
        } else {
            line.push(' ');
        }

        line += &format!("{border_style}{V}\x1b[0m");
        out.push(line);
    }

    out.push(format!("{border_style}{BL}{h_bar}{BR}\x1b[0m"));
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

/// Builds the side documentation box for the selected item.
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
    let title = item.value.replace('|', "msg");

    let card_w = max_width.min(58);
    let inner = card_w - 2;
    let text_w = inner.saturating_sub(2); // 1 left space + 1 right space

    let body = if rich_desc.trim().is_empty() {
        "No additional documentation available.".to_string()
    } else {
        rich_desc
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect()
    };

    let body_lines = wrap_text(&body, text_w, max_rows.saturating_sub(4).max(1));
    let h_bar = H.to_string().repeat(inner);
    let border_style = format!("\x1b[0m{}{}", bg_rgb(t.bg), fg_rgb(t.border));
    let mut out = Vec::with_capacity(body_lines.len() + 4);

    // 1. Top rounded border
    out.push(format!("{border_style}{TL}{h_bar}{TR}\x1b[0m"));

    // 2. Title row: " " + title (padded to inner - 4) + " × " == inner cells
    let title_w = inner.saturating_sub(4);
    let header_title = fit(&title, title_w);
    out.push(format!(
        "{border_style}{V}{} \x1b[1m{header_title}\x1b[22m {}× {border_style}{V}\x1b[0m",
        bg_rgb(t.bg) + &fg_rgb(t.match_fg),
        fg_rgb(t.dim),
    ));

    // 3. Subtitle row: " " + meta (padded to text_w) + " " == inner cells
    let meta = if hint.is_empty() {
        kind_label(item.kind).to_string()
    } else {
        format!("{}  {}", kind_label(item.kind), hint)
    };
    let meta_fit = fit(&meta, text_w);
    out.push(format!(
        "{border_style}{V}{}\x1b[3m {meta_fit} \x1b[23m{border_style}{V}\x1b[0m",
        bg_rgb(t.bg) + &fg_rgb(t.dim),
    ));

    // 4. Wrapped multi-line documentation
    for wline in body_lines {
        out.push(format!(
            "{border_style}{V}{} {wline} {border_style}{V}\x1b[0m",
            bg_rgb(t.bg) + &fg_rgb(t.fg),
        ));
    }

    // 5. Bottom rounded border
    out.push(format!("{border_style}{BL}{h_bar}{BR}\x1b[0m"));

    Some((card_w, out))
}