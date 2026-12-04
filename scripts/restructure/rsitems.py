"""Top-level items of a Rust source file, for the restructuring scripts (no code of the crate runs).

`items(src)` cuts a file into its inner header (`//!` lines, `#![...]`) and its top-level items, each
with the doc comments, attributes and blank lines before it, so that joining the pieces gives back
the file byte for byte. An item ends at its `;` or at the `}` closing its body, as rustc reads it;
strings, raw strings, chars, lifetimes and comments are skipped.

`use_paths(text)` flattens a `use` item into `(visibility, path, alias)` triples
(`use a::{b, c as d};` → `("", "a::b", None)`, `("", "a::c", "d")`).
"""

import re
from dataclasses import dataclass

KINDS = re.compile(
    r"(?:pub(?:\s*\([^)]*\))?\s+)?(?:(?:unsafe|async|const|extern\s+\"[^\"]*\"|default)\s+)*"
    r"(struct|enum|union|trait|fn|type|const|static|mod|impl|use|macro_rules!|extern\s+crate)\b\s*(\w+)?"
)


@dataclass
class Item:
    text: str  # the whole item, its leading comments and attributes included
    kind: str  # struct, enum, fn, impl, use, macro (an invocation), macro_rules, mod, ...
    name: str  # the name it defines ("" for impl, use, a macro invocation)
    body: str  # the item without its leading comments and attributes


def _skip_ws_comments(s: str, i: int) -> int:
    n = len(s)
    while i < n:
        if s[i].isspace():
            i += 1
        elif s.startswith("//", i):
            j = s.find("\n", i)
            i = n if j < 0 else j + 1
        elif s.startswith("/*", i):
            i = _block_comment_end(s, i)
        else:
            break
    return i


def _block_comment_end(s: str, i: int) -> int:
    depth, i = 0, i
    while i < len(s):
        if s.startswith("/*", i):
            depth += 1
            i += 2
        elif s.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return i


def _string_end(s: str, i: int) -> int:
    """`i` at a `"`, `b"`, `r"`, `r#"`, `br#"`: the index after the literal"""
    j = i
    if s[j] == "b":
        j += 1
    if s[j] == "r":
        j += 1
        hashes = 0
        while s[j] == "#":
            hashes += 1
            j += 1
        assert s[j] == '"'
        end = s.find('"' + "#" * hashes, j + 1)
        return end + 1 + hashes
    assert s[j] == '"'
    j += 1
    while s[j] != '"':
        j += 2 if s[j] == "\\" else 1
    return j + 1


def _char_end(s: str, i: int) -> int | None:
    """`i` at a `'`: the index after a char literal, or None for a lifetime"""
    if s.startswith("'\\", i):
        j = i + 2
        while s[j] != "'":
            j += 1
        return j + 1
    if i + 2 < len(s) and s[i + 2] == "'":
        return i + 3
    # a multi-byte char: `'é'`
    m = re.match(r"'[^'\\\n]{1,4}'", s[i:])
    if m and not re.match(r"'[A-Za-z_][A-Za-z0-9_]*\b(?!')", s[i:]):
        return i + m.end()
    return None


def _at_literal(s: str, i: int) -> bool:
    c = s[i]
    if c == '"':
        return True
    if c in "br" and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == "_")):
        return bool(re.match(r'b?r#*"|b"', s[i:]))
    return False


def skip_group(s: str, i: int) -> int:
    """`i` at an opening `(`, `[` or `{`: the index after its matching closer"""
    depth, n = 0, len(s)
    while i < n:
        c = s[i]
        if s.startswith("//", i):
            j = s.find("\n", i)
            i = n if j < 0 else j + 1
            continue
        if s.startswith("/*", i):
            i = _block_comment_end(s, i)
            continue
        if _at_literal(s, i):
            i = _string_end(s, i)
            continue
        if c == "'":
            e = _char_end(s, i)
            i = e if e is not None else i + 1
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced group")


def skip_balanced(s: str, i: int, stop_semicolon: bool) -> int:
    """From `i`, the index after the end of the item: the `;` at depth 0 (if `stop_semicolon`) or the
    `}` that brings the depth back to 0"""
    depth, n = 0, len(s)
    while i < n:
        c = s[i]
        if s.startswith("//", i):
            j = s.find("\n", i)
            i = n if j < 0 else j + 1
            continue
        if s.startswith("/*", i):
            i = _block_comment_end(s, i)
            continue
        if _at_literal(s, i):
            i = _string_end(s, i)
            continue
        if c == "'":
            e = _char_end(s, i)
            i = e if e is not None else i + 1
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0 and c == "}":
                # `struct X { .. }` / `fn f() { .. }` / `mac! { .. }`; but `struct X(..);` /
                # `const X: T = T { .. };` go on to the `;`
                return i + 1
        elif c == ";" and depth == 0 and stop_semicolon:
            return i + 1
        i += 1
    raise ValueError("unbalanced item")


