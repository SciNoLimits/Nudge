use std::collections::HashSet;
use crate::usage::Usage;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::{env, fs, path::PathBuf, time::Duration};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Cmd,
    Sub,
    Flag,
    File,
    Dir,
    Value,
    Var,
    Short,
    Branch,
    Current,
    Target,
}

#[derive(Clone)]
pub struct Item {
    pub value: String,
    pub desc: String,
    pub kind: Kind,
    pub hits: Vec<usize>,
    /// When Enter may insert it: 0 only after arrow keys, 1 once a word is started, 2 always.
    pub enter: u8,
    /// Generator that produced a value, such as `topic`. Empty otherwise.
    pub gen: String,
    /// Long description from the spec, for the side card.
    pub detail: String,
    /// Example invocation shown at the foot of the side card.
    pub usage: String,
}

fn item(value: impl Into<String>, desc: impl Into<String>, kind: Kind) -> Item {
    let enter = if matches!(
        kind,
        Kind::Sub | Kind::Short | Kind::Value | Kind::Branch | Kind::Current | Kind::Target
    ) {
        2
    } else {
        1
    };
    Item {
        value: value.into(),
        desc: desc.into(),
        kind,
        hits: vec![],
        enter,
        gen: String::new(),
        detail: String::new(),
        usage: String::new(),
    }
}

#[derive(Default, Clone)]
struct Node {
    desc: String,
    detail: String,
    usage: String,
    gens: Vec<String>,
    sub: Vec<(String, Node)>,
    opt: Vec<(String, String, Option<String>)>,
    short: Vec<(String, String)>,
}

impl Node {
    fn get(&self, name: &str) -> Option<&Node> {
        self.sub.iter().find(|s| s.0 == name).map(|s| &s.1)
    }

    fn merge(&mut self, name: &str, new: Node) {
        match self.sub.iter_mut().find(|s| s.0 == name) {
            Some((_, old)) => {
                if !new.desc.is_empty() {
                    old.desc = new.desc;
                }
                if !new.gens.is_empty() {
                    old.gens = new.gens;
                }
                if !new.detail.is_empty() {
                    old.detail = new.detail;
                }
                if !new.usage.is_empty() {
                    old.usage = new.usage;
                }
                for (n, c) in new.sub {
                    old.merge(&n, c);
                }
                old.short.extend(new.short);
                for o in new.opt {
                    old.opt.retain(|x| x.0 != o.0);
                    old.opt.push(o);
                }
            }
            None => self.sub.push((name.into(), new)),
        }
    }
}

fn build(node: &mut Node, lines: &[(isize, &str)], i: &mut usize, depth: isize) {
    while *i < lines.len() && lines[*i].0 > depth {
        let (indent, text) = lines[*i];
        *i += 1;
        // `> text` and `= usage` describe the node they are indented under
        if let Some(t) = text.strip_prefix("> ") {
            node.detail = t.into();
            continue;
        }
        if let Some(t) = text.strip_prefix("= ") {
            node.usage = t.into();
            continue;
        }
        let (head, desc) = text.split_once(" : ").unwrap_or((text, ""));
        if let Some(t) = head.strip_prefix('!') {
            node.short.push((t.into(), desc.into()));
            continue;
        }
        let mut parts = head.split_whitespace();
        let names = parts.next().unwrap_or("");
        let gens: Vec<String> = parts
            .filter_map(|p| p.strip_prefix('@'))
            .map(String::from)
            .collect();
        if names.starts_with('-') {
            for n in names.split(',') {
                node.opt
                    .push((n.into(), desc.into(), gens.first().cloned()));
            }
            continue;
        }
        let mut child = Node {
            desc: desc.into(),
            gens,
            ..Default::default()
        };
        build(&mut child, lines, i, indent);
        for n in names.split(',') {
            node.merge(n, child.clone());
        }
    }
}

pub fn home() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap_or_default())
}

pub fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
        .join("nudge")
}

pub fn cache_dir() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".cache"))
        .join("nudge")
}

