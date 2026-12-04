#!/usr/bin/env python3
"""Rewrites a backend's MLIR `Body` idioms as the `lir` view's (`machine::Func`): the mechanical
part of porting a backend from the llvm dialect to legalized functions. What names an op
(`body[op].name() == "llvm.x"`) is left for a hand to turn into a match on `lir::Op`.

usage: lir_idioms.py FILE...
"""
import re
import sys

IDX = r'(\w+(?:\.\w+)*(?:\[\d+\])?(?:\(\))?)'

RULES = [
    (r'\bValueId\b', 'Val'),
    (r'\bOpId\b', 'InstId'),
    (r"body: &'b Body<'a>", "f: &'b Func<'a>"),
    (r"body: &Body<'_>", "func: &Func<'_>"),
    (r'&self\.body\[' + IDX + r'\]\.ty\b', r'self.f.ty(\1)'),
    (r'&body\[' + IDX + r'\]\.ty\b', r'func.ty(\1)'),
    (r'self\.body\[' + IDX + r'\]\.ty\b', r'*self.f.ty(\1)'),
    (r'body\[' + IDX + r'\]\.ty\b', r'*func.ty(\1)'),
    (r'self\.body\[' + IDX + r'\]\.operands\(\)', r'self.f.args(\1)'),
    (r'body\[' + IDX + r'\]\.operands\(\)', r'func.args(\1)'),
    (r'self\.body\[' + IDX + r'\]\.results', r'self.f.inst(\1).results'),
    (r'body\[' + IDX + r'\]\.results', r'func.inst(\1).results'),
    (r'self\.body\[' + IDX + r'\]\.args', r'self.f.blk(\1).params'),
    (r'body\[' + IDX + r'\]\.args', r'func.blk(\1).params'),
    (r'self\.body\[' + IDX + r'\]\.uses\.single\(\)', r'self.f.single_use(\1)'),
    (r'body\[' + IDX + r'\]\.uses\.single\(\)', r'func.single_use(\1)'),
    (r'for op in self\.body\.block_ops\(' + IDX + r'\)', r'for &op in self.f.insts_of(\1)'),
    (r'for op in body\.block_ops\(' + IDX + r'\)', r'for &op in func.insts_of(\1)'),
    (r'self\.body\.block_ops\(', 'self.f.insts_of('),
    (r'\bbody\.block_ops\(', 'func.insts_of('),
    (r'self\.body\.def_op\(', 'self.f.def_of('),
    (r'\bbody\.def_op\(', 'func.def_of('),
    (r'let body = self\.body;', 'let func = self.f;'),
    (r'self\.body\b', 'self.f'),
]

for path in sys.argv[1:]:
    s = open(path).read()
    for a, b in RULES:
        s = re.sub(a, b, s)
    open(path, 'w').write(s)
