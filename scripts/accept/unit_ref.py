#!/usr/bin/env python3
"""SPEC phase 1, P1-12: the expectations of the unit tests come from mlir-opt 23.1.5.

    python3 scripts/accept/unit_ref.py [paths...]     (default: crates/mlirformat/src)

Reads every `mlir_cases! { .. }` in the Rust sources under the paths. A case is one of

    accept <name> { input: "..", custom: "..", generic: ".." }
    reject_parse <name> { input: "..", error: ".." }
    reject_verify <name> { input: "..", error: ".." }

(string literals: plain with escapes, or raw `r#".."#`). For each case it runs `$MLIR_OPT`:

- accept: `mlir-opt` must take the input, and print `custom` (default form) and `generic`
  (`--mlir-print-op-generic`) byte for byte;
- reject_parse: `mlir-opt` must refuse the input even with the verifier off
  (`--mlir-very-unsafe-disable-verifier-on-parsing`);
- reject_verify: `mlir-opt` must take the input with the verifier off and refuse it with it on;
- both: `error` is the message of the first `error:` line `mlir-opt` prints.

Prints one line per failed case and a final count line; exits 1 if any case fails or none is found.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MLIR_OPT = os.environ.get("MLIR_OPT", str(Path.home() / "llvm-project/build-mlir/bin/mlir-opt"))
KINDS = ("accept", "reject_parse", "reject_verify")
FIELDS = {"accept": {"input", "custom", "generic"}, "reject_parse": {"input", "error"}, "reject_verify": {"input", "error"}}

ESCAPES = {"n": "\n", "t": "\t", "r": "\r", "0": "\0", "\\": "\\", '"': '"', "'": "'"}


class Bad(Exception):
    pass


def string_lit(s: str, i: int) -> tuple[str, int]:
    """The value of the string literal at `i` and the index after it"""
    m = re.compile(r'r(#*)"').match(s, i)
    if m:
        close = '"' + m.group(1)
        end = s.find(close, m.end())
        if end < 0:
            raise Bad("unterminated raw string")
        return s[m.end():end], end + len(close)
    if s[i] != '"':
        raise Bad(f"expected a string literal at {s[i:i + 30]!r}")
    out, j = [], i + 1
    while s[j] != '"':
        if s[j] == "\\":
            c = s[j + 1]
            if c == "\n":  # line continuation: skip the newline and the next line's indent
                j += 2
                while s[j] in " \t\n":
                    j += 1
                continue
            if c == "u":
                close = s.index("}", j)
                out.append(chr(int(s[j + 3:close], 16)))
                j = close + 1
                continue
            if c == "x":
                out.append(chr(int(s[j + 2:j + 4], 16)))
                j += 4
                continue
            out.append(ESCAPES[c])
            j += 2
        else:
            out.append(s[j])
            j += 1
    return "".join(out), j + 1


def ws(s: str, i: int) -> int:
    while True:
        m = re.compile(r"\s+|//[^\n]*").match(s, i)
        if not m or m.end() == i:
            return i
        i = m.end()


def cases_in(src: str):
    """(kind, name, fields, line) for every case of every `mlir_cases!` in `src`"""
    for m in re.finditer(r"\bmlir_cases!\s*\{", src):
        i = m.end()
        while True:
            i = ws(src, i)
            if src[i] == "}":
                break
            km = re.compile(r"(\w+)\s+(\w+)\s*\{").match(src, i)
            if not km or km.group(1) not in KINDS:
                raise Bad(f"line {src.count(chr(10), 0, i) + 1}: expected `accept|reject_parse|reject_verify <name> {{`")
            kind, name, line = km.group(1), km.group(2), src.count("\n", 0, i) + 1
            i = km.end()
            fields: dict[str, str] = {}
            while True:
                i = ws(src, i)
                if src[i] == "}":
                    i += 1
                    break
                fm = re.compile(r"(\w+)\s*:\s*").match(src, i)
                if not fm:
                    raise Bad(f"line {line}: case {name}: expected `field: \"..\"`")
                val, i = string_lit(src, fm.end())
                fields[fm.group(1)] = val
                i = ws(src, i)
                if src[i] == ",":
                    i += 1
            if set(fields) != FIELDS[kind]:
                raise Bad(f"line {line}: case {name}: fields {sorted(fields)}, want {sorted(FIELDS[kind])}")
            yield kind, name, fields, line
            i = ws(src, i)
            if src[i] == ",":
                i += 1


def opt(text: str, *flags: str) -> tuple[bool, str, str]:
    p = subprocess.run([MLIR_OPT, *flags, "-"], input=text, capture_output=True, text=True, timeout=60)
    return p.returncode == 0, p.stdout, p.stderr


def first_error(stderr: str) -> str:
    for l in stderr.splitlines():
        m = re.search(r"\berror: (.*)$", l)
        if m:
            return m.group(1)
    return ""


def check(kind: str, f: dict[str, str]) -> str | None:
    """None if mlir-opt agrees with the case, else why not"""
    text = f["input"]
    if kind == "accept":
        ok, out, err = opt(text)
        if not ok:
            return f"mlir-opt refuses it: {first_error(err)}"
        if out != f["custom"]:
            return f"custom differs; mlir-opt prints:\n{out}"
        ok, out, err = opt(text, "--mlir-print-op-generic")
        if out != f["generic"]:
            return f"generic differs; mlir-opt prints:\n{out}"
        return None
    unverified, _, perr = opt(text, "--mlir-very-unsafe-disable-verifier-on-parsing")
    ok, _, err = opt(text)
    if ok:
        return "mlir-opt takes it"
    if kind == "reject_parse" and unverified:
        return "mlir-opt refuses it only at verify, not at parse"
    if kind == "reject_verify" and not unverified:
        return f"mlir-opt refuses it at parse: {first_error(perr)}"
    got = first_error(err)
    if got != f["error"]:
        return f"error differs; mlir-opt says: {got}"
    return None


def main():
    paths = [Path(a) for a in sys.argv[1:]] or [ROOT / "crates/mlirformat/src"]
    files = sorted({p for d in paths for p in ([d] if d.is_file() else d.rglob("*.rs")) if "target" not in p.parts})
    total = failed = 0
    for p in files:
        src = p.read_text()
        if "mlir_cases!" not in src:
            continue
        rel = p.relative_to(ROOT) if p.is_relative_to(ROOT) else p
        try:
            cases = list(cases_in(src))
        except Bad as e:
            print(f"  {rel}: {e}")
            failed += 1
            continue
        for kind, name, fields, line in cases:
            total += 1
            why = check(kind, fields)
            if why:
                failed += 1
                print(f"  {rel}:{line}: {kind} {name}: {why}")
    print(f"P1-12 unit cases checked against mlir-opt: {total}, failed {failed}")
    sys.exit(1 if failed or total == 0 else 0)


if __name__ == "__main__":
    main()
