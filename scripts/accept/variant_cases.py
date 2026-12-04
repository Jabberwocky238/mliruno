#!/usr/bin/env python3
"""SPEC phase 1, P1-10 (declaration coverage): more accept cases for an op whose cases miss part of
its checklist, as `tests/op_cases.rs` makes it: a variadic operand or result group "empty" and
"not empty", an optional or unit property "set" and "unset".

What a case shows is read off mlir-opt 23.1.5's generic form of it (`operandSegmentSizes` /
`resultSegmentSizes`, the number of operands and results, the keys of the properties); the
candidates are upstream's test pieces (as `upstream_cases.py` cuts them) and the op's doc
examples, each kept only if mlir-opt reads and verifies it and it ticks an item no case has yet.
The cases are added to the op file's `mlir_cases!`.

    python3 scripts/accept/variant_cases.py [--dialect NS ..] [--jobs N] [--report]
"""
import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, lit, run  # noqa: E402
import upstream_cases as up  # noqa: E402
import doc_cases as doc  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())


def decl(text, name):
    """(operand groups [(name, variadic)], result groups [(name, variadic)], props
    [(key, checked)]) of `#[mlir::op("name")]` in `text`"""
    m = re.search(r'#\[mlir::op\(\s*"' + re.escape(name) + r'"([^\n]*)\)\]\s*pub struct \w+(?:<[^>]*>)?\s*\{(.*?)\n\}', text, re.S)
    if not m:
        return None
    head, body = m[1], m[2]
    rm = re.search(r"\bresults\(([^)]*)\)", head)
    results = [r.strip() for r in rm[1].split(",") if r.strip()] if rm else []
    operands, rgroups, props = [], {}, []
    for attrs, ident, ty in re.findall(r"((?:#\[[^\n]*\]\s*)*)pub (\w+): ([^\n]+),", body):
        ty = ty.strip()
        nm = re.search(r'name = "([^"]+)"', attrs)
        key = nm[1] if nm else ident
        variadic = ty.startswith(("Vec<", "Option<"))
        if "#[slot" in attrs:
            operands.append((key, variadic))
        elif "#[region" in attrs or "#[successor" in attrs or ty in ("RegionId", "Vec<RegionId>", "BlockId", "Vec<BlockId>"):
            continue
        elif ident in results:
            rgroups[ident] = (key, variadic)
        elif "#[dtype" in attrs or ty.startswith(("Type<", "Vec<Type")):
            continue
        elif ty == "bool":
            props.append(key)
        elif ty.startswith("Option<Attribute") and "default" not in attrs:
            props.append(key)
    return operands, [rgroups[r] for r in results if r in rgroups], props


def unreachable():
    """(op, field, what) the checklist leaves out: `UNREACHABLE` of tests/op_cases.rs"""
    text = (FMT / "tests/op_cases.rs").read_text()
    block = text.split("const UNREACHABLE", 1)[1].split("\n];", 1)[0]
    return set(re.findall(r'\("([^"]+)", "([^"]+)", "([^"]+)", "', block))


UNREACHABLE = unreachable()


def checklist(d, name=None):
    operands, results, props = d
    items = set()
    for k, v in operands + results:
        if v:
            items |= {(k, "empty"), (k, "not empty")}
    for k in props:
        items |= {(k, "set"), (k, "unset")}
    items = {(k, w) for k, w in items if (name, k, w) not in UNREACHABLE}
    return items


def balanced(s, at):
    """The text in the brackets opening at `s[at]`"""
    pairs = {"(": ")", "<": ">", "{": "}", "[": "]"}
    depth, i, q = 0, at, False
    while i < len(s):
        c = s[i]
        if c == '"' and s[i - 1] != "\\":
            q = not q
        elif not q and c in pairs:
            depth += 1
        elif not q and c in pairs.values() and not (c == ">" and s[i - 1] == "-"):
            depth -= 1
            if depth == 0:
                return s[at + 1:i]
        i += 1
    return s[at + 1:]


def top_split(s):
    out, depth, cur, q = [], 0, "", False
    for i, c in enumerate(s):
        if c == '"' and (i == 0 or s[i - 1] != "\\"):
            q = not q
        if not q and c in "([{<":
            depth += 1
        elif not q and c in ")]}>" and not (c == ">" and i > 0 and s[i - 1] == "-"):
            depth -= 1
        if c == "," and depth == 0 and not q:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def ticks(generic, name, d):
    """The checklist items the ops `name` of `generic` show"""
    operands, results, props = d
    got = set()
    for m in re.finditer(r'^(\s*)(?:(%[\w$.-]+)(?::(\d+))?(?:, %[\w$.-]+)* = )?"' + re.escape(name) + r'"\(', generic, re.M):
        line_end = generic.find("\n", m.end())
        line = generic[m.start():line_end if line_end >= 0 else None]
        ops_text = balanced(generic, m.end() - 1)
        n_operands = len(re.findall(r"%[\w$.#-]+", ops_text))
        lhs = line.split(f'"{name}"', 1)[0]
        n_results = 0 if "=" not in lhs else (int(m[3]) if m[3] else len(re.findall(r"%[\w$.-]+", lhs)))
        after = generic[m.end() - 1 + len(ops_text) + 2:]
        if after.startswith("["):  # the successors, before the properties
            after = after[len(balanced(after, 0)) + 2:]
        pdict = balanced(after, after.index("<{") + 1) if after.startswith(" <{") else ""
        keys = {}
        for part in top_split(pdict):
            k, _, v = part.partition(" = ")
            keys[k.strip().strip('"')] = v.strip()

        def groups(gs, total, seg):
            if seg in keys:
                sizes = [int(x) for x in re.findall(r"-?\d+", keys[seg].split(":", 1)[1])]
                return list(zip(gs, sizes))
            var = [g for g in gs if g[1]]
            if len(var) == 1:
                return [(var[0], total - (len(gs) - 1))]
            # several variadic groups and no sizes: MLIR's SameVariadic{Operand,Result}Size, the
            # values the fixed groups leave split evenly
            if var and (total - (len(gs) - len(var))) % len(var) == 0:
                each = (total - (len(gs) - len(var))) // len(var)
                return [(g, each) for g in var]
            return []

        for (k, v), n in groups(operands, n_operands, "operandSegmentSizes"):
            if v:
                got.add((k, "empty" if n == 0 else "not empty"))
        for (k, v), n in groups(results, n_results, "resultSegmentSizes"):
            if v:
                got.add((k, "empty" if n == 0 else "not empty"))
        for k in props:
            got.add((k, "set" if k in keys and keys[k] != "false" else "unset"))
    return got


