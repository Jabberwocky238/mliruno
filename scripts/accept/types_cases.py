#!/usr/bin/env python3
"""SPEC phase 1, P1-11: every spelling of what a dialect's `_types.rs` declares (each enum case,
by its `#[serde(rename = "..")]`, and each keyword a `"..." =>` arm reads) is in one of the
dialect's own cases (its `mod.rs`): a word of a case's input, not inside an op name or a value
name. Missing ones are filled from upstream's test chunks (and their top-level ops), taken
greedily: the chunk mlir-opt 23.1.5 reads and verifies that has the most missing spellings; then
a case with another case of the same enum, that one swapped for the missing one.

    python3 scripts/accept/types_cases.py [--dialect NS ..] [--jobs N] [--max BYTES] [--report]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, sound, tests_block  # noqa: E402
import upstream_cases as up  # noqa: E402
import variant_cases as vc  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())
DIALECTS = FMT / "src/dialects"


# what neither has: an input written here, an accept case if mlir-opt verifies it, else a
# reject_verify case if it reads it (a spelling an op takes in no valid use, as ptr's acq_rel)
HAND = {
    "linalg": [
        "func.func @f(%f: tensor<2x3x3x5xf32>, %o: tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32> {\n  %r = linalg.winograd_filter_transform fmr(F_2_3) ins(%f : tensor<2x3x3x5xf32>) outs(%o : tensor<4x4x5x2xf32>) -> tensor<4x4x5x2xf32>\n  return %r : tensor<4x4x5x2xf32>\n}\n",
        "func.func @f(%f: tensor<2x5x5x5xf32>, %o: tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32> {\n  %r = linalg.winograd_filter_transform fmr(F_2_5) ins(%f : tensor<2x5x5x5xf32>) outs(%o : tensor<6x6x5x2xf32>) -> tensor<6x6x5x2xf32>\n  return %r : tensor<6x6x5x2xf32>\n}\n",
    ],
    "ptr": [
        "func.func @f(%p: !ptr.ptr<#ptr.generic_space>) -> i32 {\n  %r = ptr.load %p atomic acq_rel alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32\n  return %r : i32\n}\n",
    ],
    "spirv": [
        "func.func private @types(!spirv.rtarray<f32, stride=4>, !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>>, !spirv.coopmatrix<4x4xf32, Subgroup, MatrixA>, !spirv.arm.tensor<1x16xi8>) -> ()\n",
    ],
}


def spellings(d):
    f = DIALECTS / d / "_types.rs"
    if not f.is_file():
        return set()
    t = f.read_text()
    words = set(re.findall(r'#\[serde\(rename = "([^"]+)"\)\]', t))
    words |= set(re.findall(r'"([A-Za-z_][\w.]*)"\s*(?:\|\s*"[^"]*"\s*)*=>', t))
    words |= {w for m in re.finditer(r'((?:"[A-Za-z_][\w.]*"\s*\|\s*)+"[A-Za-z_][\w.]*")\s*=>', t) for w in re.findall(r'"([^"]+)"', m[1])}
    return {w.lstrip("_") for w in words if w.lstrip("_")}


def words_of(text):
    """The words of `text` that are not inside an op name (`a.b`), a value (`%x`), a block
    (`^bb`) or a symbol (`@f`); and what a type or an attribute of a dialect is called after its
    dialect (`rtarray` of `!spirv.rtarray<..>`, `arm.tensor` of `!spirv.arm.tensor<..>`)"""
    named = set(re.findall(r"[!#][a-z_]\w*\.([\w.]*\w)", text))
    text = re.sub(r"[%^@][\w$.#-]+", " ", text)
    text = re.sub(r'"[\w]+\.[\w.]+"', " ", text)
    text = re.sub(r"\b[a-z_]\w*\.[\w.]+", " ", text)
    return set(re.findall(r"[A-Za-z_]\w*", text)) | named


def case_inputs(text):
    return [m[2] for m in re.finditer(r'input: r(#+)"(.*?)"\1', text, re.S)]


def missing_of(d):
    want = spellings(d)
    have = set()
    for i in case_inputs((DIALECTS / d / "mod.rs").read_text()):
        have |= words_of(i)
    return want - have


def work(item):
    d, texts, limit = item
    missing = missing_of(d)
    if not missing:
        return d, [], missing
    prefix = d + "."
    cands = []
    for t in texts.values():
        if prefix not in t and f"#{d}." not in t and f"!{d}." not in t:
            continue
        for c in t.split("// -----"):
            if "expected-error" in c:
                continue
            c = up.clean(c)
            pieces = [c] if len(c) <= limit else []
            aliases, items = up.tops(c)
            if len(items) > 1:
                pieces += [(aliases + "\n" if aliases else "") + up.with_symbols(it, items) for it in items]
            for q in pieces:
                if len(q) <= limit:
                    n = len(words_of(q) & missing)
                    if n:
                        cands.append((n, q))
    cands.sort(key=lambda x: (-x[0], len(x[1])))
    added, tried = [], 0
    for _, q in cands:
        if not missing or tried > 150:
            break
        if not (words_of(q) & missing):
            continue
        tried += 1
        rc, custom, _ = run([], q)
        if rc or not sound(q, custom):
            continue
        rc, generic, _ = run(["--mlir-print-op-generic"], q)
        if rc:
            continue
        added.append((q, custom, generic))
        missing -= words_of(q)
    # what no chunk has: a case of the dialect with a sibling case of the same enum, the one
    # spelling put for the other
    if missing:
        inputs = case_inputs((DIALECTS / d / "mod.rs").read_text()) + [q for q, _, _ in added]
        for e in enums(d):
            for w in sorted(missing & e):
                for sib in sorted(e - {w}):
                    hit = next((i for i in inputs if re.search(r"(?<![\w.%@^])" + re.escape(sib) + r"(?![\w.])", i)), None)
                    if not hit:
                        continue
                    q = re.sub(r"(?<![\w.%@^])" + re.escape(sib) + r"(?![\w.])", w, hit, count=1)
                    rc, custom, _ = run([], q)
                    rc2, generic, _ = run(["--mlir-print-op-generic"], q) if rc == 0 else (1, "", "")
                    if rc == 0 and rc2 == 0 and sound(q, custom):
                        added.append((q, custom, generic))
                        missing = missing - words_of(q)
                        break
    for q in HAND.get(d, []):
        if not (words_of(q) & missing):
            continue
        rc, custom, error = run([], q)
        if rc == 0:
            rc2, generic, _ = run(["--mlir-print-op-generic"], q)
            if rc2 == 0 and sound(q, custom):
                added.append((q, custom, generic))
                missing = missing - words_of(q)
        elif sound(q, error=error) and run([vc.UNCHECKED], q)[0] == 0:
            added.append(("reject_verify", q, error))
            missing = missing - words_of(q)
    return d, added, missing


def enums(d):
    """The spellings of each enum of `d`'s `_types.rs`"""
    t = (DIALECTS / d / "_types.rs").read_text()
    out = []
    for m in re.finditer(r"pub enum \w+[^{]*\{(.*?)\n\}", t, re.S):
        e = {w.lstrip("_") for w in re.findall(r'#\[serde\(rename = "([^"]+)"\)\]', m[1])}
        if len(e) > 1:
            out.append(e)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--max", type=int, default=6000)
    ap.add_argument("--report", action="store_true")
    opts = ap.parse_args()
    ds = sorted(p.parent.name for p in DIALECTS.glob("*/_types.rs"))
    ds = [d for d in ds if (not opts.dialect or d in opts.dialect) and str((DIALECTS / d / "mod.rs").relative_to(Path(__file__).parents[2])) not in BUSY]
    if opts.report:
        for d in ds:
            m = missing_of(d)
            print(f"{d}: {len(m)} of {len(spellings(d))} spellings in no case" + (f": {', '.join(sorted(m))}" if m else ""))
        return
    texts = {}
    for f in sorted(up.UPSTREAM.rglob("*.mlir")):
        try:
            texts[f] = f.read_text()
        except (UnicodeDecodeError, OSError):
            pass
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(work, [(d, texts, opts.max) for d in ds]))
    total = 0
    for d, added, missing in results:
        if added:
            path = DIALECTS / d / "mod.rs"
            text = path.read_text()
            if "mlir_cases!" in text:
                text = vc.insert(text, added, f"{d}_types")
            else:
                text = text.rstrip("\n") + "\n\n" + tests_block([(c, f"{d}_types_cover_{i}", a, b, None) if c == "reject_verify" else ("accept", f"{d}_types_cover_{i}", c, a, b) for i, (c, a, b) in enumerate(added)])
            path.write_text(text)
            total += len(added)
        print(f"{d}: {len(added)} cases added, {len(missing)} spellings in none")
    print(f"{total} cases added")


if __name__ == "__main__":
    main()
