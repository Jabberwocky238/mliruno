#!/usr/bin/env python3
"""Writes crates/mlirpass/tests/fixtures/<file>.<k>.{args,generic.mlir,out.mlir} for upstream test files
named on the command line: mlirpass's upstream pass tests (`tests/upstream_passes.rs`).

    python3 scripts/accept/pass_fixtures.py <upstream file name>...   (as in tests/corpus/upstream/)

For each `// RUN: mlir-opt %s <args> | FileCheck ..` line `k` of the file (lines continued by `\\`
joined; a RUN of `not mlir-opt` or without FileCheck is left out): `<args>` one a line, and what
mlir-opt 23.1.5 writes for the corpus's generic form of the file (`tests/corpus/generic/`, the
input the test reads) with those arguments, generic (`--mlir-print-op-generic`) and custom, chunk by
chunk; a chunk only mlir-opt's test build reads (its test dialect) is `// UNSUPPORTED: ..`.
`-verify-diagnostics` is dropped: split into chunks, a chunk mlir-opt refuses prints nothing (what
the test expects of it then). A run mlir-opt fails whole is listed in `SKIPPED` instead.
"""

import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "tests" / "corpus"
OUT = ROOT / "crates" / "mlirpass" / "tests" / "fixtures"
# mlir/test's directories besides Dialect/
TOP = {"Analysis", "Bytecode", "CAPI", "Conversion", "Examples", "IR", "Integration", "Pass", "Rewrite", "Target", "Transforms", "lib", "mlir-opt", "mlir-tblgen", "python"}
MLIR_OPT = Path(os.environ.get("MLIR_OPT", Path.home() / "llvm-project" / "build-mlir" / "bin" / "mlir-opt"))


def runs(text: str) -> list[list[str]]:
    lines, cur = [], ""
    for l in text.splitlines():
        m = re.match(r"\s*//\s*RUN:\s?(.*)", l)
        if not m:
            continue
        part = m.group(1).rstrip()
        if part.endswith("\\"):
            cur += part[:-1] + " "
            continue
        lines.append(cur + part)
        cur = ""
    out = []
    for line in lines:
        head = line.split("|")[0].strip()
        if "FileCheck" not in line or not head.startswith("mlir-opt"):
            continue
        args = shlex.split(head)[1:]
        if "%s" not in args:
            continue
        # the expected diagnostics are not this test's: a chunk mlir-opt refuses prints nothing
        out.append([a for a in args if a not in ("%s", "-verify-diagnostics", "--verify-diagnostics")])
    return out


def main() -> None:
    skipped = (OUT / "SKIPPED").read_text().splitlines() if (OUT / "SKIPPED").exists() else []
    for name in sys.argv[1:]:
        # a test of mlir/test/Dialect/<D> is named `Dialect__<D>__..` (the corpus leaves `Dialect__` out)
        top = name.split("__", 1)[0]
        stem = ("" if top in TOP else "Dialect__") + name.removesuffix(".mlir")
        source = (CORPUS / "upstream" / name).read_text()
        generic = CORPUS / "generic" / name
        for k, args in enumerate(runs(source)):
            run = f"{stem}.{k}"
            split = any(a.lstrip("-") == "split-input-file" for a in args)
            chunk_args = [a for a in args if a.lstrip("-") != "split-input-file"]
            text = generic.read_text()
            chunks = text.split("// -----") if split else [text]
            outs: list[list[str]] = [[], []]
            whole_fail = None
            for chunk in chunks:
                tmp = OUT / f".{run}.chunk.mlir"
                tmp.write_text(chunk)
                for j, extra in enumerate((["--mlir-print-op-generic"], [])):
                    r = subprocess.run([str(MLIR_OPT), str(tmp), *chunk_args, *extra], capture_output=True, text=True)
                    if r.returncode == 0:
                        outs[j].append(r.stdout)
                    elif "unregistered dialect" in r.stderr or "not found for custom op" in r.stderr:
                        # read with mlir-opt's test dialect upstream, which this mlir-opt lacks: no
                        # reference for it
                        outs[j].append("// UNSUPPORTED: mlir-opt reads it with its test dialect only\n")
                    else:
                        # mlir-opt refuses it (what the test's expected diagnostics are about): no output
                        outs[j].append("")
                        if not split:
                            whole_fail = r.stderr.strip().splitlines()[-1:] or ["failed"]
                tmp.unlink()
            if whole_fail:
                line = f"{run}\tmlir-opt failed: {whole_fail[0][:120]}"
                if not any(s.startswith(run + "\t") for s in skipped):
                    skipped.append(line)
                print(f"{run}: skipped ({whole_fail[0][:80]})")
                continue
            sep = "// -----\n"
            (OUT / f"{run}.args").write_text("".join(a + "\n" for a in args))
            (OUT / f"{run}.generic.mlir").write_text(sep.join(outs[0]))
            (OUT / f"{run}.out.mlir").write_text(sep.join(outs[1]))
            print(f"{run}: {' '.join(args)}")
    (OUT / "SKIPPED").write_text("".join(s + "\n" for s in sorted(set(skipped))))


if __name__ == "__main__":
    main()
