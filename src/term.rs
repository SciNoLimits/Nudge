//! Runs the shell inside a pseudo-terminal and paints suggestions over it.
use crate::{
    config::Config,
    engine::{cache_dir, command_of, Item, Kind, Specs},
    ui,
};
use crate::{danger, usage};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::mem::{zeroed, ManuallyDrop};
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

const MARK: &[u8] = b"\x1b]697;";
static RESIZED: AtomicBool = AtomicBool::new(false);
extern "C" fn on_resize(_: libc::c_int) {
    RESIZED.store(true, Ordering::Relaxed)
}

struct Raw(libc::termios);
impl Drop for Raw {
    fn drop(&mut self) {
        unsafe { libc::tcsetattr(0, libc::TCSADRAIN, &self.0) };
    }
}

fn winsize() -> libc::winsize {
    let mut ws: libc::winsize = unsafe { zeroed() };
    unsafe { libc::ioctl(0, libc::TIOCGWINSZ, &mut ws) };
    if ws.ws_row == 0 {
        ws.ws_row = 24;
        ws.ws_col = 80;
    }
    ws
}

struct Reply {
    seq: u64,
    len: usize,
    items: Vec<Item>,
    hints: Vec<String>,
}

/// Completion runs on its own thread so a slow generator never delays typing.
/// Only this thread touches the process environment and directory.
fn worker() -> (
    std::sync::mpsc::Sender<(u64, String, String, Option<Vec<u8>>)>,
    Receiver<Reply>,
) {
    let (tx, requests) = channel::<(u64, String, String, Option<Vec<u8>>)>();
    let (replies, rx) = channel();
    std::thread::spawn(move || {
        let specs = Specs::load();
        while let Ok(mut req) = requests.recv() {
            let mut env = req.3.take();
            while let Ok(mut newer) = requests.try_recv() {
                env = newer.3.take().or(env);
                req = newer;
            }
            for pair in env.unwrap_or_default().split(|b| *b == 0) {
                if let Some((k, v)) = String::from_utf8_lossy(pair).split_once('=') {
                    if !k.is_empty() {
                        std::env::set_var(k, v);
                    }
                }
            }
            let _ = std::env::set_current_dir(&req.2);
            let fuzzy = Config::load().fuzzy;
            let (len, items) = specs.suggest(&req.1, fuzzy);
            let hints = items.iter().map(|i| specs.hint(&req.1, &i.value)).collect();
            if replies
                .send(Reply {
                    seq: req.0,
                    len,
                    items,
                    hints,
                })
                .is_err()
            {
                break;
            }
        }
    });
    (tx, rx)
}

/// Man pages can take seconds, so the side card's text has its own thread.
fn doc_worker() -> (Sender<(String, String, Item)>, Receiver<(String, String)>) {
    let (tx, requests) = channel::<(String, String, Item)>();
    let (replies, rx) = channel();
    std::thread::spawn(move || {
        let specs = Specs::load();
        while let Ok(mut req) = requests.recv() {
            while let Ok(newer) = requests.try_recv() {
                req = newer;
            }
            if replies
                .send((req.0, specs.rich_doc(&req.1, &req.2)))
                .is_err()
            {
                break;
            }
        }
    });
    (tx, rx)
}

struct Ui {
    screen: vt100::Parser,
    carry: Vec<u8>,
    start: Option<(u16, u16, String)>, // where typed input begins
    typed: bool,
    fresh: bool, // the list matches what has been typed
    enabled: bool,
    details: Option<bool>, // Ctrl+Space overrides the automatic choice
    shown: bool,           // the side card is on screen
    force: bool,           // triggered by 1st Ctrl+Space
    line: String,
    list: Option<Reply>,
    sel: usize,
    moved: bool, // arrows were used on this list
    drawn: Vec<u16>,
    cwd: String,
    env: Option<Vec<u8>>,
    env_file: String,
    docs: HashMap<String, String>,
    asked: String, // the key last sent to the doc thread
    ask_doc: Sender<(String, String, Item)>,
}

