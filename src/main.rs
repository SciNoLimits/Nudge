mod config;
mod engine;
mod ui;
use config::Config;
use engine::{Item, Specs};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::process::{exit, Command, Stdio};

const HELP: &str = "nudge - terminal autocomplete
  nudge theme [dark|light|monokai|plain]   show or change colours
  nudge config [option [value]]            options: theme icons rows width border desc fuzzy
  nudge on | off                           toggle in this shell
  nudge doctor                             check the setup
  nudge cache clear                        forget cached values
  nudge init bash|zsh                      print the shell integration
  nudge complete \"<line>\"                  list suggestions as text
  nudge version";

fn stty(args: &[&str]) -> String {
    let Ok(tty) = File::open("/dev/tty") else { return String::new() };
    Command::new("stty").args(args).stdin(Stdio::from(tty)).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn take(line: &mut String, len: usize, item: &Item) {
    for _ in 0..len { line.pop(); }
    line.push_str(&item.value);
    if !item.value.ends_with(['/', '=']) { line.push(' ') }
}

/// The interactive popup used by bash. Prints the new text left of the cursor.
fn menu(prompt: &str, start: &str) -> std::io::Result<String> {
    let cfg = Config::load();
    let specs = Specs::load();
    let mut line = start.to_string();
    let (mut len, mut items) = specs.suggest(&line, cfg.fuzzy);
    if items.len() <= 1 {
        if let Some(i) = items.first() { take(&mut line, len, i) }
        return Ok(line);
    }
    let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
    let cols: usize = stty(&["size"]).split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or(80);
    let saved = stty(&["-g"]);
    stty(&["raw", "-echo"]);

    // keep the prompt's colours but measure only what is visible
    let prompt: String = prompt.chars().filter(|c| !matches!(c, '\x01' | '\x02')).collect();
    let (mut visible, mut esc, mut osc) = (0usize, false, false);
    for c in prompt.chars() {
        if osc { if c == '\x07' { osc = false; esc = false } continue }
        if esc { if c == ']' { osc = true } else if c.is_ascii_alphabetic() { esc = false } continue }
        if c == '\x1b' { esc = true } else { visible += 1 }
    }
    let mut sel = 0;
    let result = (|| -> std::io::Result<()> {
        loop {
            let room = cols.saturating_sub(visible + 1).max(1);
            let total = line.chars().count();
            let shown: String = line.chars().skip(total.saturating_sub(room)).collect();
            let cursor = visible + shown.chars().count();
            let mut out = format!("\r\x1b[J{prompt}{shown}");
            let mut height = 0;
            if !items.is_empty() {
                let (lines, _) = ui::popup(&items, sel, &cfg, cols);
                let width: usize = lines[0].iter().map(|s| s.1.chars().count()).sum();
                let col = cursor.saturating_sub(len).min(cols.saturating_sub(width + 1));
                for l in &lines {
                    out.push_str("\r\n");
                    if col > 0 { out.push_str(&format!("\x1b[{col}C")) }
                    out.push_str(&ui::ansi(l, &cfg.theme));
                }
                height = lines.len();
            }
            if height > 0 { out.push_str(&format!("\x1b[{height}A")) }
            out.push('\r');
            if cursor > 0 { out.push_str(&format!("\x1b[{cursor}C")) }
            tty.write_all(out.as_bytes())?;

            let mut buf = [0u8; 64];
            let n = tty.read(&mut buf)?;
            let count = items.len().max(1);
            match &buf[..n] {
                b"\x1b[A" | b"\x1bOA" | [16] => sel = (sel + count - 1) % count,
                b"\x1b[B" | b"\x1bOB" | [14] => sel = (sel + 1) % count,
                b"\t" | b"\r" | b"\n" => {
                    if let Some(i) = items.get(sel) { take(&mut line, len, i) }
                    return Ok(());
                }
                [127] | [8] => { line.pop(); (len, items) = specs.suggest(&line, cfg.fuzzy); sel = 0 }
                bytes => match std::str::from_utf8(bytes) {
                    Ok(s) if n > 0 && !s.chars().any(|c| c.is_control()) => {
                        line.push_str(s);
                        (len, items) = specs.suggest(&line, cfg.fuzzy);
                        sel = 0;
                    }
                    _ => return Ok(()), // Esc, Ctrl-C and other keys close the menu
                },
            }
        }
    })();
    let _ = tty.write_all(b"\r\x1b[J");
    stty(&[&saved]);
    result.map(|_| line)
}

/// One frame for zsh: a short header followed by the box as plain text.
fn frame(sel: usize, prompt: usize, cols: usize, line: &str) {
    let cfg = Config::load();
    let (len, items) = Specs::load().suggest(line, cfg.fuzzy);
    if items.is_empty() { return }
    let sel = sel % items.len();
    let (lines, at) = ui::popup(&items, sel, &cfg, cols);
    let text: Vec<String> = lines.iter().map(|l| l.iter().map(|s| s.1.as_str()).collect()).collect();
    let col = (prompt + line.chars().count()).saturating_sub(len) % cols.max(1);
    let col = col.min(cols.saturating_sub(text[0].chars().count() + 1));
    let (normal, selected) = match ui::palette(&cfg.theme) {
        Some([bg, fg, sbg, sfg, ..]) => (format!("fg={fg},bg={bg}"), format!("fg={sfg},bg={sbg}")),
        None => ("none".into(), "standout".into()),
    };
    println!("{}\n{len}\n{at} {col}\n{}\n{normal}\n{selected}", items.len(), items[sel].value);
    for t in text { println!("{}{t}", " ".repeat(col)) }
}

fn init(shell: &str) {
    let script = match shell {
        "bash" => include_str!("../shell/nudge.bash"),
        "zsh" => include_str!("../shell/nudge.zsh"),
        _ => { eprintln!("usage: nudge init bash|zsh"); exit(2) }
    };
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "nudge".into());
    print!("{}", script.replace("__BIN__", &format!("'{}'", exe.replace('\'', r"'\''"))));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let save = |key: &str, value: &str| {
        let mut c = Config::load();
        if let Err(e) = c.set(key, value).and_then(|_| c.save().map_err(|e| e.to_string())) {
            eprintln!("nudge: {e}");
            exit(1)
        }
        println!("{key} = {value}");
    };
    match a.as_slice() {
        ["menu", prompt, line] => match menu(prompt, line) { Ok(new) => print!("{new}"), Err(_) => exit(1) },
        ["popup", sel, prompt, cols, line] => frame(sel.parse().unwrap_or(0), prompt.parse().unwrap_or(0), cols.parse().unwrap_or(80), line),
        ["complete", line] => {
            for i in Specs::load().suggest(line, Config::load().fuzzy).1 { println!("{}\t{}", i.value, i.desc) }
        }
        ["init", shell] => init(shell),
        ["theme"] => {
            let c = Config::load();
            for t in ["dark", "light", "monokai", "plain"] { println!("{} {t}", if t == c.theme { "*" } else { " " }) }
        }
        ["theme", name] => save("theme", name),
        ["config"] => { let c = Config::load(); for k in config::KEYS { println!("{k} = {}", c.get(k)) } }
        ["config", key] if config::KEYS.contains(key) => println!("{}", Config::load().get(key)),
        ["config", key, value] => save(key, value),
        ["cache", "clear"] => { let _ = std::fs::remove_dir_all(engine::cache_dir()); println!("cache cleared") }
        ["doctor"] => {
            println!("nudge {}\ncommands with specs: {}", env!("CARGO_PKG_VERSION"), Specs::load().count());
            println!("config: {}", engine::config_dir().display());
            for tool in ["man", "timeout", "stty", "git", "docker", "ros2"] {
                let found = std::env::var_os("PATH").map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(tool).is_file()));
                println!("{} {tool}", if found { "ok     " } else { "missing" });
            }
        }
        ["version" | "--version" | "-V"] => println!("nudge {}", env!("CARGO_PKG_VERSION")),
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        _ => { eprintln!("{HELP}"); exit(2) }
    }
}
