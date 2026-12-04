#!/usr/bin/env python3
"""Phase 4 step 2c, a stopgap for the 0.13.2 release (jw238-bc, user 2026-12-04: compile first):
each hand-written `Print` still of the old signature (`impl Print for X<'_> { fn print(&self, p:
&mut Printer<'_, '_>) }`) goes under `#[cfg(any())]` with the marker 'phase 4 2c: gated', and a
placeholder of the new signature prints the op's generic form, so an op declared `custom` still
has its `Print`. Each is to be restored onto the SSA (`p.ssa()`, the op's accessors).

Usage: print_stub.py [files...]   (default: every file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gate_old_ir import skip, MARK  # noqa: E402

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'
HEAD = re.compile(r"impl (?:crate::op::)?Print for (\w+)<'_> \{")
STUB = ("// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA\n"
        "impl<'a> crate::Print<'a> for {x}<'a> {{\n"
        "    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {{\n"
        "        p.generic(op)\n"
        "    }}\n"
        "}}\n")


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
    out, pos, n = [], 0, 0
    for m in HEAD.finditer(s):
        if m.start() < pos or 'phase 4 2c: gated' in s[max(0, m.start() - 100):m.start()]:
            continue
        e = close(s, m.end() - 1)
        out.append(s[pos:m.start()])
        out.append(MARK + s[m.start():e + 1] + '\n\n' + STUB.format(x=m.group(1)))
        pos = e + 2 if s[e + 1:e + 2] == '\n' else e + 1
        n += 1
    if not n:
        return False
    out.append(s[pos:])
    path.write_text(''.join(out))
    return True


if __name__ == '__main__':
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    print(f'{sum(convert(f) for f in files)} files changed')
