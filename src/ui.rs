use crate::config::Config;
use crate::engine::{Item, Kind};
use crate::icons;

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

/// Text before the name, in columns (border, margin, cap, padding, icon).
pub fn gutter(cfg: &Config) -> usize {
    if cfg.icons == "none" {
        4
    } else {
        7
    }
}

/// Columns after the text: padding, cap, scrollbar, border.
const TAIL: usize = 4;
/// Preferred widths of the list and the documentation card.
const LIST_W: usize = 60;
const DOC_W: usize = 42;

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

fn display_name(item: &Item) -> String {
    let value = if matches!(item.kind, Kind::File | Kind::Dir) {
        let end = item
            .value
            .trim_end_matches('/')
            .rfind('/')
            .map_or(0, |p| p + 1);
        &item.value[end..]
    } else {
        &item.value
    };
    value.replace('|', "msg")
}

/// The right-hand column: the description, or the `<placeholder>`.
fn aside<'a>(item: &'a Item, hint: &'a str, cfg: &Config) -> &'a str {
    if cfg.desc && !item.desc.is_empty() {
        &item.desc
    } else {
        hint
    }
}

/// Returns the list width and, if the card fits beside it, the card width.
pub fn layout(
    items: &[Item],
    hints: &[String],
    cfg: &Config,
    cols: usize,
    want_doc: bool,
) -> (usize, Option<usize>) {
    let longest = items
        .iter()
        .zip(hints)
        .map(|(i, h)| {
            let right = aside(i, h, cfg).chars().count().min(40);
            display_name(i).chars().count() + if right == 0 { 0 } else { right + 4 }
        })
        .max()
        .unwrap_or(0);
    let max = cfg.width.min(cols.saturating_sub(2)).max(24);
    let list = (longest + gutter(cfg) + TAIL).max(LIST_W).min(max);
    if !want_doc {
        return (list, None);
    }
    if cols > list + DOC_W {
        return (list, Some(DOC_W));
    }
    // narrower terminal: both shrink, as long as the list stays usable
    let doc = (cols * 2 / 5).clamp(30, DOC_W);
    if cols >= 44 + 1 + doc {
        (list.min(cols - 1 - doc), Some(doc))
    } else {
        (list, None)
    }
}

