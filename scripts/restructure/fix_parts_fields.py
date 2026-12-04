#!/usr/bin/env python3
"""Phase 4 step 2c, fixes to the output of parse_into_ssa.py / verify_ssa.py (gated or not):

- a type variable written `crate::Type<'a>` (parse_into_ssa.py took it for a property before it
  knew that spelling) moves from the op's struct literal into its `XParts { .. }`, and the
  `__lifetime` placeholder of the parts goes where they now hold a type;
- `let PAT = crate::Op::prop(self, "x").as_ref() else` borrowed a temporary: the property is
  bound first (`let __x = crate::Op::prop(self, "x");`), then matched by reference.

Usage: fix_parts_fields.py [files...]   (default: every file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import parse_into_ssa as pis  # noqa: E402

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'


def fix_parts(s):
    for m in re.finditer(r"impl<'a> (?:crate::)?Parse<'a> for (\w+)<'a>", s):
        x = m.group(1)
        fields, results = pis.struct_fields(s, x)
        if not fields:
            continue
        tyvars = [f for f, ty, at in fields if pis.kind(f, ty, at, results)[0] == 'tyvar']
        lit = re.search(r"let (mut )?op = " + x + r" \{ ([^\n]*?)\.\.Default::default\(\) \};", s)
        parts = re.search(x + r"Parts \{ ([^\n]*?) \}", s)
        if not lit or not parts:
            continue
        items = [i.strip() for i in lit.group(2).split(',') if i.strip()]
        moved = [i for i in items if i.split(':')[0].strip() in tyvars]
        if not moved:
            continue
        keep = [i for i in items if i not in moved]
        new_lit = f"let {lit.group(1) or ''}op = {x} {{ {', '.join(keep + ['..Default::default()'])} }};"
        pitems = [i.strip() for i in parts.group(1).split(',') if i.strip() and not i.strip().startswith('__lifetime')]
        new_parts = f"{x}Parts {{ {', '.join(pitems + moved)} }}"
        s = s[:parts.start()] + new_parts + s[parts.end():]
        lit = re.search(r"let (mut )?op = " + x + r" \{ ([^\n]*?)\.\.Default::default\(\) \};", s)
        s = s[:lit.start()] + new_lit + s[lit.end():]
    return s


def fix_temporaries(s):
    def bind(m):
        ind, pat, name = m.group(1), m.group(2), m.group(3)
        var = '__' + re.sub(r'\W', '_', name)
        return f'{ind}let {var} = crate::Op::prop(self, "{name}");\n{ind}let {pat} = {var}.as_ref() else'
    return re.sub(r'(\n[ \t]*)let (.+?) = crate::Op::prop\(self, "([^"]+)"\)\.as_ref\(\) else', bind, s)


def main():
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    n = 0
    for f in files:
        s = f.read_text()
        t = fix_temporaries(fix_parts(s))
        if t != s:
            f.write_text(t)
            n += 1
    print(f'{n} files fixed')


if __name__ == '__main__':
    main()
