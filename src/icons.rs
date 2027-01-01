//! Which Nerd Font glyph and colour each suggestion gets.
//! The glyph says what is acted on; the colour says what the action does:
//! green creates, red removes, blue moves data, teal only looks.
use crate::engine::{Item, Kind};

pub type Rgb = (u8, u8, u8);
type Glyph = (&'static str, Rgb);

const PURPLE: Rgb = (187, 154, 247);
const BLUE: Rgb = (122, 184, 255);
const TEAL: Rgb = (86, 207, 186);
const GREEN: Rgb = (139, 213, 120);
const YELLOW: Rgb = (229, 192, 99);
const ORANGE: Rgb = (244, 150, 74);
const RED: Rgb = (242, 108, 108);
const PINK: Rgb = (236, 135, 192);
const GREY: Rgb = (168, 174, 186);

/// A top-level command, in its own brand colour.
fn command(name: &str) -> Glyph {
    match name {
        "git" => ("\u{e702}", (240, 100, 70)),
        "gh" => ("\u{ea84}", (225, 228, 235)),
        "docker" => ("\u{f0868}", (76, 170, 244)),
        "kubectl" => ("\u{f10fe}", (104, 144, 240)),
        "cargo" | "rustup" | "rustc" => ("\u{e7a8}", (226, 144, 96)),
        "python" | "python3" | "pip" | "pip3" | "pytest" => ("\u{e73c}", (106, 171, 224)),
        "uv" => ("\u{f140b}", PINK),
        "ruff" => ("\u{f00e2}", YELLOW),
        "conda" => ("\u{e73c}", GREEN),
        "npm" => ("\u{e71e}", (226, 92, 92)),
        "node" => ("\u{f0399}", GREEN),
        "ros2" => ("\u{f06a9}", (130, 170, 255)),
        "colcon" => ("\u{f1323}", (130, 170, 255)),
        "nudge" => ("\u{f140b}", BLUE),
        "make" | "cmake" => ("\u{f08ea}", ORANGE),
        "gcc" => ("\u{f0671}", BLUE),
        "g++" => ("\u{f0672}", BLUE),
        "code" => ("\u{ec29}", BLUE),
        "vim" | "nvim" => ("\u{e62b}", GREEN),
        "nano" => ("\u{f11e7}", PURPLE),
        "apt" | "apt-get" | "dpkg" => ("\u{e77d}", (226, 80, 130)),
        "systemctl" => ("\u{f08d6}", GREY),
        "journalctl" => ("\u{f021a}", GREY),
        "tmux" => ("\u{ebc8}", GREEN),
        "go" => ("\u{f07d3}", TEAL),
        "ollama" => ("\u{f167a}", GREY),
        "ssh-keygen" => ("\u{f030b}", YELLOW),
        "ffmpeg" => ("\u{f0567}", GREEN),
        "openssl" => ("\u{f0124}", RED),
        "ssh" => ("\u{f08a9}", TEAL),
        "scp" | "rsync" => ("\u{f04e1}", BLUE),
        "curl" | "wget" => ("\u{f01da}", BLUE),
        "ping" | "ip" | "ss" => ("\u{f0317}", TEAL),
        "cd" | "pushd" => ("\u{eaf7}", YELLOW),
        "mkdir" => ("\u{f0257}", GREEN),
        "rmdir" => ("\u{f0258}", RED),
        "ls" => ("\u{f0279}", TEAL),
        "cp" => ("\u{f018f}", BLUE),
        "mv" => ("\u{f0ab9}", ORANGE),
        "rm" => ("\u{f0a79}", RED),
        "ln" => ("\u{f0339}", BLUE),
        "cat" | "less" | "head" | "tail" => ("\u{f0219}", GREY),
        "grep" | "find" => ("\u{f0349}", TEAL),
        "sed" | "awk" => ("\u{f0451}", PINK),
        "sort" | "uniq" => ("\u{f04ba}", GREY),
        "wc" => ("\u{f0199}", GREY),
        "tar" | "zip" | "unzip" => ("\u{f05c4}", YELLOW),
        "chmod" => ("\u{f099d}", ORANGE),
        "chown" | "chgrp" => ("\u{f000b}", ORANGE),
        "df" | "du" => ("\u{f012b}", TEAL),
        "free" => ("\u{f035b}", TEAL),
        "top" | "htop" | "ps" => ("\u{f012a}", GREEN),
        "kill" | "pkill" | "killall" => ("\u{f068c}", RED),
        "man" | "which" | "type" => ("\u{f02d7}", TEAL),
        "sudo" => ("\u{f088f}", ORANGE),
        _ => ("\u{ea85}", PURPLE),
    }
}

/// A subcommand. Command-specific meanings win over the shared verbs.
fn sub(cmd: &str, name: &str) -> Glyph {
    let special = match (cmd, name) {
        ("git", "commit") => ("\u{eafc}", GREEN),
        ("git", "add") => ("\u{eadc}", GREEN),
        ("git", "checkout" | "switch") => ("\u{e725}", PURPLE),
        ("git", "branch") => ("\u{e725}", TEAL),
        ("git", "merge") => ("\u{eafe}", PURPLE),
        ("git", "rebase") => ("\u{eafd}", ORANGE),
        ("git", "cherry-pick") => ("\u{f1042}", PINK),
        ("git", "stash") => ("\u{ec26}", YELLOW),
        ("git", "push") => ("\u{eb41}", BLUE),
        ("git", "pull") => ("\u{eb40}", BLUE),
        ("git", "fetch") => ("\u{ec1d}", BLUE),
        ("git", "clone") => ("\u{eb3e}", BLUE),
        ("git", "tag") => ("\u{ea66}", YELLOW),
        ("git", "remote") => ("\u{ebaa}", BLUE),
        ("git", "blame") => ("\u{f0016}", TEAL),
        ("git", "bisect") => ("\u{f0349}", ORANGE),
        ("git", "submodule") => ("\u{ea63}", PURPLE),
        ("git", "worktree") => ("\u{f0645}", PURPLE),
        ("git", "gc") => ("\u{f013b}", ORANGE),
        ("git", "grep") => ("\u{f0349}", TEAL),
        ("git", "revert") => ("\u{f054d}", ORANGE),
        ("gh", "pr") => ("\u{ea64}", GREEN),
        ("gh", "issue") => ("\u{eb0c}", YELLOW),
        ("gh", "repo") => ("\u{ea62}", BLUE),
        ("gh", "run" | "workflow") => ("\u{eaff}", PURPLE),
        ("gh", "release") => ("\u{ea66}", GREEN),
        ("gh", "auth") => ("\u{eb11}", YELLOW),
        ("gh", "browse") => ("\u{f0ac}", BLUE),
        ("gh", "gist") => ("\u{f1c9}", TEAL),
        ("gh", "api") => ("\u{f1e6}", GREEN),
        ("gh", "extension") => ("\u{f12e}", PURPLE),
        ("gh", "alias") => ("\u{f02b}", YELLOW),
        ("docker", "images") => ("\u{f0328}", TEAL),
        ("docker", "compose") => ("\u{f0f58}", PURPLE),
        ("cargo", "clippy") => ("\u{f03e2}", YELLOW),
        ("cargo", "fmt") => ("\u{f0262}", PINK),
        ("cargo", "tree") => ("\u{f04fe}", TEAL),
        ("cargo", "bench") => ("\u{f0093}", YELLOW),
        ("cargo", "metadata") => ("\u{f0493}", TEAL),
        ("cargo", "locate-project") => ("\u{f07c}", BLUE),
        ("cargo", "verify-project") => ("\u{f00c}", GREEN),
        ("cargo", "generate-lockfile") => ("\u{f023}", YELLOW),
        ("cargo", "rustc") => ("\u{f121}", ORANGE),
        ("cargo", "rustdoc") => ("\u{f02d}", BLUE),
        ("cargo", "rustup") => ("\u{f0ec}", PURPLE),
        ("cargo", "override") => ("\u{f1de}", YELLOW),
        ("cargo", "which") => ("\u{f002}", TEAL),
        ("cargo", "self") => ("\u{f013}", PURPLE),
        ("cargo", "rust-analyzer") => ("\u{f1b3}", ORANGE),
        ("ros2", "wtf") => ("\u{f059}", YELLOW),
        ("nudge", "learn") => ("\u{f0474}", GREEN),
        ("nudge", "forget") => ("\u{f01fe}", RED),
        ("nudge", "init") => ("\u{f06a5}", TEAL),
        ("nudge", "complete") => ("\u{f13b8}", TEAL),
        ("nudge", "dark") => ("\u{f0594}", PURPLE),
        ("nudge", "light") => ("\u{f05a8}", YELLOW),
        ("nudge", "monokai") => ("\u{f03d8}", PINK),
        ("nudge", "transparent") => ("\u{f1853}", GREY),
        ("nudge", "nerd" | "badge" | "ascii" | "none") => ("\u{f0831}", PINK),
        ("nudge", "bash" | "zsh") => ("\u{ebca}", GREEN),
        ("nudge", "on") => ("\u{f205}", GREEN),
        ("nudge", "off") => ("\u{f204}", RED),
        ("nudge", "cache") => ("\u{f01bc}", YELLOW),
        _ => ("", PURPLE),
    };
    if !special.0.is_empty() {
        return special;
    }
    match name {
        "add" => ("\u{f0417}", GREEN),
        "create" | "new" | "init" => ("\u{f0416}", GREEN),
        "start" | "up" | "enable" | "run" | "play" => ("\u{eb2c}", GREEN),
        "exec" | "call" | "send_goal" => ("\u{ead3}", GREEN),
        "install" => ("\u{f03d4}", GREEN),
        "stop" | "down" | "disable" => ("\u{ead7}", RED),
        "restart" | "reload" | "daemon-reload" | "rerun" => ("\u{f0709}", ORANGE),
        "rm" | "rmi" | "remove" | "delete" | "drop" | "purge" | "prune" | "autoremove"
        | "uninstall" => ("\u{f0a79}", RED),
        "kill" | "kill-session" => ("\u{f068c}", RED),
        "clean" | "clear" => ("\u{f00e2}", RED),
        "reset" | "restore" => ("\u{f099b}", ORANGE),
        "close" => ("\u{f0159}", RED),
        "reopen" => ("\u{f0450}", GREEN),
        "push" | "publish" | "upload" => ("\u{f0552}", BLUE),
        "pull" | "download" | "fetch" => ("\u{f01da}", BLUE),
        "sync" | "update" | "upgrade" | "refresh" => ("\u{f04e6}", BLUE),
        "clone" | "cp" => ("\u{f018f}", BLUE),
        "status" | "info" | "show" | "describe" | "view" | "stats" => ("\u{f02fc}", TEAL),
        "list" | "ls" | "ps" | "list-units" | "list-timers" | "packages" => {
            ("\u{f0279}", TEAL)
        }
        "log" | "logs" => ("\u{ea82}", TEAL),
        "diff" => ("\u{eae1}", TEAL),
        "search" | "find" => ("\u{f0349}", TEAL),
        "inspect" => ("\u{f1276}", TEAL),
        "df" => ("\u{f012b}", TEAL),
        "pin" => ("\u{f0403}", YELLOW),
        "check" | "checks" | "doctor" => ("\u{f04d9}", TEAL),
        "test" | "pytest" | "test-result" => ("\u{f0093}", YELLOW),
        "build" => ("\u{f08ea}", ORANGE),
        "compose" => ("\u{f0f58}", PURPLE),
        "setup" => ("\u{f05b7}", ORANGE),
        "config" | "set" | "default" => ("\u{f0493}", GREY),
        "theme" => ("\u{f03d8}", PINK),
        "icons" => ("\u{f0831}", PINK),
        "rows,width" | "rows" | "width" => ("\u{f062e}", GREY),
        "desc" | "fuzzy" => ("\u{f0521}", GREY),
        "help" => ("\u{f02d7}", TEAL),
        "version" => ("\u{f04f9}", GREY),
        "cache" => ("\u{f01bc}", YELLOW),
        "activate" => ("\u{f0425}", GREEN),
        "deactivate" => ("\u{f0425}", RED),
        "login" => ("\u{f0342}", GREEN),
        "logout" => ("\u{f0343}", RED),
        "lock" => ("\u{f033e}", YELLOW),
        "venv" | "env" => ("\u{f01a7}", GREEN),
        "python" => ("\u{e73c}", BLUE),
        "pip" | "tool" | "freeze" => ("\u{f03d6}", PURPLE),
        "fmt" | "format" => ("\u{f0262}", PINK),
        "doc" => ("\u{f14f7}", BLUE),
        "launch" => ("\u{f14de}", ORANGE),
        "topic" => ("\u{f0003}", TEAL),
        "node" => ("\u{f02d9}", GREEN),
        "service" => ("\u{f04e1}", BLUE),
        "param" => ("\u{f062e}", YELLOW),
        "action" => ("\u{f070e}", ORANGE),
        "interface" | "msg" | "proto" => ("\u{f0169}", PINK),
        "pkg" | "package" => ("\u{f03d6}", PURPLE),
        "bag" | "record" => ("\u{f0ec2}", RED),
        "daemon" => ("\u{f08d6}", GREY),
        "echo" => ("\u{f0208}", TEAL),
        "hz" | "bw" => ("\u{f04c5}", TEAL),
        "type" | "xml" | "prefix" | "executables" => ("\u{f0831}", TEAL),
        "pub" => ("\u{f048a}", BLUE),
        "get" => ("\u{f0208}", TEAL),
        "dump" => ("\u{f0207}", BLUE),
        "load" | "apply" => ("\u{f02fa}", GREEN),
        "pop" => ("\u{f06c3}", GREEN),
        "graph" => ("\u{f1049}", PURPLE),
        "volume" => ("\u{f02ca}", YELLOW),
        "network" | "addr" | "link" | "route" | "neigh" => ("\u{f0317}", TEAL),
        "system" => ("\u{f0379}", GREY),
        "toolchain" => ("\u{f1064}", ORANGE),
        "target" => ("\u{f04fe}", ORANGE),
        "component" => ("\u{f0431}", PURPLE),
        "cat" => ("\u{f0219}", GREY),
        "attach" => ("\u{f03e2}", GREEN),
        "watch" => ("\u{f0208}", YELLOW),
        "ci" => ("\u{f03d4}", GREEN),
        "checkout" => ("\u{e725}", PURPLE),
        "merge" => ("\u{eafe}", PURPLE),
        _ => ("\u{ea8c}", PURPLE),
    }
}

fn flag(name: &str) -> Glyph {
    match name {
        "-h" | "--help" => ("\u{f02d7}", TEAL),
        "--version" => ("\u{f04f9}", GREY),
        "-f" | "--force" | "--force-with-lease" | "--hard" => ("\u{f0026}", ORANGE),
        "-v" | "--verbose" => ("\u{f09aa}", GREY),
        "-n" | "--dry-run" => ("\u{f0208}", TEAL),
        "-o" | "--output" => ("\u{f0207}", BLUE),
        _ => ("\u{f024}", BLUE),
    }
}

/// A generated value, told apart by the generator that produced it.
fn value(item: &Item) -> Glyph {
    match (item.gen.as_str(), item.desc.as_str()) {
        ("br", "Current branch") => ("\u{f05e0}", GREEN),
        ("br", "Remote branch") => ("\u{ebaa}", BLUE),
        ("br", "Tag") => ("\u{ea66}", YELLOW),
        ("br", _) => ("\u{e725}", ORANGE),
        ("remote", _) => ("\u{ebaa}", BLUE),
        ("stash", _) => ("\u{ec26}", YELLOW),
        ("pr", _) => ("\u{ea64}", GREEN),
        ("issue", _) => ("\u{eb0c}", YELLOW),
        ("wf", _) => ("\u{eaff}", PURPLE),
        ("ctr", d) if d.starts_with("Up") => ("\u{f01a7}", GREEN),
        ("ctr", _) => ("\u{f01a7}", GREY),
        ("img", _) => ("\u{f0328}", BLUE),
        ("vol", _) => ("\u{f02ca}", YELLOW),
        ("net", _) => ("\u{f0317}", TEAL),
        ("pod", _) => ("\u{f01a7}", BLUE),
        ("kres", _) => ("\u{f10fe}", BLUE),
        ("pkg" | "cpkg" | "aptpkg" | "instpkg", _) => ("\u{f03d6}", PURPLE),
        ("exe" | "cargobin", _) => ("\u{eb2c}", GREEN),
        ("launch", _) => ("\u{f14de}", ORANGE),
        ("topic", _) => ("\u{f0003}", TEAL),
        ("rosnode", _) => ("\u{f02d9}", GREEN),
        ("srv" | "srvtype", _) => ("\u{f04e1}", BLUE),
        ("param", _) => ("\u{f062e}", YELLOW),
        ("action", _) => ("\u{f070e}", ORANGE),
        ("msg" | "iface", _) => ("\u{f0169}", PINK),
        ("bag", _) => ("\u{f0ec2}", RED),
        ("make", _) => ("\u{f04fe}", ORANGE),
        ("npm", _) => ("\u{e71e}", RED),
        ("conda", _) => ("\u{e73c}", GREEN),
        ("toolchain", _) => ("\u{f1064}", ORANGE),
        ("target", _) => ("\u{f04fe}", ORANGE),
        ("unit", _) => ("\u{f0493}", GREY),
        ("pid" | "proc", _) => ("\u{f061a}", GREEN),
        ("host", _) => ("\u{f048b}", TEAL),
        ("user", _) => ("\u{f0004}", BLUE),
        ("group", _) => ("\u{f0849}", BLUE),
        ("tmux", _) => ("\u{ebc8}", GREEN),
        ("commands", _) => command(&item.value),
        ("theme", _) => ("\u{f03d8}", PINK),
        ("icons", _) => ("\u{f0831}", PINK),
        ("toggle", _) if item.value == "on" => ("\u{f205}", GREEN),
        ("toggle", _) => ("\u{f204}", RED),
        _ => ("\u{ea95}", TEAL),
    }
}

fn changed(status: &str) -> Glyph {
    match status {
        "Untracked" | "Added" => ("\u{eadc}", GREEN),
        "Deleted" => ("\u{eadf}", RED),
        "Renamed" => ("\u{eae0}", BLUE),
        _ => ("\u{eade}", YELLOW),
    }
}

fn dir(name: &str) -> Glyph {
    match name {
        ".git" => ("\u{e5fb}", ORANGE),
        ".github" => ("\u{e5fd}", GREY),
        "node_modules" => ("\u{e5fa}", RED),
        ".config" | "config" => ("\u{e5fc}", GREY),
        "src" => ("\u{eaf7}", GREEN),
        "docs" | "doc" => ("\u{ebdf}", BLUE),
        "test" | "tests" => ("\u{f0093}", YELLOW),
        "target" | "build" | "dist" => ("\u{ea83}", GREY),
        _ => ("\u{ea83}", YELLOW),
    }
}

fn file(name: &str) -> Glyph {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "dockerfile" | "docker-compose.yml" | "compose.yaml" => return ("\u{f0868}", BLUE),
        "makefile" | "cmakelists.txt" => return ("\u{f08ea}", ORANGE),
        "cargo.toml" | "cargo.lock" => return ("\u{e7a8}", ORANGE),
        "package.json" | "package-lock.json" => return ("\u{e71e}", RED),
        ".gitignore" | ".gitattributes" | ".gitmodules" => return ("\u{e702}", ORANGE),
        "license" => return ("\u{f0124}", YELLOW),
        _ => {}
    }
    match lower.rsplit_once('.').map_or("", |p| p.1) {
        "rs" => ("\u{e7a8}", ORANGE),
        "py" | "ipynb" => ("\u{e73c}", BLUE),
        "js" | "mjs" | "cjs" => ("\u{f031e}", YELLOW),
        "ts" => ("\u{f06e6}", BLUE),
        "jsx" | "tsx" => ("\u{f0708}", TEAL),
        "c" | "h" => ("\u{f0671}", BLUE),
        "cpp" | "cc" | "hpp" => ("\u{f0672}", BLUE),
        "go" => ("\u{f07d3}", TEAL),
        "java" => ("\u{f0b37}", RED),
        "lua" => ("\u{f08b1}", BLUE),
        "html" => ("\u{f031d}", ORANGE),
        "css" => ("\u{f031c}", BLUE),
        "md" => ("\u{f0354}", GREY),
        "json" => ("\u{eb0f}", YELLOW),
        "toml" | "yaml" | "yml" | "ini" | "conf" | "env" | "spec" => ("\u{f0493}", GREY),
        "xml" | "urdf" | "xacro" | "sdf" => ("\u{f05c0}", ORANGE),
        "sh" | "bash" | "zsh" => ("\u{ebca}", GREEN),
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" => ("\u{f021f}", PINK),
        "pdf" => ("\u{f0226}", RED),
        "zip" | "tar" | "gz" | "xz" | "zst" => ("\u{f05c4}", YELLOW),
        "deb" => ("\u{e77d}", PINK),
        "lock" => ("\u{f033e}", GREY),
        "txt" | "log" => ("\u{f0219}", GREY),
        _ => ("\u{ea7b}", GREY),
    }
}

