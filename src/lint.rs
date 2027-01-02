//! `nudge lint`: catches the mistakes that make a spec silently misbehave.
use crate::engine::BUNDLED_SPECS;
use std::collections::{HashMap, HashSet};

pub struct Problem {
    pub line: usize,
    pub error: bool,
    pub message: String,
}

fn generator(line: &str) -> Option<(&str, &str)> {
    let (name, command) = line.strip_prefix('@')?.split_once('=')?;
    Some((name.trim(), command.trim()))
}

/// Generators from the bundled specs (bar the files being checked) and from those files.
pub fn known_generators(files: &[(String, String)]) -> HashMap<String, String> {
    let bundled = BUNDLED_SPECS
        .iter()
        .filter(|(name, _)| !files.iter().any(|f| f.0.rsplit('/').next() == Some(*name)))
        .map(|s| s.1);
    bundled
        .chain(files.iter().map(|f| f.1.as_str()))
        .flat_map(str::lines)
        .filter_map(generator)
        .map(|(n, c)| (n.to_string(), c.to_string()))
        .collect()
}

pub fn check(text: &str, known: &HashMap<String, String>) -> Vec<Problem> {
    let mut found = vec![];
    // the entries enclosing the current line, as (indent, first name)
    let mut open: Vec<(usize, String)> = vec![];
    let mut seen = HashSet::new();
    let mut last_entry = None;
    for (number, raw) in text.lines().enumerate() {
        let t = raw.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut report = |error: bool, message: String| {
            found.push(Problem { line: number + 1, error, message })
        };
        let depth = raw.len() - raw.trim_start().len();
        if raw[..depth].contains('\t') {
            report(true, "indent with spaces, not tabs".into());
        }
        if raw.starts_with('@') {
            match generator(raw) {
                Some((name, command)) if !name.is_empty() && !command.is_empty() => {
                    if known.get(name).map_or(false, |k| k != command) {
                        report(true, format!("@{name} is already defined differently; rename it"));
                    }
                }
                _ => report(true, "write generators as `@name = command`".into()),
            }
            continue;
        }
        open.retain(|(d, _)| *d < depth);
        let parent = open.last().map(|o| o.1.clone());
        if t.starts_with('>') || t.starts_with('=') {
            if !(t.starts_with("> ") || t.starts_with("= ")) {
                report(true, "put a space after `>` or `=`".into());
            } else if last_entry.map_or(true, |d| depth <= d) {
                report(true, "indent this further than the entry it describes".into());
            } else if let Some(usage) = t.strip_prefix("= ") {
                let plain = |w: &&str| {
                    w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                        && !w.starts_with('-')
                };
                let words: Vec<&str> = usage.split_whitespace().take_while(plain).collect();
                if words.iter().zip(&open).any(|(w, o)| *w != o.1) && words.first() == open.first().map(|o| o.1.as_str()).as_ref() {
                    let path: Vec<&str> = open.iter().map(|o| o.1.as_str()).collect();
                    report(false, format!("usage does not match `{}`; check the indentation", path.join(" ")));
                }
            }
            continue;
        }
        let head = t.split(" : ").next().unwrap_or(t);
        if let Some(snippet) = head.strip_prefix('!') {
            let first = snippet.split_whitespace().next();
            if open.len() > 1 && first == parent.as_deref() {
                report(true, "snippet repeats the command above it; move it up a level".into());
            }
            continue;
        }
        let mut words = head.split_whitespace();
        let names = words.next().unwrap_or("");
        for word in words {
            match word.strip_prefix('@') {
                Some(g) if ["files", "dirs", "commands", "none"].contains(&g) => {}
                Some(g) if known.contains_key(g) => {}
                Some(g) => report(true, format!("generator @{g} is not defined")),
                None => {
                    report(true, format!("unexpected `{word}`; write ` : ` before a description"))
                }
            }
        }
        let path: Vec<String> = open.iter().map(|o| o.1.clone()).collect();
        for name in names.split(',') {
            if !seen.insert((path.clone(), name.to_string())) {
                report(false, format!("`{name}` is listed twice"));
            }
        }
        if names.starts_with('@') {
            report(true, "generators are defined at the start of a line".into());
        }
        if names.starts_with('-') {
            if parent.is_none() {
                report(true, "indent this option under a command".into());
            } else if last_entry == Some(depth) {
                report(false, "this option applies to the parent; indent it to attach it to the entry above".into());
            }
        } else {
            open.push((depth, names.split(',').next().unwrap_or("").to_string()));
            last_entry = Some(depth);
        }
    }
    found
}

/// Prints the problems in each file. Returns false if any is an error.
pub fn run(paths: &[&str]) -> bool {
    let mut files = vec![];
    let mut clean = true;
    for path in paths {
        match std::fs::read_to_string(path) {
            Ok(text) => files.push((path.to_string(), text)),
            Err(e) => {
                eprintln!("{path}: {e}");
                clean = false;
            }
        }
    }
    let known = known_generators(&files);
    let (mut errors, mut warnings) = (0, 0);
    for (path, text) in &files {
        for p in check(text, &known) {
            let level = if p.error { "error" } else { "warning" };
            println!("{path}:{}: {level}: {}", p.line, p.message);
            if p.error {
                errors += 1;
            } else {
                warnings += 1;
            }
        }
    }
    println!("{} file(s): {errors} error(s), {warnings} warning(s)", files.len());
    clean && errors == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_specs_have_no_errors() {
        let known = known_generators(&[]);
        for (name, text) in BUNDLED_SPECS {
            for p in check(text, &known) {
                assert!(!p.error, "{name}:{}: {}", p.line, p.message);
            }
        }
    }

    #[test]
    fn finds_the_usual_mistakes() {
        let bad = "x : X\n  > ok\n @nope\n sub : S\n > flat\n run @missing : R\n show Tree\n";
        let lines: Vec<usize> = check(bad, &HashMap::new())
            .iter()
            .filter(|p| p.error)
            .map(|p| p.line)
            .collect();
        assert_eq!(lines, [3, 5, 6, 7]);
    }
}
