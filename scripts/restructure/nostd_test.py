#!/usr/bin/env python3
"""SPEC phase 1 ("tests/ 里没有 crate"): `crates/mlirformat/tests/nostd` is no crate any more (its
`#[path]`s name `.gen.rs` files long gone): the no_std build is checked with
`cargo build -p mlirformat --no-default-features --target <a target without std>`, and reading and
writing a module with the one-thread executor is `crates/mlirformat/tests/nostd.rs`, run with
`--no-default-features`. The root `Cargo.toml` excludes it no more.

    python3 scripts/restructure/nostd_test.py
    python3 scripts/restructure/nostd_test.py --check <before>   (P1-3, replay.py)
"""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OLD = "crates/mlirformat/tests/nostd"
NEW = ROOT / "crates/mlirformat/tests/nostd.rs"

TEST = '''//! mlirformat without its default features (no `std`, no dialect but `builtin`) reads and writes a
//! module with the one-thread executor:
//! `cargo test -p mlirformat --no-default-features --test nostd`. (That the crate builds for a
//! target without `std` is `cargo build -p mlirformat --no-default-features --target <target>`.)

/// What mlir-opt 23.1.5 writes back for a module of builtin ops alone
const MODULE: &str = "module {
  module @inner {
  }
  %0 = unrealized_conversion_cast to i32
}
";

#[test]
fn one_thread_round_trip() {
    let opt = mlirformat::MlirOpt::upstream();
    let module = opt.parse(MODULE, &moremath::ThreadSingle).expect("parse");
    assert_eq!(opt.print(&module, None, &[], &moremath::ThreadSingle).unwrap(), MODULE);
}
'''


def main():
    subprocess.run(["git", "rm", "-r", "-q", OLD], cwd=ROOT, check=True)
    NEW.write_text(TEST)
    toml = ROOT / "Cargo.toml"
    t = toml.read_text()
    line = f'    "{OLD}",\n'
    assert line in t, "the root Cargo.toml excludes no nostd crate"
    toml.write_text(t.replace(line, ""))
    print("nostd_test: crates/mlirformat/tests/nostd -> tests/nostd.rs")


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