/// `set` is the `icons` option: nerd, badge or ascii.
pub fn pick(cmd: &str, item: &Item, set: &str) -> Glyph {
    let name = item.value.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let (nerd, color) = match item.kind {
        Kind::Cmd => command(&item.value),
        Kind::Sub => sub(cmd, &item.value),
        Kind::Flag => flag(&item.value),
        Kind::Short => ("\u{f140b}", YELLOW),
        Kind::File if item.gen == "changed" => changed(&item.desc),
        Kind::File => file(name),
        Kind::Dir => dir(name),
        Kind::Var => ("\u{ea88}", TEAL),
        Kind::Branch | Kind::Current | Kind::Value | Kind::Target => value(item),
    };
    let (unicode, ascii) = match item.kind {
        Kind::Cmd | Kind::Sub => ("⬡", "$"),
        Kind::Flag => ("◈", "?"),
        Kind::Short => ("ϟ", "!"),
        Kind::File => ("≡", "f"),
        Kind::Dir => ("▸", "d"),
        Kind::Branch => ("⎇", "b"),
        Kind::Current => ("★", "*"),
        Kind::Target => ("◎", "t"),
        Kind::Value => ("●", "v"),
        Kind::Var => ("$", "$"),
    };
    match set {
        "nerd" => (nerd, color),
        "ascii" => (ascii, color),
        _ => (unicode, color),
    }
}
