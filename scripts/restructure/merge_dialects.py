#!/usr/bin/env python3
"""SPEC phase 1: one file per dialect. `<d>.gen.rs`, `<d>_ops.rs`, `<d>_types.rs` (and
`llvm_more_ops.rs`, the `include!`d `linalg_named.gen.rs`) become `src/dialects/<d>.rs`, one
module `<d>`; paths naming the old modules (`scf_ops`, `scf_hand`, `emitc_types`, ..) name
`<d>` crate-wide.

    python3 scripts/restructure/merge_dialects.py [--dry-run]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirformat/src"
D = SRC / "dialects"
EXTRA = {"llvm_more_ops": "llvm"}


def groups():
    """dialect -> [files, in order], and old module name -> dialect"""
    out, renames = {}, {}
    for f in sorted(D.glob("*.rs")):
        stem = f.name[:-3]
        if stem in ("mod", "hand"):
            continue
        if stem.endswith(".gen"):
            d = stem[:-4]
            if d == "linalg_named":
                continue
            out.setdefault(d, []).insert(0, f)
            continue
        m = re.fullmatch(r"(\w+?)_(ops|types)", stem)
        d = EXTRA.get(stem) or (m[1] if m else stem)
        out.setdefault(d, []).append(f)
        if d != stem:
            renames[stem] = d
    return out, renames


def split_head(text):
    """(inner doc lines, use statements, rest) of a file"""
    lines = text.split("\n")
    doc, i = [], 0
    while i < len(lines) and (lines[i].startswith("//!") or (doc and lines[i].strip() == "" and i + 1 < len(lines) and lines[i + 1].startswith("//!"))):
        doc.append(lines[i])
        i += 1
    rest = "\n".join(lines[i:])
    uses = []
    while True:
        r = rest.lstrip("\n")
        m = re.match(r"(#\[[^\]]*\]\s*)*(pub(\([^)]*\))?\s+)?use\s[^;]*;\s*\n", r, re.S)
        if not m:
            break
        uses.append(m[0].strip())
        rest = r[m.end():]
    return doc, uses, rest


def top_items(text):
    return set(re.findall(r"(?m)^pub(?:\([^)]*\))? (?:struct|enum|fn|trait|type|const|mod|static) (\w+)", text)) | set(re.findall(r"(?m)^(?:struct|enum|fn|trait|type|const|mod) (\w+)", text))


def main():
    dry = "--dry-run" in sys.argv
    gs, renames = groups()
    clashes = []
    merged = {}
    for d, files in gs.items():
        if len(files) == 1 and files[0].name == f"{d}.rs":
            continue
        docs, uses, bodies, seen = [], [], [], {}
        for k, f in enumerate(files):
            text = f.read_text()
            text = re.sub(r'(?m)^([ \t]*)include!\("([^"]+)"\);[ \t]*$', lambda m: (D / m[2]).read_text(), text)
            doc, u, rest = split_head(text)
            docs += doc if k == 0 else [l.replace("//!", "//", 1) for l in doc]
            for x in u:
                own = re.search(r"\b(?:super|crate::dialects)::(\w+)", x)
                if own and (own[1] == d or renames.get(own[1]) == d):
                    continue
                if x not in uses:
                    uses.append(x)
            # a one-line const the files before already have, the same, once
            prior = "\n".join(b for _, b in bodies)
            rest = "\n".join(l for l in rest.split("\n") if not (re.match(r"(pub )?const \w+", l) and l.rstrip().endswith(";") and l in prior.split("\n")))
            for name in top_items(rest):
                if name in seen:
                    clashes.append((d, name, seen[name], f.name))
                seen[name] = f.name
            bodies.append((f.name, rest.strip("\n")))
        parts = ["\n".join(docs).strip("\n")] if docs else []
        parts.append("\n".join(uses))
        for name, body in bodies:
            parts.append(f"// ---- from {name} ----\n\n{body}")
        merged[d] = (files, "\n\n".join(p for p in parts if p) + "\n")
    if clashes:
        print("top-level names defined in two merged files:")
        for c in clashes:
            print("   ", *c)
    print(f"{len(merged)} dialects merged; old modules renamed: {sorted(renames)}")
    if dry:
        return
    for d, (files, text) in merged.items():
        for f in files:
            f.unlink()
        (D / f"{d}.rs").write_text(text)
    for f in (D / "linalg_named.gen.rs",):
        if f.exists():
            f.unlink()
    # mod.rs: one `pub mod <d>;` per dialect
    mod = (D / "mod.rs").read_text()
    mod = re.sub(r'#\[path = "[^"]+"\]\n', "", mod)
    mod = re.sub(r"(?m)^pub mod (\w+);\n", lambda m: "" if m[1] in renames else m[0], mod)
    (D / "mod.rs").write_text(mod)
    # paths crate-wide: old module names, and the `x_ops as x_hand` aliases
    aliases = {}
    lib = (SRC / "mliropt.rs").read_text()
    for old, new in re.findall(r"\b(\w+_ops) as (\w+_hand)\b", lib):
        aliases[new] = renames.get(old, old)
    for f in SRC.rglob("*.rs"):
        t = f.read_text()
        u = re.sub(r"\b(\w+_ops) as \w+_hand\b", lambda m: renames.get(m[1], m[1]), t)
        for old, new in {**renames, **aliases}.items():
            u = re.sub(r"\b" + old + r"\b(?=::)", new, u)
            u = re.sub(r"(\{|,\s*)" + old + r"(?=\s*[,}])", lambda m: m[1] + new, u)
        if u != t:
            f.write_text(u)


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
