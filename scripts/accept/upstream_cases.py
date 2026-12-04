#!/usr/bin/env python3
"""SPEC phase 1, P1-10: a case for each op that has none yet, from upstream's own tests
(`~/llvm-project/mlir/test/**/*.mlir`, llvm-project 23.1.5): of the pieces of the files that use
the op (each `// -----` split, and in it each top-level op with the file's aliases and the top-level ops whose symbols it refers to) the smallest
mlir-opt 23.1.5 reads and verifies as it stands, with the op in it; where every such piece is
too big, the smallest cut down line by line while mlir-opt still takes it.

    python3 scripts/accept/upstream_cases.py [--dialect NS ..] [--jobs N] [--max BYTES]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, sound, tests_block  # noqa: E402

UPSTREAM = Path(os.environ.get("MLIR_TEST", str(Path.home() / "llvm-project/mlir/test")))
# files someone has changed and not committed: not written into
BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())

ALIAS = re.compile(r"^[#!][\w$.-]+\s*=")


def tops(chunk):
    """The aliases of `chunk`, and its top-level ops (a line at column 0 starts one; `}` and
    comments at column 0 do not)"""
    aliases, items, cur = [], [], None
    for line in chunk.split("\n"):
        if ALIAS.match(line):
            aliases.append(line)
            cur = None
        elif line and not line[0].isspace() and not line.startswith(("}", "//", ")")):
            cur = [line]
            items.append(cur)
        elif cur is not None:
            cur.append(line)
    return "\n".join(aliases), ["\n".join(i).rstrip() + "\n" for i in items]


def defines(item):
    """The symbol the first line of a top-level op names (`shard.grid @grid0(..)`), if any"""
    m = re.search(r"@([\w$.-]+)", item.split("\n", 1)[0])
    return m[1] if m else None


def with_symbols(item, items):
    """`item` after the other top-level ops whose symbols it refers to (a grid, a global, a
    callee)"""
    refs = set(re.findall(r"@([\w$.-]+)", item))
    own = defines(item)
    need = [o for o in items if o is not item and defines(o) in refs and defines(o) != own]
    return "".join(need) + item


def clean(text):
    """`text` without the test's directive comments (RUN, CHECK, expected-*)"""
    out = [l for l in text.split("\n") if not re.match(r"\s*//\s*(RUN|CHECK|expected-|REQUIRES|XFAIL|UNSUPPORTED)", l)]
    return "\n".join(out).strip("\n") + "\n"


def uses(text, name):
    return re.search(r'(?<![\w.])"?' + re.escape(name) + r'(?![\w.])', text) is not None


def pieces(files, name, limit):
    seen = set()
    for f in files:
        try:
            text = f.read_text()
        except (UnicodeDecodeError, OSError):
            continue
        if "expected-error" in text and "// -----" not in text:
            continue
        for chunk in text.split("// -----"):
            if not uses(chunk, name) or "expected-error" in chunk:
                continue
            aliases, items = tops(clean(chunk))
            for it in items:
                if uses(it, name):
                    p = with_symbols(it, items)
                    p = (aliases + "\n" + p if aliases else p)
                    if len(p) <= limit and p not in seen:
                        seen.add(p)
                        yield p
            whole = clean(chunk)
            if len(whole) <= limit and whole not in seen:
                seen.add(whole)
                yield whole


def takes(text, name):
    """(custom, generic) if mlir-opt reads and verifies `text` and `name` is in it"""
    rc, custom, _ = run([], text)
    if rc:
        return None
    rc, generic, _ = run(["--mlir-print-op-generic"], text)
    return (custom, generic) if rc == 0 and f'"{name}"' in generic and sound(text, custom) else None


def shrink(text, name):
    """`text` with as many lines dropped as leave it taken (`takes`): runs of lines first, of
    half the lines down to one"""
    lines = text.rstrip("\n").split("\n")
    n = len(lines) // 2
    while n >= 1:
        i = 0
        while i < len(lines):
            trial = lines[:i] + lines[i + n:]
            if trial and takes("\n".join(trial) + "\n", name):
                lines = trial
            else:
                i += n
        n //= 2
    return "\n".join(lines) + "\n"


def case_for(item):
    name, files, limit = item
    for p in sorted(pieces(files, name, limit), key=len)[:40]:
        got = takes(p, name)
        if got:
            return name, (p, *got)
    # only bigger pieces: the smallest taken, cut down
    for p in sorted(pieces(files, name, 40 * limit), key=len)[:8]:
        if len(p) > limit and takes(p, name):
            small = shrink(p, name)
            got = takes(small, name)
            if got and len(small) <= limit:
                return name, (small, *got)
    return name, None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--max", type=int, default=3000)
    opts = ap.parse_args()
    todo = {}
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if "mlir_cases!" in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            if not opts.dialect or m[1].split(".")[0] in opts.dialect:
                todo[m[1]] = f
    texts = {}
    for f in sorted(UPSTREAM.rglob("*.mlir")):
        try:
            texts[f] = f.read_text()
        except (UnicodeDecodeError, OSError):
            pass
    work = []
    for name in todo:
        files = [f for f, t in texts.items() if name in t and uses(t, name)]
        if files:
            work.append((name, files, opts.max))
    with ThreadPoolExecutor(opts.jobs) as pool:
        found = list(pool.map(case_for, work))
    by_file = {}
    for name, best in found:
        if best:
            by_file.setdefault(todo[name], []).append((name, best))
    for f, cases in by_file.items():
        block = []
        for name, (text, custom, generic) in cases:
            base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            block.append(("accept", f"{base}_upstream", text, custom, generic))
        f.write_text(f.read_text().rstrip("\n") + "\n\n" + tests_block(block))
    print(f"{sum(len(v) for v in by_file.values())} of {len(todo)} ops ({len(work)} used upstream) got a case from upstream's tests")


if __name__ == "__main__":
    main()