impl Ui {
    fn row_text(&self, row: u16, from: u16, to: u16) -> String {
        let s = self.screen.screen();
        (from..to)
            .filter_map(|c| s.cell(row, c))
            .filter(|c| !c.is_wide_continuation())
            .map(|c| {
                if c.has_contents() {
                    c.contents()
                } else {
                    " ".into()
                }
            })
            .collect()
    }

    /// The command line as it appears on screen, from the prompt to the cursor.
    fn input(&self) -> Option<String> {
        let (_, col, prefix) = self.start.as_ref()?;
        let s = self.screen.screen();
        if s.alternate_screen() {
            return None;
        }
        let (row, cur) = s.cursor_position();
        let width = s.size().1;
        let first = (row.saturating_sub(8)..=row)
            .rev()
            .find(|r| self.row_text(*r, 0, *col) == *prefix && (*r < row || cur >= *col))?;
        let mut text = String::new();
        for r in first..=row {
            if r < row && !s.row_wrapped(r) {
                return None;
            }
            text += &self.row_text(
                r,
                if r == first { *col } else { 0 },
                if r == row { cur } else { width },
            );
        }
        Some(text)
    }

    /// Feeds shell output to the screen model, removing our markers.
    fn output(&mut self, chunk: &[u8], out: &mut Vec<u8>) {
        let mut data = std::mem::take(&mut self.carry);
        data.extend_from_slice(chunk);
        let mut at = 0;
        while at < data.len() {
            let rest = &data[at..];
            let Some(esc) = rest.iter().position(|b| *b == 0x1b) else {
                self.pass(rest, out);
                break;
            };
            self.pass(&rest[..esc], out);
            let seq = &rest[esc..];
            let n = seq.len().min(MARK.len());
            if seq[..n] != MARK[..n] {
                self.pass(&seq[..1], out);
                at += esc + 1;
                continue;
            }
            match seq.iter().position(|b| *b == 7) {
                Some(end) if n == MARK.len() => {
                    let body = String::from_utf8_lossy(&seq[n..end]).into_owned();
                    self.mark(&body);
                    at += esc + end + 1;
                }
                _ if seq.len() < 4096 => {
                    self.carry = seq.to_vec();
                    break;
                }
                _ => {
                    self.pass(seq, out);
                    break;
                }
            }
        }
    }

    fn pass(&mut self, bytes: &[u8], out: &mut Vec<u8>) {
        self.screen.process(bytes);
        out.extend_from_slice(bytes);
    }

    fn mark(&mut self, body: &str) {
        match body.split_once(';').unwrap_or((body, "")) {
            ("S", _) => {
                let (r, c) = self.screen.screen().cursor_position();
                self.start = Some((r, c, self.row_text(r, 0, c)));
                self.env = std::fs::read(&self.env_file).ok();
                self.typed = false;
            }
            ("E", _) => self.start = None,
            ("D", dir) => self.cwd = dir.into(),
            ("off", _) => self.enabled = false,
            ("on", _) => self.enabled = true,
            _ => {}
        }
    }

    /// Puts back the rows that the panel covered.
    fn erase(&mut self, out: &mut Vec<u8>) {
        if self.drawn.is_empty() {
            return;
        }
        let s = self.screen.screen();
        let rows: Vec<Vec<u8>> = s.rows_formatted(0, s.size().1).collect();
        out.extend_from_slice(b"\x1b7");
        for r in self.drawn.drain(..) {
            out.extend_from_slice(format!("\x1b[{};1H\x1b[0m\x1b[2K", r + 1).as_bytes());
            if let Some(row) = rows.get(r as usize) {
                out.extend_from_slice(row);
            }
        }
        out.extend_from_slice(b"\x1b[0m\x1b8");
    }

