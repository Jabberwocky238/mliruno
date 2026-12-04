#!/usr/bin/env python3
"""Lays out the arguments of `#[mlir::op(..)]` and `#[mlir::dialect(..)]` as the macros check them
(SPEC phase 1, rule 10 of the dialect directories; user 2026-12-04): a line break after each comma,
the items of a list with commas one under another a level in past the line its bracket opens on,
the bracket closing on a line of its own at that line's indentation. A list without a comma stays
on its line.

Usage: attr_layout.py [--indent tab|N] [files or directories...]
       (default: crates/mlirformat and crates/mlirpass; an attribute in a comment is left as it is)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ATTR = re.compile(r'#\[(?:::)?(?:(?:mlirformat::)?mlir::)?(op|dialect)\(')
OPEN = {'(': ')', '[': ']', '{': '}'}
UNIT = '    '


def skip_literal(s, i):
    """index past the string / char literal at s[i], or i if none starts there"""
    m = re.match(r'(b?r)(#*)"', s[i:])
    if m and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == '_')):
        end = s.index('"' + m.group(2), i + len(m.group(0)))
        return end + 1 + len(m.group(2))
    if s[i] == '"' or (s[i] == 'b' and s[i + 1:i + 2] == '"' and (i == 0 or not s[i - 1].isalnum())):
        j = i + (2 if s[i] == 'b' else 1)
        while s[j] != '"':
            j += 2 if s[j] == '\\' else 1
        return j + 1
    if s[i] == "'":
        m = re.match(r"'(\\.|[^\\'])'", s[i:])
        if m:
            return i + len(m.group(0))
    return i


def close_of(s, i):
    """index of the bracket closing the one at s[i]"""
    depth = 0
    j = i
    while j < len(s):
        k = skip_literal(s, j)
        if k != j:
            j = k
            continue
        c = s[j]
        if c in OPEN:
            depth += 1
        elif c in ')]}':
            depth -= 1
            if depth == 0:
                return j
        j += 1
    raise ValueError('unbalanced')


def items(s):
    """the top-level comma-separated items of s (the inside of a bracket)"""
    out, start, j = [], 0, 0
    while j < len(s):
        k = skip_literal(s, j)
        if k != j:
            j = k
            continue
        if s[j] in OPEN:
            j = close_of(s, j) + 1
            continue
        if s[j] == ',':
            out.append(s[start:j])
            start = j + 1
        j += 1
    out.append(s[start:])
    return out


def flat(s):
    """runs of white space outside literals made one space, ends trimmed"""
    out, j = [], 0
    while j < len(s):
        k = skip_literal(s, j)
        if k != j:
            out.append(s[j:k])
            j = k
            continue
        if s[j].isspace():
            while j < len(s) and s[j].isspace():
                j += 1
            out.append(' ')
            continue
        out.append(s[j])
        j += 1
    t = ''.join(out).strip()
    t = re.sub(r'([(\[]) ', r'\1', t)
    return re.sub(r' ([)\]])', r'\1', t)


def lay_list(inside, level, unit):
    """a bracket's inside at line indentation `level`: broken where it has commas"""
    parts = [p for p in (flat(x) for x in items(inside)) if p]
    if len(items(inside)) == 1:
        return lay_item(parts[0] if parts else '', level, unit)
    pad = unit * (level + 1)
    body = (',\n').join(pad + lay_item(p, level + 1, unit) for p in parts)
    return '\n' + body + '\n' + unit * level


def lay_item(s, level, unit):
    """one item (no top-level comma), its brackets laid out, on a line of indentation `level`"""
    out, j = [], 0
    while j < len(s):
        k = skip_literal(s, j)
        if k != j:
            out.append(s[j:k])
            j = k
            continue
        if s[j] in OPEN:
            e = close_of(s, j)
            inner = lay_list(s[j + 1:e], level, unit)
            if s[j] == '{' and '\n' not in inner and inner:
                inner = ' ' + inner + ' '
            out.append(s[j] + inner + s[e])
            j = e + 1
            continue
        out.append(s[j])
        j += 1
    return ''.join(out)


def layout(text, unit):
    out, pos = [], 0
    for m in ATTR.finditer(text):
        if m.start() < pos:
            continue
        # in a comment (a doc's example): left as it is
        line_start = text.rfind('\n', 0, m.start()) + 1
        if '//' in text[line_start:m.start()]:
            continue
        open_at = m.end() - 1
        e = close_of(text, open_at)
        line_start = text.rfind('\n', 0, m.start()) + 1
        level_text = re.match(r'[ \t]*', text[line_start:]).group(0)
        # the attribute's own line indentation, as levels of `unit` (tabs count one each)
        level = level_text.count('\t') + len(level_text.replace('\t', '')) // max(len(unit), 1) if unit != '\t' else len(level_text.expandtabs(4)) // 4
        lead = level_text
        inside = text[open_at + 1:e]
        laid = lay_list(inside, 0, unit)
        laid = laid.replace('\n', '\n' + lead) if lead else laid
        out.append(text[pos:open_at + 1] + laid)
        pos = e
    out.append(text[pos:])
    return ''.join(out)


def main():
    args = sys.argv[1:]
    unit = UNIT
    if args[:1] == ['--indent']:
        unit = '\t' if args[1] == 'tab' else ' ' * int(args[1])
        args = args[2:]
    paths = [Path(a) for a in args] or [ROOT / 'crates/mlirformat', ROOT / 'crates/mlirpass']
    files = []
    for p in paths:
        files += [p] if p.is_file() else [f for f in p.rglob('*.rs') if '/target/' not in str(f) and '/macros/' not in str(f)]
    n = 0
    for f in sorted(files):
        s = f.read_text()
        if not ATTR.search(s):
            continue
        t = layout(s, unit)
        if t != s:
            f.write_text(t)
            n += 1
    print(f'{n} files laid out')


if __name__ == '__main__':
    main()
