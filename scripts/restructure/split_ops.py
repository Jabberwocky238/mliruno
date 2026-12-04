#!/usr/bin/env python3
"""SPEC phase 1: `src/dialects/<d>.rs` -> `src/dialects/<d>/`: one file per op (`<op>.rs`: its
struct and the impls of it), `_types.rs` (the dialect's other types and their impls),
`_syntax.rs` (what several ops share: functions, consts, modules), `mod.rs` (the dialect's
declaration, its uses, `mod` / `pub use` of the files, its tests).

    python3 scripts/restructure/split_ops.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
D = ROOT / "crates/mlirformat/src/dialects"
KEYWORDS = set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen".split())


def skip_lit(t, i):
    """Index past the literal or comment at `i`, or `i` itself"""
    if t.startswith("//", i):
        j = t.find("\n", i)
        return len(t) if j < 0 else j
    if t.startswith("/*", i):
        depth, j = 0, i
        while j < len(t):
            if t.startswith("/*", j):
                depth += 1
                j += 2
            elif t.startswith("*/", j):
                depth -= 1
                j += 2
                if depth == 0:
                    return j
            else:
                j += 1
        return j
    m = re.match(r'b?r(#*)"', t[i:i + 12])
    if m and (i == 0 or not (t[i - 1].isalnum() or t[i - 1] == "_")):
        end = '"' + m[1]
        j = t.find(end, i + len(m[0]))
        return len(t) if j < 0 else j + len(end)
    if t[i] == '"' or (t[i] == "b" and t.startswith('b"', i) and (i == 0 or not t[i - 1].isalnum())):
        j = i + (2 if t[i] == "b" else 1)
        while j < len(t):
            if t[j] == "\\":
                j += 2
                continue
            if t[j] == '"':
                return j + 1
            j += 1
        return j
    if t[i] == "'":
        m = re.match(r"'(\\u\{[0-9a-fA-F]+\}|\\x[0-9a-fA-F]{2}|\\.|[^\\'])'", t[i:i + 14])
        if m:
            return i + len(m[0])
    return i


def items(text):
    """The top-level items of a file: (start, end) each, with their attributes and comments"""
    out, i, start, depth = [], 0, None, 0
    n = len(text)
    while i < n:
        j = skip_lit(text, i)
        if j != i:
            if start is None and text.startswith("//", i) and (i == 0 or text[i - 1] == "\n"):
                start = i
            i = j
            continue
        c = text[i]
        if start is None and not c.isspace():
            start = i
        if c in "{([":
            depth += 1
        elif c in "})]":
            depth -= 1
            if depth == 0 and c == "}" and start is not None:
                # an item ends at its block, unless `;` or `else`.. follow (a `{..};` const)
                k = i + 1
                while k < n and text[k] in " \t":
                    k += 1
                if k < n and text[k] == ";":
                    k += 1
                head = text[start:i]
                if not re.match(r"(pub(\([^)]*\))?\s+)?(const|static|let)\b(?!\s+(unsafe\s+)?fn)", strip_attrs(head)) or (k > i + 1):
                    out.append((start, k))
                    start = None
                    i = k
                    continue
        elif c == ";" and depth == 0 and start is not None:
            out.append((start, i + 1))
            start = None
        i += 1
    return out


def strip_attrs(item):
    """The item without its leading attributes, doc and comments"""
    s = item.lstrip()
    while True:
        if s.startswith("#["):
            depth, j = 0, 1
            while j < len(s):
                k = skip_lit(s, j)
                if k != j:
                    j = k
                    continue
                if s[j] == "[":
                    depth += 1
                elif s[j] == "]":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            s = s[j + 1:].lstrip()
        elif s.startswith("//"):
            j = s.find("\n")
            s = s[j + 1:].lstrip() if j >= 0 else ""
        else:
            return s


def file_name(op, ns):
    m = op[len(ns) + 1:]
    m = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", m)
    m = re.sub(r"(?<=[A-Z])([A-Z][a-z])", r"_\1", m)
    return re.sub(r"[^a-z0-9_]", "_", m.replace(".", "_").lower())


def modname(f):
    return f"r#{f}" if f in KEYWORDS else f


def deepen(item):
    """`super::x` in a file one level deeper: `crate::dialects::x`; inside a nested `mod { .. }`
    a `super::` names the file's own module and stays"""
    out, i = [], 0
    for m in re.finditer(r"\bmod\s+\w+\s*\{", item):
        if m.start() < i:
            continue
        end = m.end() - 1
        depth, j = 0, end
        while j < len(item):
            k = skip_lit(item, j)
            if k != j:
                j = k
                continue
            if item[j] == "{":
                depth += 1
            elif item[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        out.append(re.sub(r"(?<![\w:])super::", "crate::dialects::", item[i:m.start()]))
        out.append(item[m.start():j + 1])
        i = j + 1
    out.append(re.sub(r"(?<![\w:])super::", "crate::dialects::", item[i:]))
    return "".join(out)


def open_members(item):
    """Methods and consts of an inherent impl, fields of a struct, without a visibility:
    `pub(super)`, for the dialect's other files"""
    head = strip_attrs(item)
    if re.match(r"(unsafe\s+)?impl\b", head):
        decl = head[: head.index("{")] if "{" in head else head
        if re.search(r"\sfor\s", decl):
            return item
        return re.sub(r"(?m)^(    )((?:const |unsafe |async )*fn |const [A-Z_][A-Z0-9_]*\s*:|type )", r"\1pub(super) \2", item)
    if re.match(r"(pub(\([^)]*\))?\s+)?struct\b", head):
        return re.sub(r"(?m)^(    )(?!pub\b)(r#\w+|[a-z_]\w*)(\s*:)", r"\1pub(super) \2\3", item)
    return item


def private_to_super(item):
    """A private top-level item, seen by the dialect's other files: `pub(super)`"""
    item = open_members(item)
    head = strip_attrs(item)
    if re.match(r"(pub\b|impl\b|use\b|#|mod\s+tests\b|macro_rules!)", head):
        return item
    m = re.match(r"(const|static|fn|struct|enum|type|trait|mod|unsafe fn|const fn)\b", head)
    if not m:
        return item
    at = item.index(head)
    return item[:at] + "pub(super) " + item[at:]


def split(path):
    ns = path.stem
    text = path.read_text()
    inner = re.findall(r"(?m)^#!\[[^\n]*\]\n", text)
    body = re.sub(r"(?m)^#!\[[^\n]*\]\n", "", text)
    m = re.match(r"((?://![^\n]*\n|\s*\n)*)", body)
    doc, body = m[1].strip("\n"), body[m.end():]
    spans = items(body)
    pieces = [body[s:e] for s, e in spans]
    # the op structs: name -> file
    # names an op file must not take: crates, and what the dialect imports
    taken = {"alloc", "core", "std", "serde", "smallvec", "moremath", "thiserror", "mlirformat", "crate", "mlir"}
    for p in pieces:
        for u in re.findall(r"\buse\s+([^;]*);", strip_attrs(p)) if re.match(r"(pub(\([^)]*\))?\s+)?use\b", strip_attrs(p)) else []:
            taken |= set(re.findall(r"(\w+)\s*(?:[,}]|$)", u))
    for p in pieces:
        t = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|type|union|trait|fn|const|static)\s+(\w+)", strip_attrs(p))
        if t:
            taken.add(t[1])
    ops = {}
    for p in pieces:
        h = re.search(r'#\[mlir::op\("([^"]+)"', p)
        if h:
            s = re.search(r"\b(?:pub\s+)?struct\s+(\w+)", strip_attrs(p))
            if s:
                f = file_name(h[1], h[1].split(".")[0])
                if f[0].isdigit() or f in taken:
                    f = "op_" + f
                ops[s[1]] = f
    types = set()
    for p in pieces:
        s = strip_attrs(p)
        mm = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|type|union|trait)\s+(\w+)", s)
        if mm and mm[1] not in ops and "#[mlir::dialect(" not in p:
            types.add(mm[1])
    files = {}
    root = {"uses": [], "decl": [], "tests": []}
    for p in pieces:
        s = strip_attrs(p)
        if re.match(r"(pub(\([^)]*\))?\s+)?use\b", s):
            root["uses"].append(p)
            continue
        if "#[mlir::dialect(" in p:
            root["decl"].append(p)
            continue
        if re.match(r"mod\s+tests\b", s) or "#[cfg(test)]" in p.split(s)[0]:
            root["tests"].append(p)
            continue
        target = None
        st = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|type|union|trait)\s+(\w+)", s)
        if st:
            target = ops.get(st[1]) or "_types"
        im = re.match(r"(?:unsafe\s+)?impl\b", s)
        if im:
            head = s[: s.index("{")] if "{" in s else s
            head = re.sub(r"^(?:unsafe\s+)?impl\s*(<(?:[^<>]|<[^<>]*>)*>)?", "", head)
            self_ty = head.split(" for ", 1)[1] if " for " in head else head
            name = re.match(r"\s*(?:[\w:]+::)?(\w+)", self_ty)
            name = name[1] if name else ""
            target = ops.get(name) or ("_types" if name in types else "_syntax")
        if target is None:
            target = "_syntax"
        files.setdefault(target, []).append(p)
    # write
    out = D / ns
    if out.exists():
        sys.exit(f"{out} exists")
    out.mkdir()
    head = "".join(inner)
    for f, ps in files.items():
        txt = head + "use super::*;\n\n" + "\n\n".join(deepen(private_to_super(p)).strip("\n") for p in ps) + "\n"
        (out / f"{f}.rs").write_text(txt)
    mods = []
    for f in sorted(files, key=lambda x: (not x.startswith("_"), x)):
        public = any(re.match(r"pub\s", strip_attrs(p)) for p in files[f])
        mods.append(f"mod {modname(f)};\n{'pub use' if public else 'use'} {modname(f)}::*;")
    parts = [doc, "".join(inner).strip("\n"), "\n".join(deepen(u).strip("\n") for u in root["uses"]), "\n".join(mods), "\n\n".join(deepen(x).strip("\n") for x in root["decl"]), "\n\n".join(x.strip("\n") for x in root["tests"])]
    (out / "mod.rs").write_text("\n\n".join(x for x in parts if x) + "\n")
    path.unlink()
    return len(files)


def main():
    total = 0
    for f in sorted(D.glob("*.rs")):
        if f.name in ("mod.rs", "hand.rs"):
            continue
        n = split(f)
        total += n
        print(f"{f.stem}: {n} files")
    print(f"{total} files")


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
