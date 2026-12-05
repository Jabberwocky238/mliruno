#!/usr/bin/env python3
"""Phase 4 step 2c: a hand-written `Print` gated by print_stub.py / the 0.13.1 stopgap goes back
onto the SSA, in place of its placeholder.

The old `impl Print for X<'_> { fn print(&self, p) .. }` (under `#[cfg(any())]`, marker
'phase 4 2c: gated') becomes
`impl<'a> crate::Print<'a> for X<'a> { fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) .. }`:
- its first line takes the op's parts back from the SSA, `let parts = X::parts(p.ssa(), op);`
  (`#[mlir::op]`'s), and `self.<operand / result type / successor / region / type variable>`
  reads `parts.<..>`; properties stay `self.<..>`;
- `self.attrs` -> `p.attributes(op)`, `self.loc` -> `None`, `Self::spec().name` -> the op's
  `SPEC.name`, `self.print_generic(p)` -> `p.generic(op)`;
the placeholder printing the generic form goes.

Usage: print_on_ssa.py files...
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import parse_into_ssa as pis  # noqa: E402
from gate_old_ir import skip  # noqa: E402

OLD = re.compile(r"#\[cfg\(any\(\)\)\] // phase 4 2c: gated[^\n]*\nimpl (?:crate::op::|crate::)?Print for (\w+)<'_> \{\n(?:\s*#\[inline\]\n)?(\s*)fn print(?:<'a, O: crate::Registry<'a>>)?\(&self, p: &mut (?:crate::)?Printer<'_, '_(?:, 'a, O)?>\) -> (?:core::)?fmt::Result \{\n")
STUB = re.compile(r"// phase 4 2c: gated, a placeholder \(the generic form\)[^\n]*\nimpl<'a> crate::Print<'a> for (\w+)<'a> \{\n.*?\n\}\n\n?", re.S)


def close(s, i):
    depth = 0
    while True:
        j = skip(s, i)
        if j != i:
            i = j
            continue
        if s[i] == '{':
            depth += 1
        elif s[i] == '}':
            depth -= 1
            if depth == 0:
                return i
        i += 1


def convert(path):
    s = path.read_text()
    m = OLD.search(s)
    if not m:
        return False
    x = m.group(1)
    fields, results = pis.struct_fields(s, x)
    nonprop = {f for f, ty, at in (fields or []) if pis.kind(f, ty, at, results)[0] not in ('prop', 'attrs', 'loc')}
    body_start = m.end()
    end = close(s, s.index('{', m.start() + len('#[cfg(any())]')))
    body = s[body_start:end]
    for f in sorted(nonprop, key=len, reverse=True):
        body = re.sub(r'\bself\.' + f + r'\b', 'parts.' + f, body)
    body = re.sub(r'\bself\.attrs\b', 'p.attributes(op)', body)
    body = re.sub(r'p\.loc\(&self\.loc\)', 'p.loc(&None)', body)
    body = re.sub(r'\bself\.loc\b', 'None::<crate::Str<\'_>>', body)
    body = body.replace('Self::spec().name', "<Self as mlircontext::Op>::SPEC.name")
    body = re.sub(r'\bself\.print_generic\(p\)', 'p.generic(op)', body)
    # the old `Ids` (a value's text): `p.value_text(v)`
    body = re.sub(r'\n\s*let ids = p\.ids\(\);', '', body)
    body = re.sub(r'\bids\.v\(', 'p.value_text(', body)
    ind = m.group(2)
    head = (f"impl<'a> crate::Print<'a> for {x}<'a> {{\n"
            f"{ind}fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {{\n"
            f"{ind}    let parts = {x}::parts(p.ssa(), op);\n")
    s = s[:m.start()] + head + body + s[end:]
    s = STUB.sub(lambda k: '' if k.group(1) == x else k.group(0), s, count=1)
    path.write_text(s)
    return True


if __name__ == '__main__':
    print(f'{sum(convert(Path(a)) for a in sys.argv[1:])} files converted')