UNCHECKED = "--mlir-very-unsafe-disable-verifier-on-parsing"


def existing_generics(text):
    """The generic form of each case: an accept case's `generic`, and of a `reject_verify` case's
    input mlir-opt's generic form read without verifying"""
    out = [m[2] for m in re.finditer(r'generic: r(#+)"(.*?)"\1', text, re.S)]
    for m in re.finditer(r'reject_verify \w+ \{\s*input: r(#+)"(.*?)"\1', text, re.S):
        rc, g, _ = run([UNCHECKED, "--mlir-print-op-generic"], m[2])
        if rc == 0:
            out.append(g)
    return out


def candidates(name, files, text):
    for body in doc.examples(text, name):
        yield body
    yield from sorted(up.pieces(files, name, 3000), key=len)


def work(item):
    path, name, d, files = item
    text = path.read_text()
    want = checklist(d, name)
    have = set()
    for g in existing_generics(text):
        have |= ticks(g, name, d)
    missing = want - have
    if not missing:
        return path, name, [], set()
    added = []
    for piece in list(candidates(name, files, text))[:60]:
        if not missing:
            break
        got = up.takes(piece, name)
        if not got:
            continue
        t = ticks(got[1], name, d) & missing
        if t:
            added.append((piece, got[0], got[1]))
            missing -= t
    return path, name, added, missing


def insert(text, cases, base):
    """`text` with `cases` added to the end of its `mlir_cases!`: (input, custom, generic) an
    accept case, ("reject_verify", input, error) a case read and not verified"""
    end = text.rstrip().rfind("}")
    end = text.rfind("}", 0, end)  # the `mlir_cases!` block's own `}` (before `mod cases`'s)
    taken = set(re.findall(r"(?:accept|reject_parse|reject_verify) (\w+) \{", text))
    lines = []
    n = 0
    for case in cases:
        if f"input: {lit(case[1] if case[0] == 'reject_verify' else case[0])}," in text:
            continue  # a case of the same input is there already
        while f"{base}_cover_{n}" in taken:
            n += 1
        name = f"{base}_cover_{n}"
        taken.add(name)
        if case[0] == "reject_verify":
            _, piece, error = case
            lines += [f"        reject_verify {name} {{", f"            input: {lit(piece)},", f"            error: {lit(error)},", "        }"]
        else:
            piece, custom, generic = case
            lines += [f"        accept {name} {{", f"            input: {lit(piece)},", f"            custom: {lit(custom)},", f"            generic: {lit(generic)},", "        }"]
    return text[:end].rstrip(" ") + "\n".join(lines) + "\n    " + text[end:]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dialect", action="append")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--report", action="store_true", help="only list what is missed")
    opts = ap.parse_args()
    texts = {}
    for f in sorted(up.UPSTREAM.rglob("*.mlir")):
        try:
            texts[f] = f.read_text()
        except (UnicodeDecodeError, OSError):
            pass
    todo = []
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if "mlir_cases!" not in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            if opts.dialect and m[1].split(".")[0] not in opts.dialect:
                continue
            d = decl(t, m[1])
            if d and checklist(d):
                files = [] if opts.report else [p for p, s in texts.items() if m[1] in s and up.uses(s, m[1])]
                todo.append((f, m[1], d, files))
    if opts.report:
        total = 0
        for f, name, d, _ in todo:
            have = set()
            for g in existing_generics(f.read_text()):
                have |= ticks(g, name, d)
            miss = checklist(d, name) - have
            if miss:
                total += len(miss)
                print(f"{name}: " + ", ".join(f"{k}: {w}" for k, w in sorted(miss)))
        print(f"{total} items missed")
        return
    with ThreadPoolExecutor(opts.jobs) as pool:
        results = list(pool.map(work, todo))
    added = left = 0
    for path, name, cases, missing in results:
        left += len(missing)
        if cases:
            base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
            base = "op_" + base if base[0].isdigit() else base
            path.write_text(insert(path.read_text(), cases, base))
            added += len(cases)
    print(f"{added} cases added; {left} items still missed")


if __name__ == "__main__":
    main()
