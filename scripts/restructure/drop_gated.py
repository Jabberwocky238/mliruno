#!/usr/bin/env python3
"""Phase 4 step 2c: an item gated `#[cfg(any())] // phase 4 2c: gated..` whose job the SSA's
`Parse` / `Print` / `VerifyOp` already do goes, the marker, its doc and its body.

Usage: drop_gated.py files...
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from print_on_ssa import close  # noqa: E402

MARK = re.compile(r"[ \t]*#\[cfg\(any\(\)\)\] // phase 4 2c: gated[^\n]*\n")


def drop(s):
    while m := MARK.search(s):
        i = m.end()
        # past the item's doc and attributes
        while re.match(r'[ \t]*(//|#\[)', s[i:]):
            i = s.index('\n', i) + 1
        brace, semi = s.find('{', i), s.find(';\n', i)
        # an item of no body (`const ..;`, `use ..;`) ends at its `;`
        end = semi + 2 if semi != -1 and (brace == -1 or semi < brace) else close(s, brace) + 1
        if s[end:end + 1] == '\n':
            end += 1
        if s[end:end + 1] == '\n' and s[m.start() - 1:m.start()] == '\n' and s[m.start() - 2:m.start()] == '\n\n':
            end += 1
        s = s[:m.start()] + s[end:]
    return s


if __name__ == '__main__':
    n = 0
    for a in sys.argv[1:]:
        p = Path(a)
        s = p.read_text()
        t = drop(s)
        if t != s:
            p.write_text(t)
            n += 1
    print(f'{n} files changed')
