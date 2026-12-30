mod config;
mod engine;
mod term;
mod ui;
use config::Config;
use engine::Specs;
use std::process::exit;

const HELP: &str = "nudge - terminal autocomplete
  nudge theme [dark|light|monokai]   show or change colours
  nudge config [option [value]]            options: theme icons rows width desc fuzzy
  nudge on | off                           toggle in this shell
  nudge setup [--remove]                   add to or remove from your shell
  nudge doctor                             check the setup
  nudge cache clear                        forget cached values
  nudge init bash|zsh                      print the shell integration
  nudge complete \"<line>\"                  list suggestions as text
  nudge version";

fn setup(remove: bool) {
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "nudge".into());
    for shell in ["bash", "zsh"] {
        let rc = engine::home().join(format!(".{shell}rc"));
        let Ok(text) = std::fs::read_to_string(&rc) else { continue };
        // also drops lines from earlier versions
        let mut new: String = text.lines().filter(|l| !l.ends_with("# nudge") && !l.contains("nudge/nudge.")).map(|l| format!("{l}\n")).collect();
        if !remove { new += &format!("eval \"$('{exe}' init {shell})\" # nudge\n") }
        match std::fs::write(&rc, new) {
            Ok(()) => println!("{} {}", if remove { "removed from" } else { "enabled in" }, rc.display()),
            Err(e) => eprintln!("nudge: {}: {e}", rc.display()),
        }
    }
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
        ["wrap", shell @ ("bash" | "zsh")] => exit(term::wrap(shell)),
        ["setup"] => setup(false),
        ["setup", "--remove"] => setup(true),
        ["complete", line] => {
            for i in Specs::load().suggest(line, Config::load().fuzzy).1 { println!("{}\t{}", i.value, i.desc) }
        }
        ["init", shell] => init(shell),
        ["theme"] => {
            let c = Config::load();
            for t in ["dark", "light", "monokai"] { println!("{} {t}", if t == c.theme { "*" } else { " " }) }
        }
        ["theme", name] => save("theme", name),
        ["config"] => { let c = Config::load(); for k in config::KEYS { println!("{k} = {}", c.get(k)) } }
        ["config", key] if config::KEYS.contains(key) => println!("{}", Config::load().get(key)),
        ["config", key, value] => save(key, value),
        ["cache", "clear"] => { let _ = std::fs::remove_dir_all(engine::cache_dir()); println!("cache cleared") }
        ["doctor"] => {
            println!("nudge {}\ncommands with specs: {}", env!("CARGO_PKG_VERSION"), Specs::load().count());
            println!("config: {}", engine::config_dir().display());
            for tool in ["man", "timeout", "git", "docker", "ros2"] {
                let found = std::env::var_os("PATH").map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(tool).is_file()));
                println!("{} {tool}", if found { "ok     " } else { "missing" });
            }
        }
        ["version" | "--version" | "-V"] => println!("nudge {}", env!("CARGO_PKG_VERSION")),
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        _ => { eprintln!("{HELP}"); exit(2) }
    }
}
