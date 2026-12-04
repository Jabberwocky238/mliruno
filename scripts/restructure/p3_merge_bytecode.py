#!/usr/bin/env python3
"""SPEC phase 3: mlirbytecode is deleted; what it wrote that mlirtarget exports moves there.

Moved, unchanged (the glue that builds them in mlirtarget is a separate, hand-written change):

* llvm dialect -> `.ll` text (`types/llvmir/export.rs`, with `mod.rs` for its helpers)
  -> crates/mlirtarget/src/targets/llvmir/
* SPIR-V binary written (`types/spirv/{mod,write,tables.gen}.rs`) -> crates/mlirtarget/src/targets/spirv/
* the `Pool` / `Write` traits (`format.rs`) -> crates/mlirtarget/src/format.rs
* the SPIR-V tables' generator (`scripts/spirv_tables.py`) -> crates/mlirtarget/scripts/
* the SPIR-V writing test and its `mlir-translate --serialize-spirv` references (`*.spv`, not the
  read-back `*.rt.spv` / `*.read.mlir`) -> crates/mlirtarget/tests/spirv_serialize/

Deleted: the rest of crates/mlirbytecode (MLIR bytecode, LLVM bitcode, `.ll` read into the llvm
dialect, SPIR-V read, `Binaries` / `Read` / `Plugin` / `Registry`), the root's tests/bytecode
and scripts/mlirbc_fixtures.py.

    python3 scripts/restructure/p3_merge_bytecode.py            # do it
    python3 scripts/restructure/p3_merge_bytecode.py --check C  # the moved files against commit C's sources

--check reads the sources with `git show C:<path>` and compares them byte for byte with the files
in the working tree; it changes nothing.
"""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
BC = "crates/mlirbytecode"
TG = "crates/mlirtarget"

FILES = [
    (f"{BC}/src/types/llvmir/export.rs", f"{TG}/src/targets/llvmir/export.rs"),
    (f"{BC}/src/types/llvmir/mod.rs", f"{TG}/src/targets/llvmir/mod.rs"),
    (f"{BC}/src/types/spirv/mod.rs", f"{TG}/src/targets/spirv/mod.rs"),
    (f"{BC}/src/types/spirv/write.rs", f"{TG}/src/targets/spirv/write.rs"),
    (f"{BC}/src/types/spirv/tables.gen.rs", f"{TG}/src/targets/spirv/tables.gen.rs"),
    (f"{BC}/src/format.rs", f"{TG}/src/format.rs"),
    (f"{BC}/scripts/spirv_tables.py", f"{TG}/scripts/spirv_tables.py"),
    (f"{BC}/tests/spirv/main.rs", f"{TG}/tests/spirv_serialize/main.rs"),
    (f"{BC}/tests/spirv/write.rs", f"{TG}/tests/spirv_serialize/write.rs"),
]
SPV = f"{BC}/tests/spirv/fixtures/modules"
SPV_DST = f"{TG}/tests/spirv_serialize/fixtures/modules"
DELETED = [BC, "tests/bytecode", "scripts/mlirbc_fixtures.py"]


def git(*args: str) -> bytes:
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True, capture_output=True).stdout


def moves(rev: str | None) -> list[tuple[str, str]]:
    """Every (source, destination) path; the fixtures as `rev` (or the working tree) has them."""
    if rev is None:
        spv = sorted(p.name for p in (ROOT / SPV).iterdir())
    else:
        spv = sorted(pathlib.PurePosixPath(p).name for p in git("ls-tree", "--name-only", f"{rev}:{SPV}").decode().split())
    spv = [n for n in spv if n.endswith(".spv") and not n.endswith(".rt.spv")]
    return FILES + [(f"{SPV}/{n}", f"{SPV_DST}/{n}") for n in spv]


def check(rev: str) -> int:
    bad = 0
    pairs = moves(rev)
    for src, dst in pairs:
        want = git("show", f"{rev}:{src}")
        p = ROOT / dst
        if not p.exists() or p.read_bytes() != want:
            print(f"differs: {dst}", file=sys.stderr)
            bad += 1
    for d in DELETED:
        if (ROOT / d).exists():
            print(f"still there: {d}", file=sys.stderr)
            bad += 1
    print(f"{len(pairs) - bad} of {len(pairs)} moved files match {rev}")
    return 1 if bad else 0


def main() -> int:
    args = sys.argv[1:]
    if args[:1] == ["--check"]:
        return check(args[1])
    for src, dst in moves(None):
        d = ROOT / dst
        d.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / src, d)
    for d in DELETED:
        p = ROOT / d
        if p.is_dir():
            shutil.rmtree(p)
        elif p.exists():
            p.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main())