/// An item for a command or subcommand, carrying its documentation.
fn from_node(name: &str, node: &Node, path: &[String], kind: Kind, gens: &[(String, String)]) -> Item {
    let mut words: Vec<String> = path.to_vec();
    words.push(name.into());
    let usage = if node.usage.is_empty() {
        for g in &node.gens {
            words.push(placeholder(g, gens));
        }
        if node.gens.is_empty() && !node.sub.is_empty() {
            words.push("<command>".into());
        }
        if !node.opt.is_empty() {
            words.push("[options]".into());
        }
        words.join(" ")
    } else {
        node.usage.clone()
    };
    Item {
        detail: node.detail.clone(),
        usage,
        ..item(name, node.desc.clone(), kind)
    }
}

/// `<branch>`, or the choices themselves when the generator is a fixed list.
fn placeholder(gen: &str, gens: &[(String, String)]) -> String {
    let fixed = gens.iter().rev().find(|g| g.0 == gen).and_then(|g| {
        g.1.strip_prefix("printf '")?.strip_suffix("\\n'")
    });
    if let Some(list) = fixed {
        return list.replace("\\n", "|");
    }
    let word = match gen {
        "br" => "branch",
        "changed" | "files" => "file",
        "dirs" => "dir",
        "pkg" | "cpkg" | "aptpkg" | "instpkg" => "package",
        "none" => "value",
        o => o,
    };
    format!("<{word}>")
}

pub struct Specs {
    root: Node,
    gens: Vec<(String, String)>,
}

include!(concat!(env!("OUT_DIR"), "/bundled_specs.rs"));

