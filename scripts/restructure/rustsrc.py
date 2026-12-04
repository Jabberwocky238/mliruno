"""Brace-aware reading of Rust source for the restructure scripts: where an item's `{ .. }` ends."""


def skip(s: str, i: int) -> int:
    """The index after the string, char literal or comment at `i` (`i` itself where none starts)"""
    if s.startswith("//", i):
        j = s.find("\n", i)
        return len(s) if j < 0 else j
    if s.startswith("/*", i):
        return s.index("*/", i) + 2
    if s[i] == '"' or s.startswith('b"', i):
        j = i + (2 if s[i] == "b" else 1)
        while s[j] != '"':
            j += 2 if s[j] == "\\" else 1
        return j + 1
    if s.startswith("r#", i) or s.startswith('r"', i):
        j = i + 1
        hashes = 0
        while s[j] == "#":
            hashes += 1
            j += 1
        if s[j] == '"':
            end = '"' + "#" * hashes
            return s.index(end, j + 1) + len(end)
    if s[i] == "'":
        # a char literal ('a', '\n', '\u{..}'), not a lifetime
        if s.startswith("'\\", i):
            return s.index("'", i + 2) + 1
        if i + 2 < len(s) and s[i + 2] == "'":
            return i + 3
        if i + 1 < len(s) and ord(s[i + 1]) > 127:
            j = s.find("'", i + 1)
            if 0 < j - i <= 3:
                return j + 1
    return i


def close(s: str, i: int) -> int:
    """The index after the bracket matching the opening one at `i`"""
    pairs = {"{": "}", "(": ")", "[": "]"}
    stack = []
    while i < len(s):
        j = skip(s, i)
        if j != i:
            i = j
            continue
        c = s[i]
        if c in pairs:
            stack.append(pairs[c])
        elif c in ")}]":
            assert stack and stack[-1] == c, (i, s[max(0, i - 80):i + 20])
            stack.pop()
            if not stack:
                return i + 1
        i += 1
    raise ValueError("unclosed")


def item_end(s: str, start: int) -> int:
    """The index after the item starting at `start` (its `{ .. }` body, or its `;`)"""
    i = start
    while True:
        j = skip(s, i)
        if j != i:
            i = j
            continue
        if s[i] == "{":
            return close(s, i)
        if s[i] in "([":
            i = close(s, i)
            continue
        if s[i] == ";":
            return i + 1
        i += 1


def fns(s: str, body_start: int, body_end: int):
    """The `fn` items directly inside `s[body_start:body_end]`: (start with its docs and attributes, end, name)"""
    import re
    out = []
    i = body_start
    while i < body_end:
        m = re.compile(r"\n((?:[ \t]*(?:///[^\n]*|#\[[^\n]*\])\n)*)[ \t]*(?:pub(?:\([^)]*\))? )?fn (\w+)").search(s, i, body_end)
        if not m:
            break
        start = m.start() + 1
        end = item_end(s, m.end())
        out.append((start, end, m.group(2)))
        i = end
    return out