/// One styled string per line of the suggestion list.
#[allow(clippy::too_many_arguments)]
pub fn panel(
    items: &[Item],
    hints: &[String],
    sel: usize,
    rows: usize,
    cfg: &Config,
    cmd: &str,
    width: usize,
) -> Vec<String> {
    let t = palette(&cfg.theme);
    let use_nerd = cfg.icons == "nerd";
    let rows = rows.min(items.len()).max(1);
    let top = sel.saturating_sub(rows - 1);
    let has_scroll = items.len() > rows;
    let (thumb_len, thumb_start) = if has_scroll {
        let len = (rows * rows / items.len()).max(1);
        (len, top * (rows - len) / (items.len() - rows))
    } else {
        (0, 0)
    };

    let (top_cap, bot_cap) = card_caps(width, &t);
    let card_bg = bg_opt(t.bg);
    let edge = side(&t);
    let content_w = width.saturating_sub(gutter(cfg) + TAIL);

    let mut out = Vec::with_capacity(rows + 2);
    out.push(top_cap);

    for (idx, (n, i)) in items.iter().enumerate().skip(top).take(rows).enumerate() {
        let selected = n == sel;
        let sel_bg = if selected { t.sel_bg } else { None };
        let row_bg = if selected {
            bg_opt(t.sel_bg)
        } else {
            card_bg.clone()
        };
        let row_fg = if selected { t.sel_fg } else { t.fg };
        // Rounded ends of the selection bar (need a Nerd Font).
        let cap = |glyph: char| match sel_bg {
            Some(c) if use_nerd => format!("{card_bg}{}{glyph}", fg_rgb(c)),
            _ => format!("{row_bg} "),
        };
        let mut line = format!(
            "{edge}{card_bg} {}{row_bg}{} ",
            cap('\u{e0b6}'),
            fg_rgb(row_fg)
        );

        if cfg.icons != "none" {
            let (glyph, color) = icons::pick(cmd, i, &cfg.icons);
            let color = if selected {
                t.sel_fg
            } else {
                readable(color, &cfg.theme)
            };
            line += &format!("{}{glyph}{}  ", fg_rgb(color), fg_rgb(row_fg));
        }

        let name = display_name(i);
        // where the shown name starts inside the value, for match highlights
        let skip = i.value.chars().count().saturating_sub(name.chars().count());
        let skip = if matches!(i.kind, Kind::File | Kind::Dir) {
            skip
        } else {
            0
        };
        let shown = fit(&name, name.chars().count().min(content_w));
        if selected {
            line.push_str("\x1b[1m");
        }
        for (k, c) in shown.chars().enumerate() {
            if i.hits.contains(&(k + skip)) && !selected {
                line += &format!("{}\x1b[1m{c}\x1b[22m{}", fg_rgb(t.match_fg), fg_rgb(row_fg));
            } else {
                line.push(c);
            }
        }
        line.push_str("\x1b[22m");

        let remaining = content_w.saturating_sub(shown.chars().count());
        let right = aside(i, hints.get(n).map_or("", String::as_str), cfg);
        let room = remaining.saturating_sub(2).min(right.chars().count());
        // a few clipped letters say nothing, so drop them
        if room > 0 && (room == right.chars().count() || room >= 8) {
            let fg = if selected { t.sel_hint } else { t.dim };
            line += &format!(
                "{}{}{}",
                " ".repeat(remaining - room),
                fg_rgb(fg),
                fit(right, room)
            );
        } else {
            line.push_str(&" ".repeat(remaining));
        }

        line += &format!("{} {}", fg_rgb(row_fg), cap('\u{e0b4}'));

        // Slim scrollbar: bright thumb on a barely visible track.
        if has_scroll {
            let is_thumb = idx >= thumb_start && idx < thumb_start + thumb_len;
            let c = if is_thumb {
                t.scroll_thumb
            } else {
                t.scroll_track
            };
            line += &format!("{card_bg}{}▐", fg_rgb(c));
        } else {
            line += &format!("{card_bg} ");
        }
        line += &edge;
        out.push(line);
    }

    out.push(bot_cap);
    out
}

/// Icon colours are chosen for dark backgrounds; deepen them on light.
fn readable((r, g, b): Rgb, theme: &str) -> Rgb {
    if theme != "light" {
        return (r, g, b);
    }
    let deepen = |v: u8| (v as u16 * 3 / 5) as u8;
    (deepen(r), deepen(g), deepen(b))
}

pub fn kind_label(item: &Item) -> &'static str {
    match item.kind {
        Kind::Cmd => "Command",
        Kind::Sub => "Subcommand",
        Kind::Flag => "Option",
        Kind::Short => "Snippet",
        Kind::File => "File",
        Kind::Dir => "Directory",
        Kind::Branch => "Git ref",
        Kind::Current => "Active branch",
        Kind::Target => "Build target",
        Kind::Value => "Argument",
        Kind::Var => "Environment variable",
    }
}

