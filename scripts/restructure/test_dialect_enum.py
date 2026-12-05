#!/usr/bin/env python3
"""SPEC phase 4, P4-4: mlirformat's test dialect (`crates/mlirformat/tests/test_dialect/test.rs`)
declared as the upstream dialects are (`dialect_enums.py`): an enum of its ops, each with its
lifetime, composed into a registry by its tests instead of registered as a plugin.

    #[mlir::dialect("test", ops = [AffineScopeOp, .., super::test_ops::RegionIfOp], verifier)]
    pub struct TestDialect;

becomes

    #[mlir::dialect("test", ops = [AffineScopeOp<'a>, .., super::test_ops::RegionIfOp<'a>], verifier)]
    pub enum TestDialect<'a> {}

The source is read at a commit (`git show <commit>:<path>`), never from a copy of the repository.

    test_dialect_enum.py <commit>           rewrites
    test_dialect_enum.py --check <commit>   compares
"""

import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
import dialect_enums  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FILE = "crates/mlirformat/tests/test_dialect/test.rs"


def main() -> None:
    args = sys.argv[1:]
    check = args[:1] == ["--check"]
    commit = args[-1]
    src = subprocess.run(["git", "show", f"{commit}:{FILE}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    text = dialect_enums.rewrite(src)
    path = os.path.join(ROOT, FILE)
    if check:
        same = open(path, encoding="utf-8").read() == text
        print("ok" if same else f"FAIL {FILE}")
        sys.exit(0 if same else 1)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


if __name__ == "__main__":
    main()
