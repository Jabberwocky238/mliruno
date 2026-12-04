#!/usr/bin/env python3
"""SPEC phase 3 (3B): what is not export leaves mlirtarget.

Moved, unchanged (the hand-written changes that make them build where they land come after):

* the command line (`src/main.rs`) -> the root package's src/main.rs
* the tests that run passes (`tests/passes.rs`, `vulkan.rs`, `spirv_glsl.rs`) and what they share
  (`tests/common/`, `tests/support/`) -> the root's tests/

Deleted:

* loading plugin libraries at run time (`build.rs`'s `PLUGIN_ABI`, `sampleplugin/`, `tests/plugin.rs`,
  `scripts/plugin.sh`); `src/plugin.rs` itself is cut down by hand
* `src/object/` (mlirllvm has its own, `crates/mlirllvm/src/object/`) and `src/registry.gen.rs`
  (`passes()`: mlirtarget runs no pass)

    python3 scripts/restructure/p3_mlirtarget_split.py            # do it
    python3 scripts/restructure/p3_mlirtarget_split.py --check C  # the moved files against commit C's

--check reads the sources with `git show C:<path>` and compares them byte for byte with the files
in the working tree; it changes nothing.
"""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TG = "crates/mlirtarget"

MOVED = [
    (f"{TG}/src/main.rs", "src/main.rs"),
    (f"{TG}/tests/passes.rs", "tests/passes.rs"),
    (f"{TG}/tests/vulkan.rs", "tests/vulkan.rs"),
    (f"{TG}/tests/spirv_glsl.rs", "tests/spirv_glsl.rs"),
    (f"{TG}/tests/common", "tests/common"),
    (f"{TG}/tests/support", "tests/support"),
]
DELETED = [
    f"{TG}/build.rs",
    f"{TG}/sampleplugin",
    f"{TG}/tests/plugin.rs",
    f"{TG}/scripts/plugin.sh",
    f"{TG}/src/object",
    f"{TG}/src/registry.gen.rs",
]


def git(*args: str) -> bytes:
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True, capture_output=True).stdout


def files(rev: str, path: str) -> list[str]:
    """The files under `path` at `rev` (`path` itself when it is a file)."""
    out = git("ls-tree", "-r", "--name-only", rev, "--", path).decode().split("\n")
    return [f for f in out if f]


def check(rev: str) -> int:
    bad = n = 0
    for src, dst in MOVED:
        for f in files(rev, src):
            n += 1
            p = ROOT / (dst + f[len(src):])
            if not p.exists() or p.read_bytes() != git("show", f"{rev}:{f}"):
                print(f"differs: {p.relative_to(ROOT)}", file=sys.stderr)
                bad += 1
    for d in DELETED:
        if (ROOT / d).exists():
            print(f"still there: {d}", file=sys.stderr)
            bad += 1
    print(f"{n - bad} of {n} moved files match {rev}")
    return 1 if bad else 0


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        return check(args[1])
    for src, dst in MOVED:
        s, d = ROOT / src, ROOT / dst
        if d.exists():
            print(f"already there: {dst}", file=sys.stderr)
            return 1
        d.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(s, d)
    for d in DELETED:
        p = ROOT / d
        if p.is_dir():
            shutil.rmtree(p)
        elif p.exists():
            p.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main())
