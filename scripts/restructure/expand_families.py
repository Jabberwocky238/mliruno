#!/usr/bin/env python3
"""SPEC phase 1: no `macro_rules!` drives `#[mlir::op]`. Each family macro of
`crates/mlirformat/src/dialects/` that writes op structs is expanded where it is invoked, by
rustc itself (`-Zunpretty=expanded`, the proc-macro attributes made inert tool attributes for
the run), and the macro is deleted: the op structs are written out.

    python3 scripts/restructure/expand_families.py
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DIALECTS = ROOT / "crates/mlirformat/src/dialects"
BUILTIN = {"doc", "inline", "allow", "warn", "deny", "cfg", "cfg_attr", "must_use", "deprecated", "repr", "non_exhaustive", "track_caller", "cold", "rustfmt", "expect"}


def block_end(text, open_at):
    """Index just past the group opening at `open_at` (`{`, `(` or `[`)"""
    pairs = {"{": "}", "(": ")", "[": "]"}
    stack, i, quote = [], open_at, None
    while i < len(text):
        c = text[i]
        if quote:
            if c == "\\":
                i += 2
                continue
            if c == quote:
                quote = None
        elif c == '"':
            quote = '"'
        elif c == "/" and text.startswith("//", i):
            i = text.index("\n", i)
            continue
        elif c in pairs:
            stack.append(pairs[c])
        elif c in ")]}":
            stack.pop()
            if not stack:
                return i + 1
        i += 1
    raise ValueError("unbalanced")


def macros(text):
    """(name, start, end) of each `macro_rules!` at the start of a line"""
    out = []
    for m in re.finditer(r"(?m)^([ \t]*)macro_rules!\s+(\w+)\s*\{", text):
        end = block_end(text, m.end() - 1)
        out.append((m[2], m.start(), end, m[1]))
    return out


def inert(text):
    """Proc-macro attributes as inert tool attributes: `#[mlir::op(` -> `#[keep::mlir__op(`"""
    def sub(m):
        path = m[1]
        if path in BUILTIN:
            return m[0]
        return "#[keep::" + path.replace("::", "__")
    return re.sub(r"#\[\s*([A-Za-z_][\w:]*)", sub, text)


KEPT = ("alloc::vec", "alloc::format", "format", "write", "writeln", "vec")
DELIMS = {"(": "p", "[": "b", "{": "c"}
CLOSE = {"p": ")", "b": "]", "c": "}"}


def keep_macros(text):
    """`alloc::vec![a, b]` -> `__kmac__alloc__vec__b(a, b)`: std's macros stay as written"""
    out, i = [], 0
    pat = re.compile(r"\b(" + "|".join(re.escape(k) for k in sorted(KEPT, key=len, reverse=True)) + r")!\s*([\(\[\{])")
    while True:
        m = pat.search(text, i)
        if not m:
            out.append(text[i:])
            return "".join(out)
        end = block_end(text, m.end() - 1)
        out.append(text[i:m.start()])
        inner = keep_macros(text[m.end():end - 1])
        out.append(f"__kmac__{m[1].replace('::', '__')}__{DELIMS[m[2]]}({inner})")
        i = end


def put_macros(text):
    out, i = [], 0
    pat = re.compile(r"__kmac__(\w+?)__([pbc])\(")
    while True:
        m = pat.search(text, i)
        if not m:
            out.append(text[i:])
            return "".join(out)
        end = block_end(text, m.end() - 1)
        out.append(text[i:m.start()])
        open_ = {v: k for k, v in DELIMS.items()}[m[2]]
        out.append(f"{m[1].replace('__', '::')}!{open_}{put_macros(text[m.end():end - 1])}{CLOSE[m[2]]}")
        i = end


def live(text):
    return re.sub(r"#\[keep::([\w]+)", lambda m: "#[" + m[1].replace("__", "::"), text)


def tidy(item):
    """rustc's pretty printing of an attribute spans lines; one line each again"""
    out, i = [], 0
    while i < len(item):
        if item.startswith("#[", i):
            end = block_end(item, i + 1)
            attr = re.sub(r"\n\s*", " ", item[i:end])
            out.append(attr)
            i = end
        else:
            out.append(item[i])
            i += 1
    return "".join(out)


def inline_includes(path, text):
    """`include!("x.rs");` of a file beside this one, as its text (the included file goes)"""
    gone = []

    def sub(m):
        f = path.parent / m[2]
        gone.append(f)
        return f.read_text()
    return re.sub(r'(?m)^([ \t]*)include!\("([^"]+)"\);[ \t]*$', sub, text), gone


def expand_file(path):
    text, included = inline_includes(path, path.read_text())
    all_macros = macros(text)
    family = [(n, s, e, ind) for n, s, e, ind in all_macros if "#[mlir::op(" in text[s:e]]
    if not family:
        return 0
    for f in included:
        f.unlink()
    names = {n for n, *_ in family}
    # invocations of the families, at item level: `name! { .. }` / `name!(..);` / `name![..];`
    calls = []
    for m in re.finditer(r"(?m)^([ \t]*)(" + "|".join(map(re.escape, names)) + r")!\s*([\{\(\[])", text):
        if any(s <= m.start() < e for _, s, e, _ in all_macros):
            continue
        end = block_end(text, m.end() - 1)
        if end < len(text) and text[end] == ";":
            end += 1
        calls.append((m.start(), end))
    defs = "\n".join(text[s:e] for _, s, e, _ in all_macros)
    src = ["#![feature(register_tool)]", "#![register_tool(keep)]", "#![allow(unused)]", keep_macros(inert(defs))]
    for k, (s, e) in enumerate(calls):
        src.append(f"const __MARK_{k}: () = ();")
        src.append(keep_macros(inert(text[s:e])))
    src.append(f"const __MARK_{len(calls)}: () = ();")
    with tempfile.NamedTemporaryFile("w", suffix=".rs", delete=False) as f:
        f.write("\n".join(src))
        tmp = f.name
    p = subprocess.run(["rustc", "-Zunpretty=expanded", "--edition", "2024", "--crate-type", "lib", tmp], capture_output=True, text=True)
    out = p.stdout
    if "__MARK_0" not in out:
        sys.exit(f"{path.name}: rustc did not expand:\n{p.stderr[:2000]}")
    pieces = []
    for k in range(len(calls)):
        a = out.index(f"const __MARK_{k}: () = ();") + len(f"const __MARK_{k}: () = ();")
        b = out.index(f"const __MARK_{k + 1}: () = ();")
        piece = put_macros(live(tidy(out[a:b].strip("\n"))))
        # rustc writes non-ASCII as `\u{..}` escapes: the characters again
        piece = re.sub(r"\\u\{([0-9a-f]{2,6})\}", lambda m: chr(int(m[1], 16)) if int(m[1], 16) > 0x7f else m[0], piece)
        pieces.append(piece)
    # write back: calls replaced by their expansion, the families deleted (from the end back)
    edits = [(s, e, piece + "\n") for (s, e), piece in zip(calls, pieces)]
    edits += [(s, e, "") for _, s, e, _ in family]
    for s, e, new in sorted(edits, key=lambda x: -x[0]):
        # a deleted macro takes its trailing newline with it
        if new == "" and e < len(text) and text[e] == "\n":
            e += 1
        text = text[:s] + new + text[e:]
    path.write_text(text)
    return len(calls)


def main():
    total = 0
    for f in sorted(DIALECTS.glob("*.rs")):
        n = expand_file(f)
        if n:
            print(f"{f.name}: {n} invocations expanded")
        total += n
    print(f"{total} invocations expanded")


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
