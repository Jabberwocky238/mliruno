#!/usr/bin/env python3
"""Phase 4 step 2c, a stopgap: the dialect files name nothing the core has deleted.

The core (jw238-bc) deleted `Operation`, `DialectRules`, `MlirOpt`, `Template` and the like;
rustc resolves every name before it checks a type, so the dialect code still on them stops the
whole crate's check. This script
- takes the deleted names out of `use` lists;
- puts `#[cfg(any())]` (and a marker comment) on each item whose code, comments and literals
  aside, still names them: an item of a file, of an `impl`, of a `mod` (those split down to their
  items, so what is done stays in).
Each item gated is still to move onto the SSA (into its op's `Parse` / `Print` / `VerifyOp`); the
marker is how to find them: `grep -rn 'phase 4 2c: gated' crates/mlirformat/src/dialects`.

Usage: gate_old_ir.py [files...]   (default: every file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'
GONE = ['Operation', 'DialectRules', 'MlirOpt', 'Template', 'Ir', 'NameTable', 'BlockNode',
        'by_hand', 'hand_templates', 'operand_segments', 'index_count_mismatch', 'opt_dict_of', 'Ids', 'IdText',
        'set_entry_args', 'set_entry', 'ir_mut', 'shadow_region', 'nested_generic', 'block_of']
CODE = re.compile(r'(?<![\w:])(?:crate::(?:op::|ir::)?)?(' + '|'.join(GONE) + r')\b(?!\s*:)')
MARK = '#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA\n'


def skip(s, i):
    """past a comment or literal at s[i] (or i)"""
    if s.startswith('//', i):
        j = s.find('\n', i)
        return len(s) if j < 0 else j
    if s.startswith('/*', i):
        return s.index('*/', i) + 2
    m = re.match(r'b?r(#*)"', s[i:])
    if m and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == '_')):
        return s.index('"' + m.group(1), i + len(m.group(0))) + 1 + len(m.group(1))
    if s[i] == '"':
        j = i + 1
        while s[j] != '"':
            j += 2 if s[j] == '\\' else 1
        return j + 1
    if s[i] == "'":
        m = re.match(r"'(\\.|\\u\{[0-9a-fA-F]+\}|[^\\'])'", s[i:])
        if m:
            return i + len(m.group(0))
    return i


def code_only(s):
    out, i = [], 0
    while i < len(s):
        j = skip(s, i)
        if j != i:
            out.append(' ')
            i = j
            continue
        out.append(s[i])
        i += 1
    return ''.join(out)


def items(s):
    """(start, end) of each item of s at depth 0, attributes and docs included"""
    out, i, start, depth = [], 0, None, 0
    head_open = None
    while i < len(s):
        j = skip(s, i)
        if j != i:
            if start is None and not s.startswith('//', i) and not s.startswith('/*', i):
                start = i
            elif start is None and s.startswith('///', i) and not s.startswith('////', i):
                start = i
            i = j
            continue
        c = s[i]
        if start is None:
            if c.isspace():
                i += 1
                continue
            if s.startswith('#![', i):
                # an inner attribute: the module's, no item
                depth_in, k = 0, i + 2
                while True:
                    k2 = skip(s, k)
                    if k2 != k:
                        k = k2
                        continue
                    depth_in += {'[': 1, ']': -1}.get(s[k], 0)
                    k += 1
                    if depth_in == 0:
                        break
                i = k
                continue
            start = i
        if c in '{[(':
            if depth == 0 and c == '{' and head_open is None:
                head_open = i
            depth += 1
        elif c in '}])':
            depth -= 1
            if depth == 0 and c == '}' and head_open is not None:
                head = code_only(s[start:head_open])
                if re.search(r'\b(fn|impl|mod|struct|enum|trait|union|extern)\b|!\s*$', head) and not re.match(r'\s*(#\[[^\]]*\]\s*)*(pub(\([^)]*\))?\s+)?(use|const|static|type|let)\b', head):
                    out.append((start, i + 1))
                    start, head_open = None, None
        elif c == ';' and depth == 0:
            out.append((start, i + 1))
            start, head_open = None, None
        i += 1
    return out


def process(s):
    """s with its items gated where they name what is gone, recursing into impl and mod bodies"""
    res, last = [], 0
    for a, b in items(s):
        text = s[a:b]
        code = code_only(text)
        res.append(s[last:a])
        last = b
        if text.lstrip().startswith('use ') or re.match(r'(pub(\([^)]*\))?\s+)?use ', code.lstrip()):
            res.append(fix_use(text))
            continue
        if not CODE.search(code) or 'phase 4 2c: gated' in s[max(0, a - 120):a] or 'phase 4 2c: gated' in text.split('\n', 1)[0]:
            res.append(text)
            continue
        m = re.match(r'((?:\s*#\[[^\]]*\]\s*|\s*///[^\n]*\n|\s*//![^\n]*\n)*)\s*((?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(impl\b[^{]*|mod\s+\w+\s*))\{', text)
        if m and not CODE.search(code_only(m.group(2))):
            open_at = text.index('{', m.end() - 1)
            inner = text[open_at + 1:-1]
            res.append(text[:open_at + 1] + process(inner) + '}')
            continue
        indent = s[s.rfind('\n', 0, a) + 1:a]
        res.append(MARK + (indent if indent.strip() == '' else '') + text)
    res.append(s[last:])
    return ''.join(res)


def fix_use(text):
    code = code_only(text)
    if not CODE.search(code):
        return text
    m = re.match(r'(\s*(?:pub(?:\([^)]*\))?\s+)?use\s+)(.*);\s*$', text, re.S)
    if not m:
        return MARK + text
    path = m.group(2).strip()
    lm = re.match(r'(.*)::\{(.*)\}$', path, re.S)
    if lm:
        names = [n.strip() for n in lm.group(2).split(',') if n.strip()]
        keep = [n for n in names if not CODE.fullmatch(n.split(' as ')[0].split('::')[-1].strip()) and not re.match(r'(' + '|'.join(GONE) + r')\b', n)]
        if not keep:
            return ''
        return f'{m.group(1)}{lm.group(1)}::{{{", ".join(keep)}}};'
    last = path.split('::')[-1].split(' as ')[0].strip()
    if last in GONE or any(seg in GONE for seg in path.split('::')):
        return ''
    return text


def main():
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    n = 0
    for f in files:
        s = f.read_text()
        t = process(s)
        if t != s:
            f.write_text(t)
            n += 1
    print(f'{n} files changed')


if __name__ == '__main__':
    main()