impl Specs {
    pub fn load() -> Specs {
        let mut texts: Vec<String> = BUNDLED_SPECS.iter().map(|s| (*s).to_string()).collect();
        let mut user: Vec<PathBuf> = fs::read_dir(config_dir())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map_or(false, |x| x == "spec"))
            .collect();
        user.sort();
        texts.extend(user.iter().filter_map(|p| fs::read_to_string(p).ok()));
        let mut specs = Specs {
            root: Node::default(),
            gens: vec![],
        };
        for text in &texts {
            let mut lines = vec![];
            for l in text.lines() {
                let t = l.trim();
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                if let Some((n, c)) = l.strip_prefix('@').and_then(|r| r.split_once('=')) {
                    specs.gens.push((n.trim().into(), c.trim().into()));
                } else {
                    lines.push(((l.len() - l.trim_start().len()) as isize, t));
                }
            }
            let mut idx = 0;
            build(&mut specs.root, &lines, &mut idx, -1);
        }
        specs
    }

    /// Placeholder shown after a subcommand, such as <branch>.
    pub fn hint(&self, line: &str, name: &str) -> String {
        let mut here = &self.root;
        for w in tokenize(line).0.iter().filter(|w| !w.starts_with('-')) {
            if let Some(n) = here.get(w) {
                here = n;
            }
        }
        let Some(g) = here.get(name).and_then(|n| n.gens.first()) else {
            return String::new();
        };
        placeholder(g, &self.gens)
    }

    pub fn count(&self) -> usize {
        self.root.sub.len()
    }

    fn values(&self, gen: &str, cur: &str, prev: &str) -> Vec<Item> {
        match gen {
            "files" => return paths(cur, false),
            "dirs" => return paths(cur, true),
            "commands" => return commands(),
            _ => {}
        }
        let Some((_, cmd)) = self.gens.iter().rev().find(|g| g.0 == gen) else {
            return vec![];
        };
        let cmd = cmd.replace("{}", &format!("'{}'", unquote(prev).replace('\'', r"'\''")));
        cached(&cmd, 10, || run(&["sh", "-c", &cmd]))
            .lines()
            .filter_map(|l| {
                let (v, d) = l.trim().split_once('\t').unwrap_or((l.trim(), ""));
                let (kind, label) = match gen {
                    "br" if d == "current" => (Kind::Current, "Current branch"),
                    "br" if d.starts_with("refs/remotes/") => (Kind::Branch, "Remote branch"),
                    "br" if d.starts_with("refs/tags/") => (Kind::Branch, "Tag"),
                    "br" => (Kind::Branch, "Branch"),
                    "make" => (Kind::Target, "Make target"),
                    "changed" => (Kind::File, status(d)),
                    "ctr" | "pid" | "stash" | "pr" | "issue" => (Kind::Value, d),
                    other => (Kind::Value, label(other)),
                };
                (!v.is_empty()).then(|| Item {
                    enter: 2,
                    gen: gen.into(),
                    ..item(quote(v), label, kind)
                })
            })
            .collect()
    }

    /// Returns (length in chars of the token to replace, suggestions).
    pub fn suggest(&self, line: &str, fuzzy: bool) -> (usize, Vec<Item>) {
        let (mut words, open) = tokenize(line);
        let cur = if open {
            words.pop().unwrap_or_default()
        } else {
            String::new()
        };
        let (used, program) = (Usage::load(), command_of(line));
        let done = |cur: &str, mut items: Vec<Item>| {
            used.sort(&program, &mut items);
            (cur.chars().count(), rank(items, cur, fuzzy))
        };
        words = strip_prefixes(words);
        if cur.starts_with('$') {
            return done(
                &cur,
                env::vars_os()
                    .map(|(k, _)| item(format!("${}", k.to_string_lossy()), "", Kind::Var))
                    .collect(),
            );
        }
        if words
            .last()
            .map_or(false, |w| w.starts_with('<') || w.starts_with('>'))
        {
            return done(&cur, paths(&cur, false));
        }
        if words.is_empty() {
            if cur.contains('/') {
                return done(&cur, paths(&cur, false));
            }
            let mut all: Vec<Item> = self
                .root
                .sub
                .iter()
                .map(|(n, c)| from_node(n, c, &[], Kind::Cmd, &self.gens))
                .collect();
            if !cur.is_empty() {
                all.extend(commands());
            }
            return done(&cur, all);
        }
        let name = words[0].rsplit('/').next().unwrap_or("").to_string();
        let empty = Node::default();
        let mut here = self.root.get(&name).unwrap_or(&empty);
        let (mut path, mut pos, mut pending) = (vec![name], Vec::<&String>::new(), None::<&str>);
        for w in &words[1..] {
            if pending.take().is_some() {
                continue;
            }
            if w.starts_with('-') {
                pending = here
                    .opt
                    .iter()
                    .find(|o| &o.0 == w)
                    .and_then(|o| o.2.as_deref());
            } else if let (Some(next), true) = (here.get(w), pos.is_empty()) {
                here = next;
                path.push(w.clone());
            } else {
                pos.push(w);
            }
        }
        if let Some(gen) = pending {
            return done(&cur, self.values(gen, &cur, ""));
        }
        if let Some((flag, val)) = cur.split_once('=').filter(|_| cur.starts_with("--")) {
            let gen = here
                .opt
                .iter()
                .find(|o| o.0 == flag)
                .and_then(|o| o.2.as_deref())
                .unwrap_or("files");
            return done(val, self.values(gen, val, ""));
        }
        if cur.starts_with('-') {
            let mut flags: Vec<Item> = here
                .opt
                .iter()
                .map(|o| {
                    let mut usage = format!("{} {}", path.join(" "), o.0);
                    if let Some(g) = &o.2 {
                        usage = format!("{usage} {}", placeholder(g, &self.gens));
                    }
                    Item {
                        usage,
                        ..item(o.0.clone(), o.1.clone(), Kind::Flag)
                    }
                })
                .collect();
            let mut man = man_options(&path);
            if man.is_empty() {
                man = man_options(&path[..1]);
            }
            flags.extend(man);
            flags.retain(|f| !words.contains(&f.value));
            return done(&cur, flags);
        }
        let mut found: Vec<Item> = if pos.is_empty() {
            here.short
                .iter()
                .map(|(t, d)| item(t.clone(), d.clone(), Kind::Short))
                .chain(
                    here.sub
                        .iter()
                        .map(|(n, c)| from_node(n, c, &path, Kind::Sub, &self.gens)),
                )
                .collect()
        } else {
            vec![]
        };
        if !here.gens.is_empty() {
            let gen = &here.gens[pos.len().min(here.gens.len() - 1)];
            let repeat = pos.len() >= here.gens.len();
            found.extend(
                self.values(gen, &cur, pos.last().map_or("", |s| s.as_str()))
                    .into_iter()
                    .map(|i| Item {
                        enter: if repeat { i.enter.min(1) } else { i.enter },
                        ..i
                    }),
            );
        } else if here.sub.is_empty() && (!cur.is_empty() || self.root.get(&path[0]).is_some()) {
            found = paths(&cur, false);
        }
        done(&cur, found)
    }

    /// Fetches detailed multi-line documentation for the side popup card.
    pub fn rich_doc(&self, line: &str, item: &Item) -> String {
        let words = strip_prefixes(tokenize(line).0);
        let cmd = words
            .first()
            .and_then(|w| w.rsplit('/').next())
            .unwrap_or("")
            .to_string();
        let target = item.value.split('|').next().unwrap_or(&item.value).trim();

        // 1. For flags/options: extract the full multi-line block from the man page
        if matches!(item.kind, Kind::Flag) && !cmd.is_empty() {
            let mut path = vec![cmd.clone()];
            for w in words.iter().skip(1) {
                if !w.starts_with('-') && w != target {
                    path.push(w.clone());
                } else {
                    break;
                }
            }
            if let Some(block) =
                man_flag_detail(&path, target).or_else(|| man_flag_detail(&path[..1], target))
            {
                return block;
            }
        }

        // 2. For subcommands: extract DESCRIPTION from man <cmd>-<subcmd>
        if matches!(item.kind, Kind::Sub) && !cmd.is_empty() {
            let sub = target.split_whitespace().next().unwrap_or(target);
            return man_summary(&[cmd, sub.to_string()]).unwrap_or_default();
        }

        // 3. For top-level commands: extract DESCRIPTION from man <cmd>
        if matches!(item.kind, Kind::Cmd) {
            return man_summary(&[target.to_string()]).unwrap_or_default();
        }

        String::new()
    }

    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = self.root.sub.iter().map(|s| s.0.clone()).collect();
        out.sort();
        out
    }

}

