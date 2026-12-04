#!/usr/bin/env python3
"""SPEC phase 1, P1-8: with a dialect's feature off, reading its op is `unregistered op`: writes
`crates/mlirformat/tests/feature_off.rs`, a test for each dialect (but builtin, always on), built
only where its feature is off:

    cargo test -p mlirformat --no-default-features --features std,dialect.func --test feature_off

The op of each test is the first op of the dialect (by file name), in the generic form.

    python3 scripts/accept/feature_off_tests.py [--check]
"""
import re
import sys
from pathlib import Path

FMT = Path(__file__).resolve().parents[2] / "crates/mlirformat"
OUT = FMT / "tests/feature_off.rs"


def first_op(d):
    for f in sorted(d.glob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        m = re.search(r'#\[mlir::op\(\s*"([^"]+)"', f.read_text())
        if m:
            return m[1]
    return None


def render():
    feats = set(re.findall(r'^"?(dialect\.[\w]+)"?\s*=', (FMT / "Cargo.toml").read_text(), re.M))
    out = [
        "//! P1-8: with a dialect's feature off, reading its op is `unregistered op`. Each test is built",
        "//! only where its dialect is off:",
        "//! `cargo test -p mlirformat --no-default-features --features std,dialect.<other> --test feature_off`.",
        "//! Written by `scripts/accept/feature_off_tests.py`.",
        "",
        "#[allow(unused_imports)]",
        "use mlirformat::MlirOpt;",
        "",
        "/// Reading the generic op `name` is `unregistered op `name``",
        "#[allow(dead_code)]",
        "fn unregistered(name: &str) {",
        "    let opt = MlirOpt::upstream();",
        "    let src = format!(\"\\\"{name}\\\"() : () -> ()\");",
        "    let e = opt.parse_op(&[], &src, &moremath::ThreadSingle).err().unwrap_or_else(|| panic!(\"`{name}` read with its dialect off\"));",
        "    assert_eq!(e.msg, format!(\"unregistered op `{name}`\"));",
        "}",
    ]
    for d in sorted(p for p in (FMT / "src/dialects").iterdir() if (p / "mod.rs").is_file()):
        if d.name == "builtin" or f"dialect.{d.name}" not in feats:
            continue
        op = first_op(d)
        if not op:
            continue
        out += ["", f'#[cfg(not(feature = "dialect.{d.name}"))]', "#[test]", f"fn {d.name}_off() {{", f'    unregistered("{op}");', "}"]
    return "\n".join(out) + "\n"


def main():
    text = render()
    if "--check" in sys.argv[1:]:
        ok = OUT.is_file() and OUT.read_text() == text
        print("feature_off_tests: " + ("up to date" if ok else "differs"))
        sys.exit(0 if ok else 1)
    OUT.write_text(text)
    print(f"feature_off_tests: {text.count('#[test]')} tests")


if __name__ == "__main__":
    main()
