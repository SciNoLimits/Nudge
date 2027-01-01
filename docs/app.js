/* ==========================================================================
   Nudge Product Website — Interactive Terminal, Themes, Specs & Downloads
   Data mirrors specs/*.spec and src/ui.rs
   ========================================================================== */

(() => {
  "use strict";

  const BADGE_COLORS = {
    cmd: "rgb(177, 128, 215)",
    sub: "rgb(177, 128, 215)",
    flag: "rgb(117, 190, 255)",
    short: "rgb(238, 157, 40)",
    file: "rgb(117, 190, 255)",
    dir: "rgb(220, 182, 122)",
    branch: "rgb(241, 76, 76)",
    current: "rgb(204, 167, 0)",
    target: "rgb(244, 135, 113)",
    value: "rgb(78, 201, 176)",
    var: "rgb(78, 201, 176)",
  };

  const KIND_LABELS = {
    cmd: "Command",
    sub: "Subcommand",
    flag: "Option / Flag",
    short: "Snippet",
    file: "File",
    dir: "Directory",
    branch: "Git Branch",
    current: "Active Branch",
    target: "Build Target",
    value: "Argument",
    var: "Env Variable",
  };

  const BADGE_GLYPHS = {
    cmd: "⬡",
    sub: "⬡",
    flag: "◈",
    short: "ϟ",
    file: "≡",
    dir: "▸",
    branch: "⎇",
    current: "★",
    target: "◎",
    value: "●",
    var: "$",
  };

  const ASCII_GLYPHS = {
    cmd: "$",
    sub: "$",
    flag: "?",
    short: "!",
    file: "f",
    dir: "d",
    branch: "b",
    current: "*",
    target: "t",
    value: "v",
    var: "$",
  };

  // Clean vector approximations of the bundled Nerd Font glyphs (so browsers
  // without a Nerd Font installed still render crisp shapes with zero tofu).
  const NERD_SVGS = {
    cmd: '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M8 1.8 13.4 4.9v6.2L8 14.2 2.6 11.1V4.9z"/></svg>',
    sub: '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M8 1.8 13.4 4.9v6.2L8 14.2 2.6 11.1V4.9z"/></svg>',
    flag: '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 2.5v11M3.5 3h8l-1.8 3 1.8 3h-8"/></svg>',
    short:
      '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M9.2 1.8 4 8.7h4L6.8 14.2 12 7.3H8z"/></svg>',
    branch:
      '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="5" cy="3.5" r="1.5"/><circle cx="11" cy="5.5" r="1.5"/><circle cx="5" cy="12.5" r="1.5"/><path d="M5 5v6M11 7c0 2.5-2.5 3.5-6 3.5"/></svg>',
    current:
      '<svg width="13" height="13" viewBox="0 0 16 16" fill="currentColor"><path d="M8 1.8l1.9 3.9 4.3.6-3.1 3 .7 4.3L8 11.6l-3.8 2 .7-4.3-3.1-3 4.3-.6z"/></svg>',
    value:
      '<svg width="13" height="13" viewBox="0 0 16 16" fill="currentColor"><circle cx="8" cy="8" r="3.2"/></svg>',
    file: '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M4 2h5.2L12 4.8V14H4z"/></svg>',
    dir: '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M2.2 4h4l1.4 1.6h6.2V12.5H2.2z"/></svg>',
  };

  // Authentic sample completions grounded directly in specs/*.spec
  const COMPLETIONS = {
    "": [
      {
        value: "git",
        kind: "cmd",
        desc: "Version control",
        detail: "Manage repositories, branches, commits, remotes, and stashes.",
        usage: "git <subcommand> [options]",
      },
      {
        value: "docker",
        kind: "cmd",
        desc: "Containers",
        detail:
          "Run containers, inspect logs, build images, and orchestrate Compose stacks.",
        usage: "docker <subcommand> [options]",
      },
      {
        value: "ros2",
        kind: "cmd",
        desc: "ROS 2",
        detail:
          "Launch nodes, inspect live topics, services, parameters, and record bags.",
        usage: "ros2 <verb> [args]",
      },
      {
        value: "cargo",
        kind: "cmd",
        desc: "Rust package manager",
        detail:
          "Build, check, test, lint, and manage Rust crates and workspaces.",
        usage: "cargo <command> [flags]",
      },
      {
        value: "uv",
        kind: "cmd",
        desc: "Fast Python package manager",
        detail: "Manage Python environments, dependencies, tools, and scripts.",
        usage: "uv <command> [options]",
      },
      {
        value: "gh",
        kind: "cmd",
        desc: "GitHub CLI",
        detail:
          "Work with pull requests, issues, Actions runs, and releases from the terminal.",
        usage: "gh <command> <subcommand>",
      },
      {
        value: "nudge",
        kind: "cmd",
        desc: "Autocomplete settings",
        detail:
          "Configure theme, icon style, popup dimensions, fuzzy matching, and diagnostics.",
        usage: "nudge theme|config|doctor",
      },
    ],
    git: [
      {
        value: "status",
        kind: "sub",
        desc: "Show working tree state",
        detail:
          "Displays paths with differences between HEAD, the index, and your working tree.",
        usage: "git status [-s|--short]",
      },
      {
        value: "commit -m 'msg'",
        kind: "short",
        desc: "Git commit shortcut",
        detail:
          "Inserts the snippet with your cursor placed right inside the quotes for instant typing.",
        usage: "Shortcut from specs/git.spec",
      },
      {
        value: "checkout",
        kind: "sub",
        desc: "Switch or restore",
        detail:
          "Switch branches or restore working tree files using live branch and tag refs.",
        usage: "git checkout [-b] <branch>",
      },
      {
        value: "switch",
        kind: "sub",
        desc: "Switch branch",
        detail:
          "Move HEAD to an existing branch or pass -c to create a new branch.",
        usage: "git switch [-c] <branch>",
      },
      {
        value: "push",
        kind: "sub",
        desc: "Upload commits",
        detail:
          "Updates remote refs along with associated objects. Suggests remotes and branches.",
        usage: "git push <remote> <branch> [--force-with-lease]",
      },
      {
        value: "pull",
        kind: "sub",
        desc: "Fetch and merge",
        detail:
          "Incorporates changes from a remote repository into the current branch.",
        usage: "git pull <remote> <branch>",
      },
      {
        value: "diff",
        kind: "sub",
        desc: "Show changes",
        detail:
          "Show changes between commits, commit and working tree, or branches.",
        usage: "git diff [<ref>]",
      },
      {
        value: "stash",
        kind: "sub",
        desc: "Shelve changes",
        detail:
          "Temporarily save dirty working state and pop or apply entries by message.",
        usage: "git stash push|pop|apply|drop|list",
      },
    ],
    docker: [
      {
        value: "run",
        kind: "sub",
        desc: "Run a container",
        detail:
          "Create and start a new container from local image tags with volume & network suggestions.",
        usage: "docker run [-v|--volume] [--network] <image>",
      },
      {
        value: "exec",
        kind: "sub",
        desc: "Run in a container",
        detail:
          "Execute a command inside a running container. Lists live container names and status.",
        usage: "docker exec <container> <command>",
      },
      {
        value: "logs",
        kind: "sub",
        desc: "Show logs",
        detail:
          "Fetch stdout and stderr logs for any running or stopped container.",
        usage: "docker logs <container>",
      },
      {
        value: "compose",
        kind: "sub",
        desc: "Multi-container apps",
        detail:
          "Control multi-service stacks with up, down, ps, logs, build, restart, and exec.",
        usage: "docker compose [-f file] <command>",
      },
      {
        value: "ps",
        kind: "sub",
        desc: "List containers",
        detail: "Show active containers, status, ports, and names.",
        usage: "docker ps [options]",
      },
      {
        value: "build",
        kind: "sub",
        desc: "Build image",
        detail: "Build a container image from a directory or Dockerfile.",
        usage: "docker build [-t tag] [-f file] <dir>",
      },
      {
        value: "volume",
        kind: "sub",
        desc: "Volumes",
        detail: "List, create, inspect, remove, or prune named Docker volumes.",
        usage: "docker volume ls|create|rm|inspect|prune",
      },
    ],
    ros2: [
      {
        value: "run",
        kind: "sub",
        desc: "Run an executable",
        detail:
          "Lists installed ROS 2 packages and dynamically discovers executables for the chosen package.",
        usage: "ros2 run <pkg> <executable>",
      },
      {
        value: "launch",
        kind: "sub",
        desc: "Run a launch file",
        detail:
          "Discovers launch files inside the selected package share directory automatically.",
        usage: "ros2 launch <pkg> <launch_file>",
      },
      {
        value: "topic",
        kind: "sub",
        desc: "Topics",
        detail:
          "Inspect active ROS 2 topics with echo, info, hz, bw, type, list, and pub.",
        usage: "ros2 topic <verb> <topic>",
      },
      {
        value: "node",
        kind: "sub",
        desc: "Nodes",
        detail:
          "List running nodes or inspect publishers, subscribers, and services for a node.",
        usage: "ros2 node list|info <node>",
      },
      {
        value: "service",
        kind: "sub",
        desc: "Services",
        detail:
          "Query service types and invoke services with auto-resolved message types.",
        usage: "ros2 service list|type|call <srv>",
      },
      {
        value: "param",
        kind: "sub",
        desc: "Parameters",
        detail:
          "List, get, set, describe, dump, or load parameters on a live ROS 2 node.",
        usage: "ros2 param <verb> <node> [param]",
      },
      {
        value: "bag",
        kind: "sub",
        desc: "Recording",
        detail:
          "Record live topics into a rosbag or inspect and replay recorded bag directories.",
        usage: "ros2 bag record|play|info",
      },
    ],
    cargo: [
      {
        value: "build",
        kind: "sub",
        desc: "Compile package",
        detail:
          "Compile local packages and all dependencies. Supports --release and target flags.",
        usage: "cargo build [--release]",
      },
      {
        value: "test",
        kind: "sub",
        desc: "Execute tests",
        detail:
          "Compile and run unit and integration tests for the current workspace.",
        usage: "cargo test [filter]",
      },
      {
        value: "run",
        kind: "sub",
        desc: "Build and run binary",
        detail: "Compile and execute a binary target from the local package.",
        usage: "cargo run [-- args]",
      },
      {
        value: "check",
        kind: "sub",
        desc: "Analyze without codegen",
        detail:
          "Quickly verify borrow checking and types without producing final binaries.",
        usage: "cargo check",
      },
      {
        value: "clippy",
        kind: "sub",
        desc: "Catch common mistakes",
        detail: "Run Rust lints to keep code idiomatic, clean, and bug-free.",
        usage: "cargo clippy",
      },
      {
        value: "add",
        kind: "sub",
        desc: "Add dependencies",
        detail: "Add crates to Cargo.toml and resolve versions automatically.",
        usage: "cargo add <crate>",
      },
    ],
    uv: [
      {
        value: "run",
        kind: "sub",
        desc: "Run a command or script",
        detail:
          "Execute a Python script or tool inside the managed project environment.",
        usage: "uv run <script|cmd>",
      },
      {
        value: "add",
        kind: "sub",
        desc: "Add project dependency",
        detail: "Install a package and update pyproject.toml and uv.lock.",
        usage: "uv add <package>",
      },
      {
        value: "sync",
        kind: "sub",
        desc: "Sync environment",
        detail: "Update the virtual environment to match the project lockfile.",
        usage: "uv sync",
      },
      {
        value: "venv",
        kind: "sub",
        desc: "Create virtual environment",
        detail: "Create an isolated Python environment rapidly.",
        usage: "uv venv [path]",
      },
      {
        value: "pip",
        kind: "sub",
        desc: "Manage packages (pip)",
        detail:
          "Drop-in fast pip interface for installing, compiling, and inspecting packages.",
        usage: "uv pip install|list|compile",
      },
      {
        value: "tool",
        kind: "sub",
        desc: "Manage CLI tools",
        detail: "Run or install isolated Python command-line tools.",
        usage: "uv tool run|install",
      },
    ],
    gh: [
      {
        value: "pr",
        kind: "sub",
        desc: "Manage pull requests",
        detail:
          "Create, checkout, view, diff, merge, or review pull requests from your shell.",
        usage: "gh pr create|view|list|merge",
      },
      {
        value: "issue",
        kind: "sub",
        desc: "Manage issues",
        detail: "Open, filter, comment on, and close repository issues.",
        usage: "gh issue list|create|view",
      },
      {
        value: "repo",
        kind: "sub",
        desc: "Work with repositories",
        detail: "Clone, view, fork, create, or edit GitHub repositories.",
        usage: "gh repo view|clone|create",
      },
      {
        value: "run",
        kind: "sub",
        desc: "Workflow runs",
        detail:
          "Inspect GitHub Actions runs, tail failure logs, and rerun jobs.",
        usage: "gh run list|view|rerun",
      },
      {
        value: "release",
        kind: "sub",
        desc: "Manage releases",
        detail: "List, view, download assets from, or publish tagged releases.",
        usage: "gh release list|view|create",
      },
      {
        value: "auth",
        kind: "sub",
        desc: "Authenticate gh",
        detail: "Check login status or refresh GitHub CLI credentials.",
        usage: "gh auth status|login",
      },
    ],
    nudge: [
      {
        value: "theme",
        kind: "sub",
        desc: "Change colours",
        detail:
          "Switch Nudge's truecolor popup palette between dark, light, and monokai.",
        usage: "nudge theme dark|light|monokai",
      },
      {
        value: "config",
        kind: "sub",
        desc: "Show or set options",
        detail:
          "Tune theme, icons (nerd, badge, ascii, none), rows (3–20), width (30–120), desc, and fuzzy.",
        usage: "nudge config <option> <value>",
      },
      {
        value: "doctor",
        kind: "sub",
        desc: "Check the setup",
        detail:
          "Reports installed specs, config location, and system dependencies (man, timeout).",
        usage: "nudge doctor",
      },
      {
        value: "setup",
        kind: "sub",
        desc: "Enable or remove",
        detail:
          "Writes or removes the single shell integration line in ~/.bashrc and ~/.zshrc.",
        usage: "nudge setup [--remove]",
      },
      {
        value: "on",
        kind: "sub",
        desc: "Toggle in this shell",
        detail:
          "Re-enable the popup overlay in the current interactive terminal session.",
        usage: "nudge on",
      },
      {
        value: "off",
        kind: "sub",
        desc: "Toggle in this shell",
        detail:
          "Pause Nudge temporarily in this shell without restarting your terminal.",
        usage: "nudge off",
      },
      {
        value: "cache",
        kind: "sub",
        desc: "Cache",
        detail:
          "Clear cached generator outputs stored locally under your cache directory.",
        usage: "nudge cache clear",
      },
    ],
  };

  // Exact 45 commands across specs/*.spec
  const SPECS_CATALOG = [
    // Git & Dev (6)
    { name: "git", cat: "dev", desc: "Version control" },
    { name: "gh", cat: "dev", desc: "GitHub CLI" },
    { name: "npm", cat: "dev", desc: "Node packages" },
    { name: "conda", cat: "dev", desc: "Environments" },
    { name: "cmake", cat: "dev", desc: "Configure builds" },
    { name: "code", cat: "dev", desc: "Editor" },
    // Containers & Cloud (2)
    { name: "docker", cat: "cloud", desc: "Containers" },
    { name: "kubectl", cat: "cloud", desc: "Kubernetes" },
    // Rust & Python (5)
    { name: "cargo", cat: "lang", desc: "Rust package manager" },
    { name: "rustup", cat: "lang", desc: "Rust toolchain installer" },
    { name: "uv", cat: "lang", desc: "Fast Python manager" },
    { name: "pytest", cat: "lang", desc: "Python testing" },
    { name: "ruff", cat: "lang", desc: "Python linter & formatter" },
    // ROS 2 (2)
    { name: "ros2", cat: "ros", desc: "ROS 2 robotics CLI" },
    { name: "colcon", cat: "ros", desc: "ROS build tool" },
    // System (7)
    { name: "systemctl", cat: "system", desc: "Services" },
    { name: "journalctl", cat: "system", desc: "Logs" },
    { name: "tmux", cat: "system", desc: "Terminal multiplexer" },
    { name: "ip", cat: "system", desc: "Networking" },
    { name: "ss", cat: "system", desc: "Sockets" },
    { name: "curl", cat: "system", desc: "Transfer URL" },
    { name: "wget", cat: "system", desc: "Download" },
    // Nudge self-spec counts under dev? Keep in system so total = 45
    { name: "nudge", cat: "dev", desc: "Autocomplete settings" },
    // Coreutils (22)
    { name: "ls", cat: "core", desc: "List files" },
    { name: "cp", cat: "core", desc: "Copy" },
    { name: "mv", cat: "core", desc: "Move" },
    { name: "rm", cat: "core", desc: "Remove" },
    { name: "ln", cat: "core", desc: "Link" },
    { name: "cat", cat: "core", desc: "Print file" },
    { name: "less", cat: "core", desc: "Page file" },
    { name: "head", cat: "core", desc: "First lines" },
    { name: "tail", cat: "core", desc: "Last lines" },
    { name: "grep", cat: "core", desc: "Search text" },
    { name: "find", cat: "core", desc: "Find files" },
    { name: "sed", cat: "core", desc: "Edit stream" },
    { name: "awk", cat: "core", desc: "Process text" },
    { name: "sort", cat: "core", desc: "Sort lines" },
    { name: "uniq", cat: "core", desc: "Deduplicate" },
    { name: "wc", cat: "core", desc: "Count" },
    { name: "tar", cat: "core", desc: "Archives" },
    { name: "chmod", cat: "core", desc: "Permissions" },
    { name: "df", cat: "core", desc: "Disk space" },
    { name: "du", cat: "core", desc: "Disk usage" },
    { name: "free", cat: "core", desc: "Memory" },
    { name: "ps", cat: "core", desc: "Processes" },
  ];

  // Escape HTML safely
  function esc(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  // Fuzzy match returning indices of matched characters, or null
  function fuzzyMatch(text, query) {
    if (!query) return [];
    const lower = text.toLowerCase();
    const q = query.toLowerCase();
    // Prefer contiguous substring first for natural ranking
    const subIdx = lower.indexOf(q);
    if (subIdx !== -1) {
      return Array.from({ length: q.length }, (_, k) => subIdx + k);
    }
    const hits = [];
    let qi = 0;
    for (let i = 0; i < lower.length && qi < q.length; i++) {
      if (lower[i] === q[qi]) {
        hits.push(i);
        qi++;
      }
    }
    return qi === q.length ? hits : null;
  }

  function renderGlyph(kind, style, selected) {
    if (style === "none") return "";
    const color = selected
      ? "var(--p-sel-icon)"
      : BADGE_COLORS[kind] || "currentColor";
    let content = "";
    if (style === "nerd") {
      content = NERD_SVGS[kind] || NERD_SVGS.cmd;
    } else if (style === "ascii") {
      content = esc(ASCII_GLYPHS[kind] || "$");
    } else {
      content = esc(BADGE_GLYPHS[kind] || "⬡");
    }
    return `<span class="nudge-glyph" style="color:${color}" aria-hidden="true">${content}</span>`;
  }

  function highlightText(text, hits) {
    if (!hits || hits.length === 0) return esc(text);
    const set = new Set(hits);
    let out = "";
    for (let i = 0; i < text.length; i++) {
      const ch = esc(text[i]);
      out += set.has(i) ? `<span class="nudge-match">${ch}</span>` : ch;
    }
    return out;
  }

  function renderPopupAndDoc({
    listEl,
    docEl,
    items,
    selectedIdx,
    iconStyle,
    onSelect,
    onAccept,
  }) {
    if (!items.length) {
      listEl.innerHTML = `<div class="nudge-empty">No matching suggestions. Press Esc or try git, docker, ros2, cargo, uv, gh, or nudge.</div>`;
      docEl.innerHTML = `
        <div class="doc-title">Nudge Engine</div>
        <div class="doc-meta">Fallback · man pages</div>
        <div class="doc-body">When no spec matches, Nudge falls back to local file paths, environment variables, and installed man pages.</div>
      `;
      return;
    }

    listEl.innerHTML = items
      .map((item, idx) => {
        const sel = idx === selectedIdx;
        return `
          <div class="nudge-row${sel ? " is-selected" : ""}" role="option" aria-selected="${sel}" data-idx="${idx}">
            ${renderGlyph(item.kind, iconStyle, sel)}
            <span class="nudge-value">${highlightText(item.value, sel ? [] : item.hits)}</span>
            <span class="nudge-hint">${esc(item.desc)}</span>
          </div>
        `;
      })
      .join("");

    listEl.querySelectorAll(".nudge-row").forEach((row) => {
      const idx = Number(row.dataset.idx);
      row.addEventListener("mouseenter", () => onSelect && onSelect(idx));
      row.addEventListener("click", () => onAccept && onAccept(idx));
    });

    const active = items[selectedIdx] || items[0];
    docEl.innerHTML = `
      <div class="doc-title">${esc(active.value)}</div>
      <div class="doc-meta">${esc(KIND_LABELS[active.kind] || "Command")}${active.desc ? "  ·  " + esc(active.desc) : ""}</div>
      <div class="doc-body">${esc(active.detail || "")}</div>
      ${active.usage ? `<div class="doc-usage">${esc(active.usage)}</div>` : ""}
    `;
  }

  /* ------------------------------------------------------------------------
     1. Hero Interactive Terminal
     ------------------------------------------------------------------------ */
  const inputEl = document.getElementById("terminal-input");
  const heroOverlay = document.getElementById("hero-overlay");
  const heroList = document.getElementById("hero-popup-list");
  const heroDoc = document.getElementById("hero-doc-card");
  const heroCount = document.getElementById("hero-match-count");
  const heroStatus = document.getElementById("hero-status-label");
  const presetChips = Array.from(document.querySelectorAll(".preset-chip"));

  let heroItems = [];
  let heroSelected = 0;
  let heroDismissed = false;

  function computeHeroItems(raw) {
    const trimmedStart = raw.replace(/^\s+/, "");
    const parts = trimmedStart.split(/\s+/);
    const hasTrailingSpace = /\s$/.test(raw);

    let pool;
    let query = "";
    let prefix = "";

    if (!trimmedStart) {
      pool = COMPLETIONS[""];
    } else if (parts.length === 1 && !hasTrailingSpace) {
      const cmdMatch = COMPLETIONS[""];
      const matches = cmdMatch
        .map((c) => ({ ...c, hits: fuzzyMatch(c.value, parts[0]) }))
        .filter((c) => c.hits !== null);
      return { prefix: "", items: matches };
    } else {
      const cmd = parts[0].toLowerCase();
      pool = COMPLETIONS[cmd] || COMPLETIONS[""];
      prefix = `${parts[0]} `;
      query = hasTrailingSpace ? "" : parts.slice(1).join(" ");
    }

    const items = pool
      .map((item) => {
        const hits = fuzzyMatch(item.value, query);
        return hits === null ? null : { ...item, hits };
      })
      .filter(Boolean)
      .sort((a, b) => {
        const aStart = a.value.toLowerCase().startsWith(query.toLowerCase())
          ? 0
          : 1;
        const bStart = b.value.toLowerCase().startsWith(query.toLowerCase())
          ? 0
          : 1;
        return aStart - bStart;
      });

    return { prefix, items };
  }

  function updatePresetHighlight(raw) {
    const first = raw.trim().split(/\s+/)[0]?.toLowerCase() || "";
    presetChips.forEach((chip) => {
      const chipCmd = chip.dataset.cmd.trim().toLowerCase();
      chip.classList.toggle("is-active", chipCmd === first);
    });
  }

  function refreshHero({ resetSelection = false } = {}) {
    const { items } = computeHeroItems(inputEl.value);
    heroItems = items;
    if (resetSelection || heroSelected >= heroItems.length) {
      heroSelected = 0;
    }

    heroOverlay.classList.toggle("is-hidden", heroDismissed);
    heroCount.textContent = heroDismissed
      ? "Dismissed · type to reopen"
      : `${heroItems.length} ${heroItems.length === 1 ? "match" : "matches"}`;

    const handleHeroHover = (idx) => {
      heroSelected = idx;
      renderPopupAndDoc({
        listEl: heroList,
        docEl: heroDoc,
        items: heroItems,
        selectedIdx: heroSelected,
        iconStyle: "badge",
        onSelect: handleHeroHover,
        onAccept: acceptHeroItem,
      });
    };

    renderPopupAndDoc({
      listEl: heroList,
      docEl: heroDoc,
      items: heroItems,
      selectedIdx: heroSelected,
      iconStyle: "badge",
      onSelect: handleHeroHover,
      onAccept: acceptHeroItem,
    });

    updatePresetHighlight(inputEl.value);
  }

  function acceptHeroItem(idx) {
    const item = heroItems[idx];
    if (!item) return;
    const { prefix } = computeHeroItems(inputEl.value);
    inputEl.value = prefix ? `${prefix}${item.value} ` : `${item.value} `;
    heroDismissed = false;
    heroStatus.textContent = "Inserted";
    setTimeout(() => {
      heroStatus.textContent = "Interactive";
    }, 900);
    inputEl.focus();
    refreshHero({ resetSelection: true });
  }

  inputEl.addEventListener("input", () => {
    heroDismissed = false;
    refreshHero({ resetSelection: true });
  });

  inputEl.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (heroDismissed) {
        heroDismissed = false;
      } else if (heroItems.length) {
        heroSelected = (heroSelected + 1) % heroItems.length;
      }
      refreshHero();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (heroItems.length) {
        heroSelected = (heroSelected - 1 + heroItems.length) % heroItems.length;
      }
      refreshHero();
    } else if (e.key === "Tab") {
      if (!heroDismissed && heroItems.length) {
        e.preventDefault();
        acceptHeroItem(heroSelected);
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (!heroDismissed && heroItems.length) {
        acceptHeroItem(heroSelected);
      } else {
        heroStatus.textContent = "Executed";
        setTimeout(() => {
          heroStatus.textContent = "Interactive";
        }, 900);
      }
    } else if (e.key === "Escape") {
      heroDismissed = true;
      refreshHero();
    }
  });

  presetChips.forEach((chip) => {
    chip.addEventListener("click", () => {
      inputEl.value = chip.dataset.cmd;
      heroDismissed = false;
      refreshHero({ resetSelection: true });
      inputEl.focus({ preventScroll: true });
    });
  });

  // Initial hero render
  refreshHero({ resetSelection: true });

  /* ------------------------------------------------------------------------
     2. Dark Studio Theme & Icon Style Switcher
     ------------------------------------------------------------------------ */
  const previewWin = document.getElementById("theme-preview-window");
  const themeList = document.getElementById("theme-popup-list");
  const themeDoc = document.getElementById("theme-doc-card");
  const themeCli = document.getElementById("theme-cli-command");

  let activeTheme = "dark";
  let activeIcon = "badge";
  let themeSelected = 1;
  const themeSample = COMPLETIONS.docker
    .slice(0, 6)
    .map((i) => ({ ...i, hits: [] }));

  function renderThemePreview() {
    previewWin.dataset.theme = activeTheme;
    renderPopupAndDoc({
      listEl: themeList,
      docEl: themeDoc,
      items: themeSample,
      selectedIdx: themeSelected,
      iconStyle: activeIcon,
      onSelect: (idx) => {
        themeSelected = idx;
        renderThemePreview();
      },
      onAccept: (idx) => {
        themeSelected = idx;
        renderThemePreview();
      },
    });
    const parts = [];
    if (activeTheme !== "transparent") parts.push(`nudge theme ${activeTheme}`);
    else parts.push(`nudge config theme dark  # transparent palette built in`);
    if (activeIcon !== "badge") {
      themeCli.textContent = `nudge config icons ${activeIcon}`;
    } else {
      themeCli.textContent = `nudge theme ${activeTheme}`;
    }
  }

  document.querySelectorAll("[data-preview-theme]").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeTheme = btn.dataset.previewTheme;
      document.querySelectorAll("[data-preview-theme]").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      renderThemePreview();
    });
  });

  document.querySelectorAll("[data-preview-icon]").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeIcon = btn.dataset.previewIcon;
      document.querySelectorAll("[data-preview-icon]").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      renderThemePreview();
    });
  });

  renderThemePreview();

  /* ------------------------------------------------------------------------
     3. Built-in Specs Filter Wall
     ------------------------------------------------------------------------ */
  const specWall = document.getElementById("spec-wall");

  function renderSpecs(cat) {
    const filtered =
      cat === "all"
        ? SPECS_CATALOG
        : SPECS_CATALOG.filter((s) => s.cat === cat);
    specWall.innerHTML = filtered
      .map(
        (s) => `
          <div class="spec-chip">
            <div class="spec-chip-name">${esc(s.name)}</div>
            <div class="spec-chip-desc">${esc(s.desc)}</div>
          </div>
        `,
      )
      .join("");
  }

  document.querySelectorAll(".spec-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      document.querySelectorAll(".spec-tab").forEach((t) => {
        const on = t === tab;
        t.classList.toggle("is-active", on);
        t.setAttribute("aria-selected", String(on));
      });
      renderSpecs(tab.dataset.cat);
    });
  });

  renderSpecs("all");

  /* ------------------------------------------------------------------------
     4. Install Method Tabs
     ------------------------------------------------------------------------ */
  document.querySelectorAll("[data-install]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.install;
      document.querySelectorAll("[data-install]").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      document.querySelectorAll(".install-panel").forEach((panel) => {
        const match = panel.id === `install-panel-${target}`;
        panel.classList.toggle("is-active", match);
        panel.hidden = !match;
      });
    });
  });

  /* ------------------------------------------------------------------------
     5. Copy to Clipboard
     ------------------------------------------------------------------------ */
  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const el = document.getElementById(btn.dataset.copyTarget);
      if (!el) return;
      const text = el.textContent.trim();
      try {
        await navigator.clipboard.writeText(text);
      } catch {
        const ta = document.createElement("textarea");
        ta.value = text;
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      const prev = btn.textContent;
      btn.textContent = "Copied";
      btn.classList.add("is-copied");
      setTimeout(() => {
        btn.textContent = prev;
        btn.classList.remove("is-copied");
      }, 1500);
    });
  });

  /* ------------------------------------------------------------------------
     6. Automatic Platform & Architecture Detection
     ------------------------------------------------------------------------ */

  const dlBtn = document.getElementById("primary-download-btn");
  const dlText = document.getElementById("primary-download-text");
  const relStatus = document.getElementById("release-status");

  const RELEASES_API =
    "https://api.github.com/repos/SciNoLimits/Nudge/releases/latest";

  const RELEASES_PAGE = "https://github.com/SciNoLimits/Nudge/releases";

  async function detectPlatform() {
    let platform = "";
    let architecture = "";

    // Modern Chromium browsers
    if (navigator.userAgentData) {
      try {
        const info = await navigator.userAgentData.getHighEntropyValues([
          "architecture",
          "bitness",
        ]);

        platform = navigator.userAgentData.platform || "";
        architecture = info.architecture || "";

        if (info.bitness === "32") {
          architecture = "32bit";
        }
      } catch {
        // Fall back to user-agent detection
      }
    }

    // Fallback for browsers without User-Agent Client Hints
    const ua = navigator.userAgent || "";
    const navPlatform = navigator.platform || "";

    if (!platform) {
      if (/Macintosh|Mac OS X/i.test(ua) || /Mac/i.test(navPlatform)) {
        platform = "macOS";
      } else if (/Linux/i.test(ua) || /Linux/i.test(navPlatform)) {
        platform = "Linux";
      } else if (/Windows/i.test(ua) || /Win/i.test(navPlatform)) {
        platform = "Windows";
      }
    }

    // Architecture fallback
    if (!architecture) {
      if (/aarch64|arm64/i.test(ua)) {
        architecture = "arm64";
      } else if (/x86_64|Win64|WOW64|x64/i.test(ua)) {
        architecture = "x86_64";
      }
    }

    // Normalize architecture
    if (architecture === "x86" || architecture === "x86_64") {
      architecture = "x86_64";
    } else if (architecture === "arm" || architecture === "arm64") {
      architecture = "aarch64";
    }

    return {
      platform,
      architecture,
    };
  }

  async function resolveLatestRelease() {
    // Safe default
    dlBtn.href = RELEASES_PAGE;

    try {
      const [platformInfo, response] = await Promise.all([
        detectPlatform(),
        fetch(RELEASES_API, {
          headers: {
            Accept: "application/vnd.github+json",
          },
        }),
      ]);

      const { platform, architecture } = platformInfo;

      if (!response.ok) {
        relStatus.textContent = "Browse all available releases.";
        dlText.textContent = "View all downloads";
        return;
      }

      const release = await response.json();

      // macOS: no macOS builds published yet
      if (/macOS/i.test(platform)) {
        dlText.textContent = "macOS build unavailable";
        relStatus.textContent =
          "macOS support is not available yet. Browse release assets.";
        return;
      }

      // Windows: unsupported
      if (/Windows/i.test(platform)) {
        dlText.textContent = "Linux only";
        relStatus.textContent =
          "Nudge currently supports Linux. Windows is not supported.";
        return;
      }

      // Linux: select the matching architecture
      if (/Linux/i.test(platform)) {
        if (!architecture || !["x86_64", "aarch64"].includes(architecture)) {
          dlText.textContent = "Choose your download";
          relStatus.textContent =
            "Could not identify your CPU architecture. Browse all releases.";
          return;
        }

        const archiveName = `nudge-linux-${architecture}.tar.gz`;

        const asset = release.assets?.find((item) => item.name === archiveName);

        if (asset) {
          dlBtn.href = asset.browser_download_url;
          dlText.textContent = `Download Linux ${architecture}`;
          relStatus.textContent = `Detected Linux · ${architecture} · ${release.tag_name}`;
          return;
        }

        dlText.textContent = "Download unavailable";
        relStatus.textContent = `No Linux ${architecture} archive found in the latest release.`;
        return;
      }

      // Unknown operating system
      dlText.textContent = "View all downloads";
      relStatus.textContent = "Your operating system could not be identified.";
    } catch (error) {
      dlBtn.href = RELEASES_PAGE;
      dlText.textContent = "View all downloads";
      relStatus.textContent = "Could not detect platform or load releases.";
    }
  }

  resolveLatestRelease();

  /* ------------------------------------------------------------------------
     7. Scroll Reveal & Nav Elevation
     ------------------------------------------------------------------------ */
  const nav = document.getElementById("top-nav");
  window.addEventListener(
    "scroll",
    () => {
      nav.classList.toggle("is-scrolled", window.scrollY > 12);
    },
    { passive: true },
  );

  const reveals = document.querySelectorAll(".reveal");
  if ("IntersectionObserver" in window) {
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            io.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12, rootMargin: "0px 0px -24px 0px" },
    );
    reveals.forEach((el) => io.observe(el));
  } else {
    reveals.forEach((el) => el.classList.add("is-visible"));
  }
})();