/// Names what a generated value is.
fn label(gen: &str) -> &'static str {
    match gen {
        "remote" => "Remote",
        "pkg" | "cpkg" | "aptpkg" | "instpkg" => "Package",
        "exe" => "Executable",
        "launch" => "Launch file",
        "topic" => "Topic",
        "msg" | "srvtype" => "Message type",
        "rosnode" => "Node",
        "srv" => "Service",
        "param" => "Parameter",
        "action" => "Action",
        "iface" => "Interface",
        "bag" => "Bag",
        "img" => "Image",
        "vol" => "Volume",
        "net" => "Network",
        "pod" => "Pod",
        "kres" => "Resource",
        "unit" => "Unit",
        "proc" => "Process",
        "host" => "SSH host",
        "user" => "User",
        "group" => "Group",
        "npm" => "Script",
        "conda" => "Environment",
        "toolchain" => "Toolchain",
        "target" => "Target",
        "cargobin" => "Binary",
        "tmux" => "Session",
        "wf" => "Workflow",
        "theme" => "Theme",
        "icons" => "Icon style",
        _ => "",
    }
}

/// Turns a `git status --porcelain` code into a word.
fn status(code: &str) -> &'static str {
    match code.trim().chars().next() {
        Some('?') => "Untracked",
        Some('A') => "Added",
        Some('D') => "Deleted",
        Some('R') => "Renamed",
        _ => "Modified",
    }
}

/// The program being completed, ignoring `sudo`, variables and earlier pipeline parts.
pub fn command_of(line: &str) -> String {
    let words = strip_prefixes(tokenize(line).0);
    words
        .first()
        .and_then(|w| w.rsplit('/').next())
        .unwrap_or("")
        .to_string()
}

