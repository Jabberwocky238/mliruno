#!/usr/bin/env python3
"""SPEC phase 2 / phase 4 step 3: one file of mlirpass's legacy code moves, byte for byte, to where
its port belongs (a dialect's directory, conversion/, transforms/).

    python3 scripts/restructure/move_legacy_file.py SRC DST                     # move
    python3 scripts/restructure/move_legacy_file.py --append SRC DST            # to the end of DST
    python3 scripts/restructure/move_legacy_file.py --check C SRC DST           # compare with commit C
    python3 scripts/restructure/move_legacy_file.py --check C --append SRC DST

Paths are relative to the repository. With --append, SRC goes to the end of DST (an existing
file, such as analysis.rs) after a marker line. --check C reads SRC (and, with --append, DST) at
commit C (`git show`, no copy of the repository) and checks that DST holds what the move makes,
byte for byte, and SRC is gone. Moves only: the port onto SSA<O> is a separate, hand-written change.
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


MARKER = b"\n// ---- moved here as it was from %s, to port onto SSA<O> ----\n\n"


def appended(dst: bytes, src: bytes, name: str) -> bytes:
    return dst.rstrip(b"\n") + b"\n" + MARKER % name.encode() + src


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        commit, rest = args[1], args[2:]
        append = rest[:1] == ["--append"]
        src, dst = rest[-2:]
        show = lambda p: subprocess.run(["git", "show", f"{commit}:{p}"], cwd=ROOT, check=True, capture_output=True).stdout
        want = appended(show(dst), show(src), src) if append else show(src)
        ok = (ROOT / dst).read_bytes() == want and not (ROOT / src).exists()
        print("ok" if ok else "differs")
        return 0 if ok else 1
    if args[:1] == ["--append"]:
        src, dst = (ROOT / a for a in args[1:3])
        dst.write_bytes(appended(dst.read_bytes(), src.read_bytes(), args[1]))
        src.unlink()
        print(f"{args[1]} -> end of {args[2]}")
        return 0
    src, dst = (ROOT / a for a in args[:2])
    if (dst).exists():
        print(f"already there: {args[1]}", file=sys.stderr)
        return 1
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_bytes(src.read_bytes())
    src.unlink()
    print(f"{args[0]} -> {args[1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
