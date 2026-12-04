#!/usr/bin/env python3
"""SPEC phase 2 / phase 4 step 3: one file of mlirpass's legacy code moves, byte for byte, to where
its port belongs (a dialect's directory, conversion/, transforms/).

    python3 scripts/restructure/move_legacy_file.py SRC DST            # move
    python3 scripts/restructure/move_legacy_file.py --check C SRC DST  # compare with commit C

Paths are relative to the repository. --check C reads SRC at commit C (`git show`, no copy of the
repository) and checks that DST holds it byte for byte and SRC is gone. Moves only: the port onto
SSA<O> is a separate, hand-written change.
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        commit, src, dst = args[1:4]
        old = subprocess.run(["git", "show", f"{commit}:{src}"], cwd=ROOT, check=True, capture_output=True).stdout
        ok = (ROOT / dst).read_bytes() == old and not (ROOT / src).exists()
        print("ok" if ok else "differs")
        return 0 if ok else 1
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