    /// The body and usage line for the side card, asking for man text if needed.
    fn doc_text(&mut self, sel: usize) -> (String, String) {
        let Some(list) = &self.list else {
            return Default::default();
        };
        let item = &list.items[sel];
        let typed = self.line.chars().count().saturating_sub(list.len);
        let before: String = self.line.chars().take(typed).collect();
        // for values and paths, show the line as it will read
        let usage = if item.usage.is_empty() {
            format!("{before}{}", item.value.replace('|', ""))
        } else {
            item.usage.clone()
        };
        let mut body = item.detail.clone();
        if body.is_empty() && matches!(item.kind, Kind::Cmd | Kind::Sub | Kind::Flag) {
            let key = format!("{before}\0{}", item.value);
            match self.docs.get(&key) {
                Some(text) => body = text.clone(),
                None if self.asked != key => {
                    let _ = self
                        .ask_doc
                        .send((key.clone(), self.line.clone(), item.clone()));
                    self.asked = key;
                }
                None => {}
            }
        }
        if body.is_empty() && item.desc.chars().count() > 24 {
            body = item.desc.clone();
        }
        (body, usage)
    }

    /// Draws the list below the cursor, or above it near the bottom, with the
    /// documentation card beside it (under it on narrow terminals).
    fn draw(&mut self, out: &mut Vec<u8>) {
        self.shown = false;
        let Some(list) = self.list.as_ref().filter(|l| !l.items.is_empty()) else {
            return;
        };
        let sel = self.sel.min(list.items.len() - 1);
        self.sel = sel;
        let cfg = Config::load();
        let (row, col) = self.screen.screen().cursor_position();
        let (height, cols) = self.screen.screen().size();
        let (row, height, cols) = (row as usize, height as usize, cols as usize);
        let (below, above) = (height.saturating_sub(row + 1), row);

        let kind = list.items[sel].kind;
        // judge the line as it would read with this row accepted
        let typed = self.line.chars().count().saturating_sub(list.len);
        let mut line: String = self.line.chars().take(typed).collect();
        line += &list.items[sel].value.replace('|', "");
        let warning = danger::check(&line);
        let want_doc = self.details.unwrap_or(
            cfg.desc
                && (warning.is_some()
                    || matches!(kind, Kind::Cmd | Kind::Sub | Kind::Flag | Kind::Short)),
        );
        let (width, beside) = ui::layout(&list.items, &list.hints, &cfg, cols, want_doc);
        let len = list.len;
        let (body, usage) = if want_doc {
            self.doc_text(sel)
        } else {
            Default::default()
        };
        let Some(list) = &self.list else {
            return;
        };

        // +2 accounts for the top and bottom rounded borders
        let want = cfg.rows.min(list.items.len()) + 2;
        let down = below >= want.max(if want_doc { 10 } else { 0 }) || below >= above;
        let room = if down { below } else { above };
        if room < 3 {
            return;
        }
        let visible = cfg.rows.min(list.items.len()).min(room - 2);
        let lines = ui::panel(
            &list.items,
            &list.hints,
            sel,
            visible,
            &cfg,
            &command_of(&self.line),
            width,
        );
        let card = match (want_doc, beside) {
            (false, _) => vec![],
            (true, Some(w)) => {
                ui::doc_card(&list.items[sel], &body, &usage, warning, w, room, &cfg)
            }
            (true, None) => ui::doc_card(
                &list.items[sel],
                &body,
                &usage,
                warning,
                width,
                room.saturating_sub(lines.len()),
                &cfg,
            ),
        };

        let total = width
            + match beside {
                Some(w) if !card.is_empty() => w + 1,
                _ => 0,
            };
        let left = (col as usize)
            .saturating_sub(len + ui::gutter(&cfg))
            .min(cols.saturating_sub(total));
        let first = if down {
            row + 1
        } else {
            row.saturating_sub(lines.len())
        };
        // tops line up; a card taller than the list stays clear of the prompt
        let (card_left, card_first) = match beside {
            Some(_) if down => (left + width + 1, first),
            Some(_) => (left + width + 1, first.min(row.saturating_sub(card.len()))),
            None if down => (left, first + lines.len()),
            None => (left, first.saturating_sub(card.len())),
        };
        self.shown = !card.is_empty();

        out.extend_from_slice(b"\x1b7");
        let blocks = [(left, first, &lines), (card_left, card_first, &card)];
        for (x, y, block) in blocks {
            for (n, line) in block.iter().enumerate() {
                let r = y + n;
                if r >= height {
                    break;
                }
                out.extend_from_slice(format!("\x1b[{};{}H{line}", r + 1, x + 1).as_bytes());
                if !self.drawn.contains(&(r as u16)) {
                    self.drawn.push(r as u16);
                }
            }
        }
        out.extend_from_slice(b"\x1b8");
    }

