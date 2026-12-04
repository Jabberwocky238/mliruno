#!/usr/bin/env python3
"""Phase 4: a dialect's `impl VerifyDialect` on its enum, with jw238-bc's static methods.

`impl crate::VerifyDialect for super::XDialect { fn verify_attr(&self, v: &VerifyCx<'_, '_>, a) .. }`
becomes `impl crate::VerifyDialect for super::XDialect<'_> { fn verify_attr<'a, O: crate::Registry<'a>>(v: &VerifyCx<'_, 'a, O>, a) .. }`
(`verify_type` too; `dense_element` loses `&self`).

Usage: verify_dialect_static.py
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'
for f in sorted(ROOT.rglob('*.rs')):
    s = f.read_text()
    t = re.sub(r'impl crate::VerifyDialect for super::(\w+Dialect) \{', r"impl crate::VerifyDialect for super::\1<'_> {", s)
    t = re.sub(r"fn (verify_attr|verify_type)\(&self, (\w+): &(?:crate::)?VerifyCx<'_, '_>, ",
               r"fn \1<'a, O: crate::Registry<'a>>(\2: &crate::VerifyCx<'_, 'a, O>, ", t)
    t = re.sub(r"fn dense_element\(&self, ", "fn dense_element(", t)
    if t != s:
        f.write_text(t)
        print(f)
