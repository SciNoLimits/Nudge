//! `nudge learn <command>`: writes a spec from a program's own `--help`.
use crate::engine::{config_dir, Specs};
use std::process::{Command, Stdio};

fn help_of(args: &[&str]) -> String {
    Command::new("timeout")
        .args(["-k", "1", "5", "sh", "-c", "\"$@\" --help 2>&1", "sh"])
        .args(args)
        .envs([("PAGER", "cat"), ("MANPAGER", "cat"), ("COLUMNS", "200")])
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn is_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Subcommands and flags found in help text, as (spec entry, description).
fn parse(help: &str) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let (mut subs, mut flags) = (Vec::<(String, String)>::new(), Vec::<(String, String)>::new());
    let mut in_commands = false;
    for raw in help.lines() {
        // boxed layouts (typer, rich) wrap rows in borders
        let line = raw.trim_end_matches(['│', ' ']).trim_start_matches('│');
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if !line.starts_with([' ', '\t']) {
            in_commands = text.to_lowercase().contains("command");
            continue;
        }
        let (left, right) = text
            .split_once("  ")
            .or_else(|| text.split_once('\t'))
            .unwrap_or((text, ""));
        let desc = right.trim().to_string();
        if left.starts_with('-') {
            let mut names = vec![];
            let mut value = false;
            for word in left.split([' ', ',']).filter(|w| !w.is_empty()) {
                if word.starts_with('-') {
                    value |= word.contains('=');
                    let name = word.split(['=', '[', '<']).next().unwrap_or(word);
                    if name.len() > 1 && name != "--" {
                        names.push(name);
                    }
                } else {
                    value = true;
                }
            }
            if !names.is_empty() {
                let mut entry = names.join(",");
                if value {
                    entry += " @none";
                }
                if !flags.iter().any(|f| f.0 == entry) {
                    flags.push((entry, desc));
                }
            }
        } else if in_commands && !desc.is_empty() {
            // `build, b` and `auth:` both name one command
            let name = left.split([' ', ',']).next().unwrap_or("").trim_end_matches(':');
            if is_name(name) && !subs.iter().any(|s| s.0 == name) {
                subs.push((name.into(), desc));
            }
        }
    }
    (subs, flags)
}

fn entry(depth: usize, (name, desc): &(String, String)) -> String {
    let pad = " ".repeat(depth);
    if desc.is_empty() {
        format!("{pad}{name}\n")
    } else {
        format!("{pad}{name} : {desc}\n")
    }
}

/// With `deep`, each subcommand is asked for its own flags too.
pub fn learn(cmd: &str, deep: bool) -> Result<String, String> {
    if !is_name(cmd) {
        return Err(format!("`{cmd}` is not a command name"));
    }
    let file = config_dir().join(format!("{cmd}.spec"));
    if !file.exists() && Specs::load().names().iter().any(|n| n == cmd) {
        return Err(format!("`{cmd}` already has a spec"));
    }
    let (subs, flags) = parse(&help_of(&[cmd]));
    if subs.is_empty() && flags.is_empty() {
        return Err(format!("nothing recognisable in `{cmd} --help`"));
    }
    let mut spec = format!("{cmd} : Learned from {cmd} --help\n");
    flags.iter().for_each(|f| spec += &entry(1, f));
    for s in &subs {
        spec += &entry(1, s);
        if deep {
            let own = parse(&help_of(&[cmd, &s.0])).1;
            own.iter()
                .filter(|f| !f.0.contains("--help"))
                .for_each(|f| spec += &entry(2, f));
        }
    }
    std::fs::create_dir_all(config_dir())
        .and_then(|_| std::fs::write(&file, spec))
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "learned {} commands and {} options: {}\nOpen a new terminal to use them.",
        subs.len(),
        flags.len(),
        file.display()
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_common_help_layouts() {
        let help = "Usage: x\n\nOptions:\n  -o, --output <FILE>  Write here\n      --quiet\n\n\
                    Commands:\n  build, b    Compile\n  auth:       Sign in\n";
        let (subs, flags) = super::parse(help);
        assert_eq!(subs.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["build", "auth"]);
        assert_eq!(flags[0].0, "-o,--output @none");
        assert_eq!(flags[1].0, "--quiet");
    }
}