fn strip_prefixes(mut words: Vec<String>) -> Vec<String> {
    if let Some(i) = words
        .iter()
        .rposition(|w| w.chars().all(|c| ";|&".contains(c)))
    {
        words.drain(..=i);
    }
    while words.first().map_or(false, |w| {
        ["sudo", "time", "nohup", "env", "nice", "watch", "xargs", "exec"]
            .contains(&w.as_str())
            || w.contains('=')
    }) {
        words.remove(0);
        while words.first().map_or(false, |w| w.starts_with('-')) {
            words.remove(0);
        }
    }
    words
}

/// Splits into words and operators. The flag says whether the last word is still being typed.
pub fn tokenize(line: &str) -> (Vec<String>, bool) {
    let (mut out, mut cur) = (Vec::<String>::new(), String::new());
    let (mut quote, mut escaped) = (None::<char>, false);
    let op = |c: char| ";|&<>".contains(c);
    let mut prev_op = false;
    for c in line.chars() {
        if escaped {
            cur.push(c);
            escaped = false;
            continue;
        }
        if c == '\\' && quote != Some('\'') {
            cur.push(c);
            escaped = true;
            prev_op = false;
            continue;
        }
        if let Some(q) = quote {
            cur.push(c);
            if c == q {
                quote = None;
            }
            continue;
        }
        if c.is_whitespace() || op(c) {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            if op(c) {
                if prev_op {
                    out.last_mut().unwrap().push(c);
                } else {
                    out.push(c.to_string());
                }
            }
            prev_op = op(c);
            continue;
        }
        if c == '"' || c == '\'' {
            quote = Some(c);
        }
        cur.push(c);
        prev_op = false;
    }
    let open = !cur.is_empty();
    if open {
        out.push(cur);
    }
    (out, open)
}

pub fn unquote(s: &str) -> String {
    let s = s.strip_prefix(['"', '\'']).unwrap_or(s);
    let s = s.strip_suffix(['"', '\'']).unwrap_or(s);
    let (mut out, mut esc) = (String::new(), false);
    for c in s.chars() {
        if c == '\\' && !esc {
            esc = true;
        } else {
            out.push(c);
            esc = false;
        }
    }
    out
}

pub fn quote(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().filter(|c| !c.is_control()) {
        if " \"'$&;|<>()*?[]{}#`!^".contains(c) || (c == '~' && out.is_empty()) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn paths(cur: &str, dirs_only: bool) -> Vec<Item> {
    let raw = unquote(cur);
    let head = &raw[..raw.rfind('/').map_or(0, |i| i + 1)];
    let tail = &raw[head.len()..];
    let real = match head.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(if head.is_empty() { "." } else { head }),
    };
    let prefix = head
        .strip_prefix("~/")
        .map_or_else(|| quote(head), |r| format!("~/{}", quote(r)));
    let mut out: Vec<Item> = fs::read_dir(real)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let dir = e.path().is_dir();
            if (name.starts_with('.') && !tail.starts_with('.')) || (dirs_only && !dir) {
                return None;
            }
            let value = format!("{prefix}{}{}", quote(&name), if dir { "/" } else { "" });
            let found = item(value, "", if dir { Kind::Dir } else { Kind::File });
            Some(Item {
                enter: dirs_only as u8,
                ..found
            })
        })
        .collect();
    out.sort_by(|a, b| (a.kind != Kind::Dir, &a.value).cmp(&(b.kind != Kind::Dir, &b.value)));
    out
}

fn cached_commands() -> &'static [String] {
    static CMDS: OnceLock<Vec<String>> = OnceLock::new();
    CMDS.get_or_init(|| {
        let mut names: Vec<String> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names.dedup();
        names
    })
}

fn commands() -> Vec<Item> {
    cached_commands()
        .iter()
        .map(|n| item(quote(n), "", Kind::Cmd))
        .collect()
}