def items(src: str) -> tuple[str, list[Item]]:
    """The file's inner header and its top-level items; `header + "".join(i.text)` + tail is `src`"""
    i = 0
    n = len(src)
    # header: `//!` lines, `#![..]`, blank lines
    while i < n:
        m = re.match(r"[ \t]*(//!?(?:[^/\n][^\n]*)?\n|\n|#!\[)", src[i:])
        if not m:
            break
        if m.group(1) == "#![":
            i = skip_group(src, i + m.start(1) + 2)
            if i < n and src[i] == "\n":
                i += 1
        else:
            i += m.end()
    header = src[:i]
    out: list[Item] = []
    while True:
        start = i
        # leading comments and attributes
        while i < n:
            j = _skip_ws_comments(src, i)
            if src.startswith("#[", j):
                i = skip_group(src, j + 1)
                continue
            i = j
            break
        if i >= n:
            if start < n:
                out.append(Item(src[start:], "trailer", "", ""))
            break
        body_start = i
        m = KINDS.match(src, i)
        rest = src[i:]
        mr = re.match(r"macro_rules!\s*(\w+)\s*([({\[])", rest)
        if mr:
            kind, name = "macro_rules", mr.group(1)
            end = skip_group(src, i + mr.start(2))
            if mr.group(2) != "{":
                end = _to_semicolon(src, end)
        elif m and m.group(1) in ("struct", "enum", "union", "trait", "fn", "mod", "impl", "macro_rules!"):
            kind = m.group(1).rstrip("!")
            name = m.group(2) or ""
            if kind == "impl":
                name = ""
            # `struct X;`, `struct X(..);`, `mod x;`, `fn f();` (in extern) end at `;`; bodies at `}`
            end = _item_end(src, i, kind)
        elif m and m.group(1) in ("type", "const", "static", "use") or (m and m.group(1).startswith("extern")):
            kind = m.group(1).split()[0]
            name = m.group(2) or "" if kind != "use" else ""
            end = _to_semicolon(src, i)
        else:
            mm = re.match(r"([\w:]+)!\s*([({\[])", rest)
            if not mm:
                raise ValueError(f"cannot read the item at {src[i:i + 80]!r}")
            kind, name = "macro", mm.group(1)
            if mm.group(2) == "{":
                end = skip_group(src, i + mm.start(2))
            else:
                end = _to_semicolon(src, i)
        # the rest of the line (a trailing comment) and its newline go with the item
        k = end
        while k < n and src[k] in " \t":
            k += 1
        if src.startswith("//", k):
            k = src.find("\n", k)
            k = n if k < 0 else k
        if k < n and src[k] == "\n":
            k += 1
        else:
            k = end
        out.append(Item(src[start:k], kind, name, src[body_start:end]))
        i = k
    return header, out


def _to_semicolon(s: str, i: int) -> int:
    depth, n = 0, len(s)
    while i < n:
        c = s[i]
        if s.startswith("//", i):
            i = s.find("\n", i) + 1
            continue
        if s.startswith("/*", i):
            i = _block_comment_end(s, i)
            continue
        if _at_literal(s, i):
            i = _string_end(s, i)
            continue
        if c == "'":
            e = _char_end(s, i)
            i = e if e is not None else i + 1
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == ";" and depth == 0:
            return i + 1
        i += 1
    raise ValueError("no ;")


def _item_end(s: str, i: int, kind: str) -> int:
    """The end of a struct/enum/fn/mod/impl/trait item: its `;` if it has no `{` body before it"""
    depth, n, j = 0, len(s), i
    while j < n:
        c = s[j]
        if s.startswith("//", j):
            j = s.find("\n", j) + 1
            continue
        if s.startswith("/*", j):
            j = _block_comment_end(s, j)
            continue
        if _at_literal(s, j):
            j = _string_end(s, j)
            continue
        if c == "'":
            e = _char_end(s, j)
            j = e if e is not None else j + 1
            continue
        if c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
        elif c == ";" and depth == 0:
            return j + 1
        elif c == "{" and depth == 0:
            return skip_group(s, j)
        j += 1
    raise ValueError("no item end")


def use_paths(text: str) -> list[tuple[str, str, str | None]]:
    """`use` item `text` as (visibility, path, alias) triples, one per name it brings in"""
    body = re.sub(r"//[^\n]*", "", text)
    body = re.sub(r"#\[[^\]]*\]", "", body).strip()
    m = re.match(r"(pub(?:\s*\([^)]*\))?\s+)?use\s+(.*);\s*$", body, re.S)
    assert m, text
    vis = (m.group(1) or "").strip()
    out: list[tuple[str, str, str | None]] = []

    # aliases: read them before the spaces go
    tree = re.sub(r"\s+as\s+\w+", lambda mm: "@" + mm.group(0).split()[-1], m.group(2))
    tree = re.sub(r"\s+", "", tree)

    def walk2(prefix: str, t: str):
        parts, depth, cur = [], 0, ""
        for ch in t:
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
            if ch == "," and depth == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += ch
        if cur:
            parts.append(cur)
        for p in parts:
            if "{" in p:
                head, inner = p.split("{", 1)
                walk2(prefix + head, inner[: inner.rfind("}")])
            else:
                path, _, alias = p.partition("@")
                out.append((vis, prefix + path, alias or None))

    walk2("", tree)
    return out


def use_text(vis: str, path: str, alias: str | None) -> str:
    if path.endswith("::self"):
        path = path[: -len("::self")]
    return f"{vis + ' ' if vis else ''}use {path}{' as ' + alias if alias else ''};\n"


def bound_name(path: str, alias: str | None) -> str | None:
    """The name a flattened `use` brings in (None for a glob)"""
    if alias:
        return alias
    last = path.rsplit("::", 1)[-1]
    if last == "*":
        return None
    if last == "self":
        return path.rsplit("::", 2)[-2]
    return last
