#!/usr/bin/env python3
"""Phase 4 step 2c: hand-written `Parse` makes its groups through `#[mlir::op]`'s `X::state`.

The output of parse_into_ssa.py ordered the op's groups by hand
(`OperationState::default().operand(..).operands(..)..` and `p.typed(..)` for each operand). The
op macro knows the order and the type variables: now the parse names the parts,
`X::state(p, XParts { lower_bound: .., .. }, attrs, loc)`.

Usage: parts_state.py [files...]   (default: every op file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import parse_into_ssa as m  # noqa: E402


def convert(path):
    s = path.read_text()
    d = re.search(r"impl<'a> Parse<'a> for (\w+)<'a> \{", s)
    if not d or 'OperationState::default()' not in s:
        return False
    name = d.group(1)
    fields, results = m.struct_fields(s, name)
    if not fields:
        return False
    nonprop = [f for f, ty, at in fields if m.kind(f, ty, at, results)[0] not in ('prop', 'attrs', 'loc')]
    uses_lt = any('Type' in ty or "'a" in ty for f, ty, at in fields if f in nonprop)
    pat = re.compile(
        r"\n(\s*)let \(([^)]*),\) = (\(.*?,\));\n"          # the parts, in the order the literal had them
        r"((?:\s*(?:p\.typed\(__\w+, __\w+\.clone\(\)\);|for \(v, t\) in __\w+\.iter\(\)\.zip\(&__\w+\) \{ p\.typed\(\*v, t\.clone\(\)\); \})\n)*)"
        r"(\s*let op = " + name + r" \{[^\n]*\};)\n"
        r"\s*let mut state = OperationState::default\(\)[^\n]*;\n"
        r"((?:\s*state\.(?:attrs|loc) = __\w+;\n)*)"
        r"(\s*)Ok\(\(op, state\)\)")
    def fix(mo):
        indent = mo.group(1)
        locals_ = [x.strip() for x in mo.group(2).split(',') if x.strip()]
        have = {l[2:] for l in locals_}
        parts = [f'{f}: __{f}' for f in nonprop if f in have]
        missing = [f for f in nonprop if f not in have]
        if missing:
            print(f'{path}: {name} without parts {missing}', file=sys.stderr)
        if not uses_lt:
            parts.append('__lifetime: core::marker::PhantomData')
        attrs = '__attrs' if 'attrs' in have else 'alloc::vec::Vec::new()'
        loc = '__loc' if 'loc' in have else 'None'
        return (f"\n{indent}let ({mo.group(2)},) = {mo.group(3)};\n"
                f"{mo.group(5)}\n"
                f"{indent}let state = {name}::state(p, {name}Parts {{ {', '.join(parts)} }}, {attrs}, {loc});\n"
                f"{mo.group(7)}Ok((op, state))")
    s2, n = pat.subn(fix, s)
    if n == 0:
        print(f'{path}: no match', file=sys.stderr)
        return False
    s2 = s2.replace('use mlircontext::OperationState;\n', '', 1) if 'OperationState' not in s2.replace('use mlircontext::OperationState;\n', '', 1) else s2
    path.write_text(s2)
    return True


def main():
    files = [Path(a) for a in sys.argv[1:]] or sorted(m.ROOT.rglob('*.rs'))
    print(f'{sum(convert(f) for f in files)} files converted')


if __name__ == '__main__':
    main()