/// Best matches first: prefix, then substring, then (optionally) letters in order.
pub fn rank(items: Vec<Item>, cur: &str, fuzzy: bool) -> Vec<Item> {
    let query: Vec<char> = unquote(cur)
        .chars()
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let mut seen = HashSet::new();
    let exact = !cur.is_empty()
        && items
            .iter()
            .any(|i| i.value == cur || i.value.trim_end_matches(['/', '=']) == cur);
    let mut scored: Vec<(usize, Item)> = items
        .into_iter()
        .filter(|i| i.value != cur && seen.insert(i.value.clone()))
        .filter_map(|mut i| {
            if exact {
                i.enter = 0;
            }
            let v: Vec<char> = i.value.chars().map(|c| c.to_ascii_lowercase()).collect();
            let at = if query.is_empty() {
                Some(0)
            } else {
                v.windows(query.len()).position(|w| w == query)
            };
            let score = match at {
                Some(p) => {
                    i.hits = (p..p + query.len()).collect();
                    (p > 0) as usize
                }
                None if fuzzy && v.first() == query.first() => {
                    let mut from = 0;
                    for q in &query {
                        let p = from + v[from..].iter().position(|c| c == q)?;
                        i.hits.push(p);
                        from = p + 1;
                    }
                    2
                }
                None => return None,
            };
            Some((score, i))
        })
        .collect();
    scored.sort_by_key(|s| s.0);
    scored.into_iter().take(200).map(|s| s.1).collect()
}

