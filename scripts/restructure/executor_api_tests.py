#!/usr/bin/env python3
"""mlirformat's tests on the executor API: `parse(src, x)`, `parse_file(src, name, x)`,
`parse_op(aliases, src, x)`, `print(item, source, aliases, x)` in place of the `_in` pairs and
`show*` (moremath::ThreadSingle in the tests)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
X = "&moremath::ThreadSingle"


def close(text, open_at):
    depth, i, q = 0, open_at, False
    while i < len(text):
        c = text[i]
        if q:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                q = False
        elif c == '"' and text[i - 1] != "'":
            q = True
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError


def args(s):
    out, d, cur, q = [], 0, "", False
    for i, c in enumerate(s):
        if q:
            cur += c
            if c == '"' and s[i - 1] != "\\":
                q = False
            continue
        if c == '"':
            q = True
        elif c in "([{":
            d += 1
        elif c in ")]}":
            d -= 1
        if c == "," and d == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


RECV = r"(?:\bopt|MlirOpt::\w+\(\)|\bself\.opt|\bo)"


def rewrite(text):
    pat = re.compile(RECV + r"\.(parse|parse_file|parse_op|parse_op_in|show|show_in|show_from)\(")
    out, i = [], 0
    while True:
        m = pat.search(text, i)
        if not m:
            out.append(text[i:])
            return "".join(out)
        end = close(text, m.end() - 1)
        a = args(text[m.end():end])
        recv = text[m.start():m.start() + m.group(0).index("." + m[1] + "(")]
        tail_end = end + 1
        kind = m[1]
        if kind == "parse":
            new = f"{recv}.parse({', '.join(a + [X])})"
        elif kind == "parse_file":
            new = f"{recv}.parse_file({', '.join(a + [X])})"
        elif kind == "parse_op":
            new = f"{recv}.parse_op(&[], {', '.join(a)}, {X})"
        elif kind == "parse_op_in":
            new = f"{recv}.parse_op({', '.join(a)}, {X})"
        else:
            if kind == "show":
                item, source, aliases = a[0], "None", "&[]"
            elif kind == "show_from":
                item, source, aliases = a[0], f"Some({a[1]})", "&[]"
            else:
                aliases, source, item = a[0], f"Some({a[1]})", a[2]
            new = f"{recv}.print({item}, {source}, {aliases}, {X}).unwrap()"
            if text.startswith(".to_string()", tail_end):
                tail_end += len(".to_string()")
        out.append(text[i:m.start()])
        out.append(new)
        i = tail_end


def main():
    for f in sorted((ROOT / "crates/mlirformat/tests").rglob("*.rs")):
        t = f.read_text()
        u = rewrite(t)
        if u != t:
            f.write_text(u)
            print("rewrote", f.relative_to(ROOT))


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