/// The documentation card: title, kind, description, then usage.
pub fn doc_card(
    item: &Item,
    body: &str,
    usage: &str,
    warning: Option<&str>,
    width: usize,
    max_rows: usize,
    cfg: &Config,
) -> Vec<String> {
    if width < 22 || max_rows < 4 {
        return vec![];
    }
    let mut t = palette(&cfg.theme);
    let danger = readable((255, 105, 105), &cfg.theme);
    if warning.is_some() {
        t.border = danger;
    }
    let text_w = width - 4;
    let clean = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect()
    };
    let meta = if item.desc.is_empty() || item.desc == kind_label(item) {
        kind_label(item).to_string()
    } else {
        format!("{} · {}", kind_label(item), item.desc)
    };

    let mut free = max_rows - 4; // borders, title, kind
    // the warning claims its room before the usage line and the description
    let mut warn_lines = vec![];
    if let Some(w) = warning.filter(|_| free > 0) {
        let mark = if cfg.icons == "nerd" { "\u{f071}" } else { "!" };
        warn_lines = wrap_text(&format!("{mark} {w}"), text_w, free.min(3));
        free = free.saturating_sub(warn_lines.len() + 1);
    }
    let mut usage_lines = vec![];
    if !usage.is_empty() && free >= 2 {
        usage_lines = wrap_text(&clean(usage), text_w, (free - 1).min(2));
        free -= usage_lines.len() + 1;
    }
    let mut body_lines = vec![];
    if !body.trim().is_empty() && free >= 2 {
        body_lines = wrap_text(&clean(body), text_w, (free - 1).min(8));
    }

    let (top_cap, bot_cap) = card_caps(width, &t);
    let edge = side(&t);
    let bg = bg_opt(t.bg);
    let row = |style: String, text: &str| format!("{edge}{bg}{style} {text} \x1b[22;23m{edge}");
    let title = fit(&clean(&display_name(item)), text_w);
    let mut out = vec![
        top_cap,
        row(format!("{}\x1b[1m", fg_rgb(t.match_fg)), &title),
        row(format!("{}\x1b[3m", fg_rgb(t.dim)), &fit(&meta, text_w)),
    ];
    if !warn_lines.is_empty() {
        // a blank line above, when the card has room for it
        if max_rows > warn_lines.len() + 4 {
            out.push(row(String::new(), &" ".repeat(text_w)));
        }
        for l in &warn_lines {
            out.push(row(format!("{}\x1b[1m", fg_rgb(danger)), l));
        }
    }
    if !body_lines.is_empty() {
        out.push(row(String::new(), &" ".repeat(text_w)));
        for l in &body_lines {
            out.push(row(fg_rgb(t.fg), l));
        }
    }
    if !usage_lines.is_empty() {
        out.push(row(fg_rgb(t.border), &"\u{2500}".repeat(text_w)));
        for l in &usage_lines {
            out.push(row(fg_rgb(t.dim), l));
        }
    }
    out.push(bot_cap);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Specs;

    /// Printed columns of a line, ignoring colour codes.
    fn columns(line: &str) -> usize {
        let mut escape = false;
        line.chars()
            .filter(|c| {
                if *c == '\x1b' {
                    escape = true;
                    return false;
                }
                let printed = !escape;
                if escape && *c == 'm' {
                    escape = false;
                }
                printed
            })
            .count()
    }

    fn cfg() -> Config {
        Config {
            theme: "dark".into(),
            icons: "nerd".into(),
            rows: 8,
            width: 72,
            desc: true,
            fuzzy: true,
        }
    }

    #[test]
    fn every_row_has_the_same_width() {
        let specs = Specs::load();
        let c = cfg();
        for line in ["nudge ", "git ", "docker ", "ros2 "] {
            let items = specs.suggest(line, true).1;
            let hints = vec![String::new(); items.len()];
            for cols in [50, 80, 120, 200] {
                let (w, doc) = layout(&items, &hints, &c, cols, true);
                assert!(w + doc.map_or(0, |d| d + 1) <= cols, "{line} at {cols}");
                for l in panel(&items, &hints, 0, 8, &c, "git", w) {
                    assert_eq!(columns(&l), w, "{line} at {cols}");
                }
                for i in &items {
                    for l in doc_card(i, &i.detail, &i.usage, Some("Overwrites history on the remote"), 32, 20, &c) {
                        assert_eq!(columns(&l), 32, "{}", i.value);
                    }
                }
            }
        }
    }

    #[test]
    fn common_subcommands_have_their_own_icon() {
        let specs = Specs::load();
        let generic = "\u{ea8c}";
        let mut missing = Vec::new();

        for line in ["git ", "docker ", "cargo ", "nudge ", "gh ", "ros2 "] {
            let cmd = line.trim();

            for i in specs.suggest(line, true).1 {
                let glyph = icons::pick(cmd, &i, "nerd").0;

                if glyph == generic {
                    missing.push(format!("{}{}", line, i.value));
                }
            }
        }

        assert!(
            missing.is_empty(),
            "Suggestions missing dedicated icons:\n{}",
            missing.join("\n")
        );
    }
}
