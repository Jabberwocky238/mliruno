#!/usr/bin/env python3
"""Puts `mlirpass::interfaces!(<dialect enum> {});` at the end of each mlirpass dialect's mod.rs
(crates/mlirpass/src/dialects/<d>/mod.rs), the enum the one its `DialectRewrites` impl is for:
every dialect a registry has then has mlirpass's interfaces (none of its ops listed yet). A file
that already has `mlirpass::interfaces!(` is left as it is.

    python3 scripts/restructure/mlirpass_interfaces.py           # write
    python3 scripts/restructure/mlirpass_interfaces.py --check   # list what would change
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIALECTS = ROOT / "crates/mlirpass/src/dialects"
FOR = re.compile(r"DialectRewrites<'a, O>\s+for\s+((?:mlirformat::)[A-Za-z0-9_:#]+Dialect)<'a>")


def main():
    check = "--check" in sys.argv
    changed = []
    for m in sorted(DIALECTS.glob("*/mod.rs")):
        s = m.read_text()
        if "mlirpass::interfaces!(" in s:
            continue
        found = FOR.search(s)
        if not found:
            sys.exit(f"{m}: no DialectRewrites impl for a dialect enum")
        line = f"\n// The dialect's ops of mlirpass's interfaces (none listed yet)\nmlirpass::interfaces!({found.group(1)} {{}});\n"
        changed.append(m)
        if not check:
            m.write_text(s.rstrip("\n") + "\n" + line)
    for m in changed:
        print(m.relative_to(ROOT))
    print(f"{len(changed)} files {'would change' if check else 'changed'}", file=sys.stderr)


if __name__ == "__main__":
    main()
