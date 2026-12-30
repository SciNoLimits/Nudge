#!/usr/bin/env python3
"""Nudge engine. Prints: length of the token to replace, then value<TAB>description."""
import hashlib, json, os, re, shlex, signal, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache") / "nudge"
TOKEN = r'''(?:\\.|"(?:\\.|[^"\\])*"?|'[^']*'?|[^\s"'\\;|&<>])+|[;|&]+|[<>]+'''
WRAPPERS = {"sudo", "time", "nohup", "env", "nice", "watch", "xargs", "exec"}

def node():
    return {"d": "", "gens": [], "sub": {}, "opt": {}}

def load_specs():
    root, gens = node(), {}
    user = Path.home() / ".config/nudge"
    for f in [HERE / "commands.spec", *sorted(user.glob("*.spec"))]:
        try:
            text = f.read_text()
        except (OSError, UnicodeError):
            continue
        stack = [(-1, root)]
        for line in text.splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            if line.startswith("@"):
                name, _, cmd = line[1:].partition("=")
                gens[name.strip()] = cmd.strip()
                continue
            indent = len(line) - len(line.lstrip())
            head, _, desc = line.strip().partition(" : ")
            names, *refs = head.split()
            while stack[-1][0] >= indent:
                stack.pop()
            parent = stack[-1][1]
            used = [r[1:] for r in refs if r.startswith("@")]
            if names.startswith("-"):
                for n in names.split(","):
                    parent["opt"][n] = (desc, used[0] if used else None)
                continue
            for n in names.split(","):
                child = parent["sub"].setdefault(n, node())
                child["d"] = desc or child["d"]
                child["gens"] = used or child["gens"]
                stack.append((indent, child))
    return root, gens

def run(argv, shell=False, timeout=2):
    env = {**os.environ, "MANWIDTH": "200", "MANPAGER": "cat", "GIT_OPTIONAL_LOCKS": "0"}
    try:
        p = subprocess.Popen(argv, shell=shell, env=env, start_new_session=True,
                             stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=subprocess.DEVNULL)
    except OSError:
        return ""
    try:
        return p.communicate(timeout=timeout)[0].decode(errors="replace")
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        p.communicate()
        return ""

def cached(key, ttl, make):
    ctx = [key, os.getcwd()] + [os.environ.get(v, "") for v in ("ROS_DOMAIN_ID", "DOCKER_HOST", "KUBECONFIG")]
    f = CACHE / hashlib.sha1("\0".join(ctx).encode()).hexdigest()
    try:
        if time.time() - f.stat().st_mtime < ttl:
            return json.loads(f.read_text())
    except (OSError, ValueError):
        pass
    value = make()
    try:
        CACHE.mkdir(mode=0o700, parents=True, exist_ok=True)
        f.write_text(json.dumps(value))
    except OSError:
        pass
    return value

def man_options(path):
    """Read options from man pages. The command itself is never executed."""
    if not all(re.fullmatch(r"\w[\w.+-]*", p) for p in path):
        return []
    def parse():
        text = run(["man", "--", "-".join(path)])
        text = re.sub(r".\x08", "", text)
        lines, found = text.splitlines(), {}
        for i, line in enumerate(lines):
            m = re.match(r"\s{2,}(-.*)$", line)
            if not m:
                continue
            flags, *rest = re.split(r"\s{2,}", m[1], maxsplit=1)
            desc = rest[0] if rest else (lines[i + 1].strip() if i + 1 < len(lines) else "")
            for flag in re.findall(r"(?<![\w-])--?[A-Za-z0-9?][\w-]*", flags):
                found.setdefault(flag, desc[:60])
        return list(found.items())
    return cached("man " + " ".join(path), 7 * 86400, parse)

def unquote(s):
    s = re.sub(r'''^["']|["']$''', "", s)
    return re.sub(r"\\(.)", r"\1", s)

def quote(s):
    s = "".join(c for c in s if c.isprintable())
    q = re.sub(r'''([\s"'\\$&;|<>()*?\[\]{}#`!^])''', r"\\\1", s)
    return "\\" + q if q.startswith("~") else q