    fn close(&mut self) {
        self.list = None;
        self.line.clear();
        self.force = false;
    }

    /// The word being completed.
    fn word(&self, len: usize) -> String {
        self.line
            .chars()
            .skip(self.line.chars().count().saturating_sub(len))
            .collect()
    }

    /// The keystrokes that turn the current word into the selected suggestion.
    fn accept(&mut self) -> Vec<u8> {
        let Some(list) = &self.list else {
            return vec![];
        };
        if list.items.is_empty() {
            return vec![];
        }
        let sel = self.sel.min(list.items.len() - 1);
        let item = &list.items[sel];
        let token = self.word(list.len);
        usage::record(&command_of(&self.line), item);
        let (head, tail) = item.value.split_once('|').unwrap_or((&item.value, ""));
        // only snippets use `|` as the cursor mark; file names may contain one
        let (head, tail) = if item.kind == Kind::Short {
            (head, tail)
        } else {
            (item.value.as_str(), "")
        };
        // only type what is missing, to avoid visible deleting
        let mut send = match head.strip_prefix(&token) {
            Some(rest) => rest.as_bytes().to_vec(),
            None => {
                let mut v = vec![0x7f; list.len];
                v.extend_from_slice(head.as_bytes());
                v
            }
        };
        send.extend_from_slice(tail.as_bytes());
        if tail.is_empty() && !head.ends_with(['/', '=']) {
            send.push(b' ');
        }
        for _ in tail.chars() {
            send.extend_from_slice(b"\x1b[D");
        }
        self.typed = tail.is_empty();
        self.fresh = false;
        self.close();
        send
    }

    /// Keys for the panel. Returns the bytes to hand to the shell.
    fn key(&mut self, input: &[u8]) -> Vec<u8> {
        // newer keyboard protocols spell Ctrl+Space and Esc out
        let key: &[u8] = match input {
            b"\x1b[32;5u" | b"\x1b[27;5;32~" => b"\x00",
            b"\x1b[27u" => b"\x1b",
            other => other,
        };
        // Ctrl+Space sends ASCII NUL (0x00)
        if key == b"\x00" {
            if self.list.is_some() {
                self.details = Some(!self.shown);
            } else {
                self.force = true;
            }
            self.typed = true;
            return vec![];
        }
        if let Some(list) = &self.list {
            let count = list.items.len();
            match key {
                b"\x1b[A" | b"\x1bOA" if count > 0 => {
                    self.sel = if self.sel == 0 {
                        count - 1
                    } else {
                        self.sel - 1
                    };
                    self.moved = true;
                    self.typed = true;
                    return vec![];
                }
                b"\x1b[B" | b"\x1bOB" if count > 0 => {
                    self.sel = (self.sel + 1) % count;
                    self.moved = true;
                    self.typed = true;
                    return vec![];
                }
                b"\x1b" => {
                    self.typed = false;
                    return vec![];
                }
                b"\t" if !self.fresh => {
                    self.typed = true;
                    return vec![];
                }
                b"\t" => return self.accept(),
                b"\r" | b"\x1bOM"
                    if count > 0
                        && self.fresh
                        && enter_accepts(
                            &list.items[self.sel.min(count - 1)],
                            &self.word(list.len),
                            self.moved,
                        ) =>
                {
                    return self.accept();
                }
                _ => {}
            }
        }
        self.fresh = false;
        self.typed = matches!(input, [0x7f] | [8] | [0x17])
            || (!input.is_empty() && input.iter().all(|b| *b >= 32 && *b != 127));
        input.to_vec()
    }
}

