#!/usr/bin/env python3
"""Phase 4 step 2c: try a gated `Parse` / `VerifyOp` / `VerifyDialect` already of the new signature
again: its `#[cfg(any())] // phase 4 2c: gated` goes, and the placeholder of the same trait for the
same type ('phase 4 2c: gated placeholder') with it. Whether it compiles is cargo check's to say;
a file where it does not is put back (by hand, `git checkout` of that file).

Usage: ungate_try.py files...
"""
import re
import sys
from pathlib import Path

GATED = re.compile(r"#\[cfg\(any\(\)\)\] // phase 4 2c: gated[^\n]*\n(impl(?:<'a>)? (?:crate::)?(Parse|VerifyOp|VerifyDialect)(?:<'a>)? for ([\w:]+)(?:<'[a_]>)? \{)")


def placeholder(trait, ty):
    name = ty.split('::')[-1]
    return re.compile(r"// phase 4 2c: gated placeholder\nimpl(?:<'a>)? crate::" + trait + r"(?:<'a>)? for (?:[\w:]*::)?" + name + r"(?:<'[a_]>)? \{(?:\}|\n.*?\n\})\n\n?", re.S)


def convert(path):
    s = path.read_text()
    found = list(GATED.finditer(s))
    if not found:
        return False
    for m in reversed(found):
        s = s[:m.start()] + m.group(1) + s[m.end():]
        s = placeholder(m.group(2), m.group(3)).sub('', s, count=1)
    path.write_text(s)
    return True


if __name__ == '__main__':
    print(f'{sum(convert(Path(a)) for a in sys.argv[1:])} files changed')
