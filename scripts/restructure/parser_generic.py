#!/usr/bin/env python3
"""Phase 4: helper functions of the dialects that take the parser take it on any registry.

`fn f<'a>(.., p: &mut Parser<'a, '_>, ..)` -> `fn f<'a, O: crate::Registry<'a>>(.., p: &mut Parser<'a, '_, O>, ..)`;
`fn f(.., p: &mut Parser<'_, '_>, ..)` -> `fn f<'a, O: crate::Registry<'a>>(.., p: &mut Parser<'a, '_, O>, ..)`.

Usage: parser_generic.py [files...]   (default: every file under crates/mlirformat/src/dialects)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / 'crates/mlirformat/src/dialects'


def convert(path):
    s = path.read_text()
    t = re.sub(r"fn (\w+)<'(\w+)((?:, [^<>]+?)*)>\(([^)]*?)\b(\w+): &mut (?:crate::)?Parser<'\2, '_>",
               lambda m: f"fn {m.group(1)}<'{m.group(2)}{m.group(3)}, O: crate::Registry<'{m.group(2)}>>({m.group(4)}{m.group(5)}: &mut Parser<'{m.group(2)}, '_, O>", s)
    t = re.sub(r"fn (\w+)\(([^)]*?)\b(\w+): &mut (?:crate::)?Parser<'_, '_>",
               lambda m: f"fn {m.group(1)}<'a, O: crate::Registry<'a>>({m.group(2)}{m.group(3)}: &mut Parser<'a, '_, O>", t)
    if t != s:
        path.write_text(t)
        return True
    return False


if __name__ == '__main__':
    files = [Path(a) for a in sys.argv[1:]] or sorted(ROOT.rglob('*.rs'))
    print(f'{sum(convert(f) for f in files)} files changed')