/// Enter inserts the highlighted row, unless what is typed should simply run.
fn enter_accepts(item: &Item, word: &str, moved: bool) -> bool {
    if moved {
        return true;
    }
    if word.is_empty() {
        return item.enter == 2;
    }
    if item.enter == 0 || word.ends_with(['/', '=']) {
        return false;
    }
    let lower_val = item.value.to_lowercase();
    let lower_word = word.to_lowercase();
    lower_val.starts_with(&lower_word) || (!item.hits.is_empty() && lower_val != lower_word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(line: &str) -> bool {
        let (len, items) = Specs::load().suggest(line, true);
        let count = line.chars().count();
        let word: String = line.chars().skip(count.saturating_sub(len)).collect();
        items
            .first()
            .map_or(false, |i| enter_accepts(i, &word, false))
    }

    #[test]
    fn enter_inserts_or_runs() {
        for line in ["git ", "git chec", "ros2 topic "] {
            assert!(enter(line), "{line}");
        }
        for line in ["git status", "git status ", "git commit", "cd ", "ls -zz"] {
            assert!(!enter(line), "{line}");
        }
    }
}

/// Exit code 222 tells the shell script to carry on without Nudge.
pub fn wrap(shell: &str) -> i32 {
    let ws = winsize();
    let (mut master, mut slave): (RawFd, RawFd) = (0, 0);
    let mut saved: libc::termios = unsafe { zeroed() };
    if unsafe { libc::tcgetattr(0, &mut saved) } != 0
        || unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                &saved as *const _ as *mut _,
                &ws as *const _ as *mut _,
            )
        } != 0
    {
        return 222;
    }
    unsafe { libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC) };
    let tty = unsafe { std::ffi::CStr::from_ptr(libc::ttyname(slave)) }
        .to_string_lossy()
        .into_owned();
    let dir = std::env::var("XDG_RUNTIME_DIR")
        .map(Into::into)
        .unwrap_or_else(|_| cache_dir());
    let _ = std::fs::create_dir_all(&dir);
    let env_file = dir
        .join(format!("nudge-{}.env", std::process::id()))
        .display()
        .to_string();
    let slave = unsafe { File::from_raw_fd(slave) };
    let mut cmd = Command::new(shell);
    cmd.env("NUDGE_TTY", &tty).env("NUDGE_ENV", &env_file);
    let (Ok(a), Ok(b)) = (slave.try_clone(), slave.try_clone()) else {
        return 222;
    };
    cmd.stdin(Stdio::from(a))
        .stdout(Stdio::from(b))
        .stderr(Stdio::from(slave));
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            libc::ioctl(0, libc::TIOCSCTTY as libc::c_ulong, 0);
            Ok(())
        });
    }
    let Ok(mut child) = cmd.spawn() else {
        return 222;
    };
    drop(cmd); // closes our copies of the slave side

    let mut raw = saved;
    unsafe {
        libc::cfmakeraw(&mut raw);
        libc::tcsetattr(0, libc::TCSADRAIN, &raw);
        libc::signal(
            libc::SIGWINCH,
            on_resize as extern "C" fn(libc::c_int) as libc::sighandler_t,
        );
        libc::fcntl(master, libc::F_SETFL, libc::O_NONBLOCK);
    }
    let _restore = Raw(saved);
    let mut pty = unsafe { File::from_raw_fd(master) };
    let mut stdin = ManuallyDrop::new(unsafe { File::from_raw_fd(0) });
    let mut stdout = ManuallyDrop::new(unsafe { File::from_raw_fd(1) });
    // start with an empty screen (old text stays in scrollback) so our model matches
    let _ = write!(stdout, "{}\x1b[H", "\n".repeat(ws.ws_row as usize));

    let (ask, answers) = worker();
    let (ask_doc, doc_answers) = doc_worker();
    let mut ui = Ui {
        screen: vt100::Parser::new(ws.ws_row, ws.ws_col, 0),
        carry: vec![],
        start: None,
        typed: false,
        fresh: false,
        enabled: true,
        details: None,
        shown: false,
        force: false,
        line: String::new(),
        list: None,
        sel: 0,
        moved: false,
        drawn: vec![],
        cwd: ".".into(),
        env: None,
        env_file: env_file.clone(),
        docs: HashMap::new(),
        asked: String::new(),
        ask_doc,
    };
    let (mut seq, mut waiting) = (0u64, false);
    let mut pending: Vec<u8> = vec![]; // input not yet accepted by the shell
    let mut buf = [0u8; 16384];

    loop {
        let events = libc::POLLIN | if pending.is_empty() { 0 } else { libc::POLLOUT };
        let mut fds = [
            libc::pollfd {
                fd: 0,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: master,
                events,
                revents: 0,
            },
        ];
        let reading = !ui.asked.is_empty() && !ui.docs.contains_key(&ui.asked);
        let timeout = if waiting {
            10
        } else if reading {
            40
        } else {
            -1
        };
        unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout) };
        let mut out = vec![];
        let mut redraw = false;

        if RESIZED.swap(false, Ordering::Relaxed) {
            let ws = winsize();
            unsafe { libc::ioctl(master, libc::TIOCSWINSZ, &ws) };
            ui.erase(&mut out);
            ui.screen.set_size(ws.ws_row, ws.ws_col);
            ui.typed = false;
            ui.close();
        }

        if fds[0].revents != 0 {
            let n = stdin.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            pending.extend(ui.key(&buf[..n]));
            if !ui.typed {
                ui.erase(&mut out);
                ui.close();
            } else if pending.is_empty() {
                ui.erase(&mut out);
                redraw = true;
                if ui.force && ui.enabled {
                    ui.force = false;
                    if let Some(line) = ui.input() {
                        seq += 1;
                        ui.line = line.clone();
                        let _ = ask.send((seq, line, ui.cwd.clone(), ui.env.take()));
                        waiting = true;
                    }
                }
            }
        }

        if !pending.is_empty() {
            if let Ok(n) = pty.write(&pending) {
                pending.drain(..n);
            }
        }

        if fds[1].revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
            match pty.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    ui.erase(&mut out);
                    ui.output(&buf[..n], &mut out);
                    redraw = true;
                    let line = if ui.typed && ui.enabled {
                        ui.input()
                    } else {
                        None
                    };
                    // suggestions start once the command name is finished
                    match line.filter(|l| l.trim_start().contains(' ')) {
                        Some(line) if line != ui.line => {
                            seq += 1;
                            ui.line = line.clone();
                            let _ = ask.send((seq, line, ui.cwd.clone(), ui.env.take()));
                            waiting = true;
                        }
                        Some(_) => {}
                        None => ui.close(),
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => break,
            }
        }

        if waiting {
            // a short wait lets the echo and the panel go out in one write
            let mut reply = answers
                .recv_timeout(Duration::from_millis(if redraw { 15 } else { 0 }))
                .ok();
            while let Ok(newer) = answers.try_recv() {
                reply = Some(newer);
            }
            if let Some(r) = reply.filter(|r| r.seq == seq) {
                waiting = false;
                if !ui.line.is_empty() {
                    ui.erase(&mut out);
                    ui.list = Some(r);
                    ui.sel = 0;
                    ui.moved = false;
                    ui.fresh = true;
                    redraw = true;
                }
            }
        }

        while let Ok((key, text)) = doc_answers.try_recv() {
            if ui.shown && key == ui.asked {
                ui.erase(&mut out);
                redraw = true;
            }
            ui.docs.insert(key, text);
        }

        if redraw {
            ui.draw(&mut out);
        }
        if !out.is_empty() {
            let mut frame = b"\x1b[?2026h".to_vec(); // synchronised update where supported
            frame.append(&mut out);
            frame.extend_from_slice(b"\x1b[?2026l");
            if stdout.write_all(&frame).is_err() {
                break;
            }
        }
    }

    let _ = std::fs::remove_file(env_file);
    child.wait().ok().and_then(|s| s.code()).unwrap_or(0)
}