def paths(cur, dirs_only=False):
    raw = unquote(cur)
    head = raw[:raw.rfind("/") + 1]
    tail = raw[len(head):]
    try:
        with os.scandir(os.path.expanduser(head or ".")) as it:
            entries = sorted(it, key=lambda e: e.name)
    except OSError:
        return []
    prefix = "~/" + quote(head[2:]) if head.startswith("~/") else quote(head)
    out = []
    for e in entries:
        if e.name.startswith(".") and not tail.startswith("."):
            continue
        is_dir = e.is_dir()
        if dirs_only and not is_dir:
            continue
        out.append((prefix + quote(e.name) + ("/" if is_dir else ""), "dir" if is_dir else "file"))
    return out

def commands():
    seen = set()
    for d in os.environ.get("PATH", "").split(":"):
        try:
            seen.update(os.listdir(d or "."))
        except OSError:
            pass
    return [(quote(c), "") for c in sorted(seen)]

def values(name, gens, cur, prev):
    if name in ("files", "dirs"):
        return paths(cur, name == "dirs")
    if name == "commands":
        return commands()
    cmd = gens.get(name)
    if not cmd:
        return []
    cmd = cmd.replace("{}", shlex.quote(unquote(prev)))
    lines = cached("gen " + cmd, 10, lambda: run(cmd, shell=True, timeout=3).splitlines())
    out = []
    for line in lines:
        value, _, desc = line.strip().partition("\t")
        if value:
            out.append((quote(value), desc.strip()))
    return out

def match(items, cur):
    low = unquote(cur).lower()
    pre, mid = [], []
    for value, desc in dict(items).items():
        v = unquote(value).lower()
        if value == cur:
            continue
        if v.startswith(low):
            pre.append((value, desc))
        elif low in v:
            mid.append((value, desc))
    return pre + mid

def suggest(line, root, gens):
    words = re.findall(TOKEN, line)
    cur = words.pop() if words and line.endswith(words[-1]) and not re.fullmatch(r"[;|&<>]+", words[-1]) else ""
    for i in range(len(words) - 1, -1, -1):
        if re.fullmatch(r"[;|&]+", words[i]):
            words = words[i + 1:]
            break
    while words and (words[0] in WRAPPERS or re.match(r"\w+=", words[0])):
        words.pop(0)
        while words and words[0].startswith("-"):
            words.pop(0)
    if cur.startswith("$"):
        return cur, match([("$" + k, "variable") for k in sorted(os.environ)], cur)
    if words and re.fullmatch(r"[<>]+", words[-1]):
        return cur, match(paths(cur), cur)
    if not words:
        if "/" in cur:
            return cur, match(paths(cur), cur)
        if not cur:
            return cur, []
        return cur, match([(k, v["d"]) for k, v in root["sub"].items()] + 
                          [c for c in commands() if c[0] not in root["sub"]], cur)
    name = os.path.basename(words[0])
    here, path, pos, pending = root["sub"].get(name, node()), [name], [], None
    for w in words[1:]:
        if pending:
            pending = None
        elif w.startswith("-"):
            opt = here["opt"].get(w)
            pending = opt[1] if opt else None
        elif w in here["sub"] and not pos:
            here = here["sub"][w]
            path.append(w)
        else:
            pos.append(w)
    if pending:
        return cur, match(values(pending, gens, cur, ""), cur)
    if cur.startswith("--") and "=" in cur:
        flag, _, val = cur.partition("=")
        opt = here["opt"].get(flag)
        found = values(opt[1] if opt and opt[1] else "files", gens, val, "")
        return val, match(found, val)
    if cur.startswith("-"):
        found = [(k, v[0]) for k, v in here["opt"].items()]
        found += man_options(path) or man_options(path[:1])
        have = {}
        for k, d in found:
            have.setdefault(k, d)
        return cur, match([(k, d) for k, d in have.items() if k not in words], cur)
    found = [] if pos else [(k, v["d"]) for k, v in here["sub"].items()]
    if here["gens"]:
        g = here["gens"][min(len(pos), len(here["gens"]) - 1)]
        found += values(g, gens, cur, pos[-1] if pos else "")
    elif not here["sub"]:
        found = paths(cur)
    return cur, match(found, cur)

def main():
    try:
        cur, items = suggest(sys.argv[1] if len(sys.argv) > 1 else "", *load_specs())
    except Exception as e:  # a completion failure must never break the shell
        if os.environ.get("NUDGE_DEBUG"):
            raise
        cur, items = "", []
    print(len(cur))
    for value, desc in items[:200]:
        print(value, " ".join(desc.split()), sep="\t")

if __name__ == "__main__":
    main()
