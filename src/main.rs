mod config;
mod danger;
mod lint;
mod engine;
mod icons;
mod learn;
mod usage;
mod term;
mod ui;
use config::Config;
use engine::Specs;
use std::process::exit;

const HELP: &str = "nudge - terminal autocomplete
  nudge theme [name]                       dark, light, monokai, transparent
  nudge icons [nerd|badge|ascii|none]      icon style
  nudge config [option [value]]            options: theme icons rows width desc fuzzy
  nudge on | off                           toggle in this shell
  nudge setup [--remove]                   add to or remove from your shell
  nudge doctor                             check the setup
  nudge learn [--deep] <command>...        build a spec from --help
  nudge forget                             reset usage ranking
  nudge lint <file.spec>...                check specs before sharing
  nudge cache clear                        forget cached values
  nudge init bash|zsh|fish                 print the shell integration
  nudge complete \"<line>\"                  list suggestions as text
  nudge version";

  fn display_logo() {
      let ver = env!("CARGO_PKG_VERSION");
      let use_nerd = Config::load().icons == "nerd";
  
      let card = "\x1b[48;2;30;31;36m";
      let cap = "\x1b[38;2;30;31;36m";
      let white = "\x1b[38;2;245;245;247m";
      let blue = "\x1b[38;2;56;178;255m";
      let title = "\x1b[1;38;2;245;245;247m";
      let ver_c = "\x1b[1;38;2;56;178;255m";
      let dim = "\x1b[38;2;142;142;147m";
      let rst = "\x1b[0m";
  
      let pill = if use_nerd {
          format!("{blue}██████{rst}")
      } else {
          format!("{blue}▄▄▄▄▄▄▄▄{rst}")
      };
  
      let url = concat!("https://", "scinolimits.github.io/Nudge");
  
      println!();
      println!("  {cap}▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄{rst}");
      println!("  {card}                      {rst}");
      println!("  {card}     {white}▀█▄{rst}{card}              {rst}");
      println!("  {card}       {white}▀█▄{rst}{card}            {rst}   {title}Nudge{rst} {ver_c}v{ver}{rst}");
      println!("  {card}         {white}▀█{rst}{card} {pill}{card}  {rst}   {dim}Popup autocomplete for bash, zsh & fish{rst}");
      println!("  {card}       {white}▄█▀{rst}{card}            {rst}   {dim}{url}{rst}");
      println!("  {card}     {white}▄█▀{rst}{card}              {rst}");
      println!("  {card}                      {rst}");
      println!("  {cap}▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀{rst}");
      println!();
  }


fn setup(remove: bool) {
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "nudge".into());
    // bash and zsh files are only edited if present; fish may not have one yet
    let fish = engine::config_dir().with_file_name("fish");
    let shells = [
        (engine::home().join(".bashrc"), format!("eval \"$('{exe}' init bash)\" # nudge\n"), false),
        (engine::home().join(".zshrc"), format!("eval \"$('{exe}' init zsh)\" # nudge\n"), false),
        (fish.join("config.fish"), format!("'{exe}' init fish | source # nudge\n"), fish.is_dir()),
    ];
    for (rc, line, create) in shells {
        let text = match std::fs::read_to_string(&rc) {
            Ok(text) => text,
            Err(_) if create && !remove => String::new(),
            Err(_) => continue,
        };
        // also drops lines from earlier versions
        let mut new: String = text.lines().filter(|l| !l.ends_with("# nudge") && !l.contains("nudge/nudge.")).map(|l| format!("{l}\n")).collect();
        if !remove { new += &line }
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
        "fish" => include_str!("../shell/nudge.fish"),
        _ => { eprintln!("usage: nudge init bash|zsh|fish"); exit(2) }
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
        ["wrap", shell @ ("bash" | "zsh" | "fish")] => exit(term::wrap(shell)),
        ["setup"] => setup(false),
        ["setup", "--remove"] => setup(true),
        ["complete", line] => {
            for i in Specs::load().suggest(line, Config::load().fuzzy).1 { println!("{}\t{}", i.value, i.desc) }
        }
        ["init", shell] => init(shell),
        ["lint", files @ ..] if !files.is_empty() => {
            if !lint::run(files) { exit(1) }
        }
        ["learn", rest @ ..] if !rest.is_empty() => {
            let deep = rest.contains(&"--deep");
            for cmd in rest.iter().filter(|a| **a != "--deep") {
                match learn::learn(cmd, deep) {
                    Ok(done) => println!("{done}"),
                    Err(e) => eprintln!("nudge: {e}"),
                }
            }
        }
        ["forget"] => { let _ = std::fs::remove_file(usage::path()); println!("usage ranking reset") }
        ["theme"] => {
            let c = Config::load();
            for t in ["dark", "light", "monokai", "transparent"] { println!("{} {t}", if t == c.theme { "*" } else { " " }) }
        }
        ["theme", name] => save("theme", name),
        ["icons"] => println!("{}", Config::load().icons),
        ["icons", name] => save("icons", name),
        ["config"] => { let c = Config::load(); for k in config::KEYS { println!("{k} = {}", c.get(k)) } }
        ["config", key] if config::KEYS.contains(key) => println!("{}", Config::load().get(key)),
        ["config", key, value] => save(key, value),
        ["cache", "clear"] => { let _ = std::fs::remove_dir_all(engine::cache_dir()); println!("cache cleared") }
        ["doctor"] => {
            let specs = Specs::load();
            let in_path = |tool: &str| {
                std::env::var_os("PATH")
                    .map_or(false, |p| std::env::split_paths(&p).any(|d| d.join(tool).is_file()))
            };

            display_logo();
            println!("Config : {}", engine::config_dir().display());
            println!("Specs  : {} loaded", specs.count());

            println!("\nSystem dependencies:");
            for (tool, note) in [("man", "flag fallback & docs"), ("timeout", "generator safety")] {
                let status = if in_path(tool) { "\x1b[32m✓ ok\x1b[0m     " } else { "\x1b[31m✗ missing\x1b[0m" };
                println!("  {status}  {tool:<10} ({note})");
            }

            let mut installed = Vec::new();
            let mut missing = Vec::new();
            for name in specs.names() {
                if in_path(&name) || ["cd", "pushd", "type"].contains(&name.as_str()) {
                    installed.push(name);
                } else {
                    missing.push(name);
                }
            }

            println!("\nAvailable spec commands ({}/{}):", installed.len(), specs.count());
            for row in installed.chunks(6) {
                let formatted: Vec<String> = row.iter().map(|s| format!("{s:<13}")).collect();
                println!("  {}", formatted.join(""));
            }

            if !missing.is_empty() {
                println!("\nNot installed on system ({}):", missing.len());
                println!("  {}", missing.join(", "));
            }
        }
        ["version" | "--version" | "-V"] => display_logo(),
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        _ => { eprintln!("{HELP}"); exit(2) }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn spec_lists_every_command_in_help() {
        let listed = crate::engine::Specs::load().suggest("nudge ", false).1;
        for line in super::HELP.lines().filter_map(|l| l.strip_prefix("  nudge ")) {
            let name = line.split(' ').next().unwrap_or("");
            assert!(listed.iter().any(|i| i.value == name), "nudge.spec is missing `{name}`");
        }
    }
}