fn run(argv: &[&str]) -> String {
    Command::new("timeout")
        .args(["-k", "1", "3"])
        .args(argv)
        .envs([
            ("MANWIDTH", "200"),
            ("MANPAGER", "cat"),
            ("GIT_OPTIONAL_LOCKS", "0"),
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn cached(key: &str, ttl: u64, make: impl FnOnce() -> String) -> String {
    let ctx = [
        "AMENT_PREFIX_PATH",
        "PATH",
        "ROS_DOMAIN_ID",
        "DOCKER_HOST",
        "KUBECONFIG",
    ]
    .map(|v| env::var(v).unwrap_or_default())
    .join("\0");
    let full = format!(
        "{key}\0{ctx}\0{}",
        env::current_dir().unwrap_or_default().display()
    );
    let hash = full
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let file = cache_dir().join(format!("{hash:x}"));
    let age = fs::metadata(&file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok());
    if age.map_or(false, |a| a < Duration::from_secs(ttl)) {
        if let Ok(v) = fs::read_to_string(&file) {
            return v;
        }
    }
    let value = make();
    use std::os::unix::fs::DirBuilderExt;
    let _ = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(cache_dir());
    let _ = fs::write(file, &value);
    value
}

/// Reads flags from man pages. The completed command is never executed.
fn man_options(path: &[String]) -> Vec<Item> {
    let safe = |p: &String| {
        p.starts_with(|c: char| c.is_ascii_alphanumeric())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.+-".contains(c))
    };
    if !path.iter().all(safe) {
        return vec![];
    }
    let page = path.join("-");
    let text = cached(&format!("man {page}"), 7 * 86400, || run(&["man", "--", &page]));
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for (n, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if line.len() - t.len() < 2 || !t.starts_with('-') {
            continue;
        }
        let (flags, desc) = t
            .split_once("  ")
            .unwrap_or((t, lines.get(n + 1).copied().unwrap_or("")));
        for word in flags.split([' ', ',', '=', '[', '|']) {
            if word.len() > 1
                && word.starts_with('-')
                && word != "--"
                && word
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '?')
            {
                out.push(item(word, desc.trim(), Kind::Flag));
            }
        }
    }
    out
}

fn man_flag_detail(path: &[String], flag: &str) -> Option<String> {
    let safe = |p: &String| {
        p.starts_with(|c: char| c.is_ascii_alphanumeric())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.+-".contains(c))
    };
    if path.is_empty() || !path.iter().all(safe) {
        return None;
    }
    let page = path.join("-");
    let text = cached(&format!("man {page}"), 7 * 86400, || run(&["man", "--", &page]));
    let lines: Vec<&str> = text.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if indent < 2 || !trimmed.starts_with('-') {
            continue;
        }
        let tokens: Vec<&str> = trimmed
            .split([' ', ',', '=', '[', '|', '<'])
            .filter(|w| !w.is_empty())
            .collect();
        if !tokens.contains(&flag) {
            continue;
        }
        let mut out = vec![trimmed.to_string()];
        for next in lines.iter().skip(idx + 1).take(12) {
            let nt = next.trim();
            if nt.is_empty() {
                if out.len() > 1 {
                    break;
                }
                continue;
            }
            let n_indent = next.len() - next.trim_start().len();
            if n_indent <= indent && nt.starts_with('-') {
                break;
            }
            if n_indent < indent {
                break;
            }
            out.push(nt.to_string());
        }
        return Some(out.join("\n"));
    }
    None
}

fn man_summary(path: &[String]) -> Option<String> {
    let safe = |p: &String| {
        p.starts_with(|c: char| c.is_ascii_alphanumeric())
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.+-".contains(c))
    };
    if path.is_empty() || !path.iter().all(safe) {
        return None;
    }
    let page = path.join("-");
    let text = cached(&format!("man {page}"), 7 * 86400, || run(&["man", "--", &page]));
    if text.is_empty() {
        return None;
    }
    let mut section = "";
    let mut desc_lines = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if !line.starts_with(' ')
            && !t.is_empty()
            && t.chars().all(|c| !c.is_ascii_lowercase())
        {
            section = t;
            continue;
        }
        if section == "DESCRIPTION" {
            if t.is_empty() {
                if !desc_lines.is_empty() {
                    break;
                }
                continue;
            }
            desc_lines.push(t);
            if desc_lines.len() >= 6 {
                break;
            }
        }
    }
    if desc_lines.is_empty() {
        None
    } else {
        Some(desc_lines.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(line: &str) -> Vec<String> {
        Specs::load()
            .suggest(line, true)
            .1
            .into_iter()
            .map(|i| i.value)
            .collect()
    }

    #[test]
    fn subcommands() {
        for l in [
            "git che",
            "ls | git che",
            "sudo -E git che",
            "A=1 git che",
            "git chk",
        ] {
            assert!(names(l).contains(&"checkout".to_string()), "{l}");
        }
        assert!(names("ros2 topic ").contains(&"echo".to_string()));
        assert!(names("docker compose ").contains(&"up".to_string()));
    }

    #[test]
    fn quoting() {
        assert_eq!(quote("a b;c"), r"a\ b\;c");
        assert_eq!(unquote(r"a\ b"), "a b");
        assert_eq!(tokenize("cat a\\ b | gr").0, ["cat", r"a\ b", "|", "gr"]);
    }
}

#[cfg(test)]
mod spec_files {
    use super::*;

    #[test]
    fn bundled_specs_are_well_formed() {
        let mut gens = std::collections::HashMap::new();
        for file in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/specs")).unwrap() {
            let path = file.unwrap().path();
            let mut entry_depth = 0;
            for (n, line) in fs::read_to_string(&path).unwrap().lines().enumerate() {
                let t = line.trim_start();
                let depth = line.len() - t.len();
                if let Some((name, cmd)) = line.strip_prefix('@').and_then(|r| r.split_once('=')) {
                    let (name, cmd) = (name.trim().to_string(), cmd.trim().to_string());
                    if let Some(old) = gens.insert(name.clone(), cmd.clone()) {
                        assert_eq!(old, cmd, "{path:?}: @{name} means two different things");
                    }
                } else if t.starts_with("> ") || t.starts_with("= ") {
                    assert!(depth > entry_depth, "{path:?}:{}: indent under its entry", n + 1);
                } else if !t.is_empty() && !t.starts_with(['-', '#', '!']) {
                    entry_depth = depth;
                }
            }
        }
    }

    #[test]
    fn subcommands_are_not_buried() {
        let specs = Specs::load();
        for (line, want) in [("terraform ", "apply"), ("terraform state ", "mv"), ("terraform workspace ", "select"), ("helm ", "history"), ("helm ", "push")] {
            let found = specs.suggest(line, false).1;
            assert!(found.iter().any(|i| i.value == want), "{line}{want}");
        }
    }
}
