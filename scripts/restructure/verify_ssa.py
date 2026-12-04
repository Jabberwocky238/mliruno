#!/usr/bin/env python3
"""Phase 4 step 2c: an op's `impl VerifyOp` reads the SSA (jw238-bc's signatures).

`impl crate::VerifyOp for X<'_> { fn verify(&self, cx: &crate::VerifyCx<'_, '_>) -> .. }` becomes
`impl<'a> crate::VerifyOp<'a> for X<'a> { fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> .. }`
(`verify_regions` too). In the body, what read the old `Operation` reads the SSA:
- `prop(op, "x")` -> the op's own `crate::Op::prop(self, "x")` (the macro's), as a reference;
- `op.operands` / `op.results` / `op.regions` / `op.successors` / `op.name` / `op.attributes` ->
  the SSA's; `op.ty.inputs` / `op.ty.results` -> the operands' / results' types, taken once at
  the top of the check that uses them;
- `v.ir()` -> `Some(v.ssa())`.
What the old `Operation` of another op (a producer, a parent, a symbol) was read for is left to
be done by hand: those are OpIds now.

Usage: verify_ssa.py [files...]   (default: every op file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'

HEAD = re.compile(r"impl(?:<'a>)? (crate::)?VerifyOp for (\w+)<'(?:_|a)> \{")
FN = re.compile(r"fn (verify|verify_regions)\(&self, (\w+): &(?:crate::)?VerifyCx<'_, '_>\) -> Result<\(\), (crate::)?Invalid> \{")


def matching(s, i):
    depth = 0
    j = i
    while j < len(s):
        c = s[j]
        if c == '"':
            j += 1
            while s[j] != '"':
                j += 2 if s[j] == '\\' else 1
        elif c == "'" and re.match(r"'(\\.|[^\\'])'", s[j:]):
            j += len(re.match(r"'(\\.|[^\\'])'", s[j:]).group(0))
            continue
        elif c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return j
        j += 1
    raise ValueError


def body_fix(b):
    b = re.sub(r'(?:crate::op::)?has_prop\(op, ("[^"]+")\)', r'crate::Op::prop(self, \1).is_some()', b)
    b = re.sub(r'(?<![\w:])(?:crate::op::|crate::)?prop\(op, ("[^"]+")\)', r'crate::Op::prop(self, \1).as_ref()', b)
    b = re.sub(r'\bv\.ir\(\)', 'Some(v.ssa())', b)
    uses = {}
    for old, new, setup in [
        (r'\bop\.ty\.inputs\b', '__inputs', "let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();"),
        (r'\bop\.ty\.results\b', '__outputs', "let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();"),
    ]:
        if re.search(old, b):
            b = re.sub(old, new, b)
            uses[new] = setup
    for old, new in [(r'\bop\.operands\b', 'v.ssa().operands(op)'), (r'\bop\.results\b', 'v.ssa().results(op)'),
                     (r'\bop\.regions\b', 'v.ssa().regions(op)'), (r'\bop\.successors\b', 'v.ssa().successors(op)'),
                     (r'\bop\.name\b', 'v.ssa().name(op)'), (r'\bop\.attributes\b', 'v.ssa().attrs(op)')]:
        b = re.sub(old, new, b)
    if uses:
        b = re.sub(r'(cx\.check\(\|v, op\| \{\n)(\s*)', lambda m: m.group(1) + m.group(2) + ('\n' + m.group(2)).join(uses.values()) + '\n' + m.group(2), b, count=1)
    return b


def convert(path):
    s = path.read_text()
    hm = HEAD.search(s)
    if not hm:
        return False
    x = hm.group(2)
    start = s.index('{', hm.start())
    end = matching(s, start)
    block = s[start:end + 1]
    block = FN.sub(lambda m: f"fn {m.group(1)}<O: crate::Registry<'a>>(&self, {m.group(2)}: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {{", block)
    block = body_fix(block)
    s = s[:hm.start()] + f"impl<'a> crate::VerifyOp<'a> for {x}<'a> " + block + s[end + 1:]
    path.write_text(s)
    return True


def main():
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    print(f'{sum(convert(f) for f in files)} files converted')


if __name__ == '__main__':
    main()
