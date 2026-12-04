#!/usr/bin/env python3
"""Phase 4: an op's asm-name functions (`asm_names = f`, `asm_arg_names = g`) read the op and the SSA.

`fn f(op: &Operation<'_>) -> AsmNamed` becomes
`fn f<'a, O: crate::Registry<'a>>(op: &X<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed`
(`g` also takes `region, args`): properties through the op's own `Op::prop` (the macro's), results
and their types, and the name, through the SSA. gpu's shared `index_names` takes the name and the
dimension; each op of it names them in a `names` of its own.

Usage: asm_names_ssa.py
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'
SIG = "<'a, O: crate::Registry<'a>>"


def body_fix(b):
    b = re.sub(r'(?:crate::)?prop\(op, ("[^"]+")\)', r'crate::Op::prop(op, \1).as_ref()', b)
    b = b.replace('op.ty.results.first()', 'ssa.results(id).first().map(|v| ssa.value_type(*v))')
    b = b.replace('op.results.len()', 'ssa.results(id).len()')
    b = re.sub(r'\bop\.name\b', 'ssa.name(id)', b)
    return b


for f in sorted(ROOT.rglob('*.rs')):
    s = f.read_text()
    m = re.search(r'asm_(arg_)?names = (\w+)', s)
    if not m:
        continue
    st = re.search(r'pub struct (\w+)<', s)
    x = st.group(1)
    if m.group(2) == 'index_names':
        s = s.replace('asm_names = index_names', 'asm_names = names')
        s = s.replace('\n#[cfg(test)]', f"\nfn names{SIG}(op: &{x}<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {{\n    index_names(ssa.name(id), crate::Op::prop(op, \"dimension\").as_ref())\n}}\n\n#[cfg(test)]", 1)
        f.write_text(s)
        continue
    fn = m.group(2)
    hm = re.search(r"fn " + fn + r"\((\w+): &Operation<'_>(, _region: usize, args: usize)?\) -> AsmNamed \{", s)
    if not hm:
        print(f'{f}: no fn {fn}')
        continue
    extra = ', region: usize, args: usize' if hm.group(2) else ''
    head = f"fn {fn}{SIG}(op: &{x}<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId{extra}) -> AsmNamed {{"
    end = s.index('\n}\n', hm.end())
    body = s[hm.end():end]
    s = s[:hm.start()] + head + body_fix(body) + s[end:]
    f.write_text(s)

g = ROOT / 'gpu/_syntax.rs'
s = g.read_text()
s = s.replace("""pub(super) fn index_names(op: &Operation<'_>) -> AsmNamed {
    let dim = crate::prop(op, "dimension").map(|a| format!("{a}")).unwrap_or_default();
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or("");
    vec![Some(format!("{}_{dim}", op.name.strip_prefix("gpu.").unwrap_or(&op.name)))]
}""", """/// `%block_dim_x` and the like: the op's name without `gpu.`, and its dimension
pub(super) fn index_names(name: &str, dimension: Option<&Attribute<'_>>) -> AsmNamed {
    let dim = dimension.map(|a| format!("{a}")).unwrap_or_default();
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or("");
    vec![Some(format!("{}_{dim}", name.strip_prefix("gpu.").unwrap_or(name)))]
}""")
g.write_text(s)
