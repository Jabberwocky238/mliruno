#!/usr/bin/env python3
"""SPEC phase 1, "src 直属文件：合并成 4 个": merges mlirformat's top-level source files into the files
of the target layout, by moving whole items (no item's text changes but for the paths that name the
moved items).

    python3 scripts/restructure/merge_src.py <group>...            # rewrite the working tree
    python3 scripts/restructure/merge_src.py --check REV <group>... # regenerate from REV, compare

A group (`GROUPS`) names an output file and the items it takes: every item of some files, the items
named of others. For each output it writes, in the order of its inputs:

- a header (`HEADERS`), then every `use` of the inputs, flattened and sorted, its paths rewritten to
  the new modules; a `use` of an item the output itself now holds is dropped;
- each input's items, under a `// ----` line naming where they came from, renamed as `RENAMES`
  says (a name taken by another input of the same output).

Then every other `.rs` file of the crate (and of its tests) has its `crate::<old>::` /
`mlirformat::<old>::` paths rewritten, `lib.rs` declares the new modules instead of the old ones,
and the inputs that are wholly moved are deleted.

`--check REV` reads every input with `git show REV:<path>` (no worktree, no copy of the repository)
and compares each output byte for byte with the file in the commit that added the group's outputs
(the commit whose message names `merge_src.py <group>`).
"""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rsitems  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CRATE = "crates/mlirformat"
SRC = f"{CRATE}/src"

# group → (output, [(input, items or None for all)])
GROUPS = {
    "parse": (
        "parse.rs",
        [
            ("parser.rs", None),
            ("props.rs", ["int", "elems", "dense", "wrap", "int_attr", "parse", "read", "number", "ahead", "default"]),
        ],
    ),
    "print": (
        "print.rs",
        [
            ("printer.rs", None),
            ("props.rs", ["print"]),
        ],
    ),
}

# input → {old item name: new}: names that collide in the output, or that read wrong there
RENAMES = {
    "props.rs": {
        "int": "prop_int",
        "elems": "prop_elems",
        "dense": "prop_dense",
        "wrap": "prop_wrap",
        "int_attr": "prop_int_attr",
        "parse": "parse_prop",
        "read": "read_prop",
        "number": "prop_number",
        "ahead": "prop_ahead",
        "default": "prop_default",
        "print": "print_prop",
    },
}

HEADERS = {
    "parse.rs": (
        "//! Reading MLIR text: the [`Parser`], the generic and custom forms of ops, attributes and types, and\n"
        "//! the properties of ODS in an op's custom form (`parse_prop`, `prop_ahead`, `prop_default`: each by\n"
        "//! the `parser` of its kind, held as the attribute its `convertToAttribute` makes).\n"
        "//!\n"
        "//! A property's kind is a spec (`#[attr(prop = \"..\")]`):\n"
        "//!\n"
        "//! | spec | property | custom form | attribute |\n"
        "//! |------|----------|-------------|-----------|\n"
        "//! | `i8`..`i64`, `u8`..`u64` | `IntProp` | `-1`, `255` | `-1 : i8` (`i64` untyped) |\n"
        "//! | `bool` | `BoolProp` | `true` | `true` |\n"
        "//! | `unit` | `UnitProp` | `unit`, `unit_absent` | `unit`, `false` |\n"
        "//! | `str` | `StringProp` | `\"a\"` | `\"a\"` |\n"
        "//! | `[s]` | `ArrayProp<s>` | `[x, y]` | `[x, y]` |\n"
        "//! | `dense<iN>` | `IntArrayProp` | `[1, 2]` | `array<iN: 1, 2>` |\n"
        "//! | `?s` | `OptionalProp<s>` | `none`, `x` | `[]`, `[x]` |\n"
        "//! | `?!s` | `OptionalProp<s, 0>` | `none`, `some<x>` | `[]`, `[x]` |\n\n"
    ),
    "print.rs": (
        "//! Writing MLIR text: the [`Printer`], the generic and custom forms of ops, attributes and types, and\n"
        "//! the properties of ODS in an op's custom form (`print_prop`, the `printer` of each kind; the specs\n"
        "//! are in [`crate::parse`]).\n\n"
    ),
}

# Items of a partly moved input that another output uses: `use` lines it needs
EXTRA_USES = {
    "print.rs": ["use crate::parse::{prop_dense, prop_elems, prop_int};"],
}

# Private fns of an input that become `pub(crate)` because another output uses them (new names)
CRATE_VISIBLE = {
    "parse.rs": ["prop_dense", "prop_elems", "prop_int"],
}

# Traits an output uses by their methods only, so their names need not appear in its code; any
# other private `use` whose name the merged code never mentions is dropped
TRAIT_USES = {
    "parse.rs": ["ToString", "IntoStatic"],
    "print.rs": ["Write", "ToString", "IntoStatic"],
}


def module_of(path: str) -> str:
    """`parser.rs` → `parser`, `verifier/builtin.rs` → `verifier::builtin`"""
    p = path[:-3]
    if p.endswith("/mod"):
        p = p[:-4]
    return p.replace("/", "::")


def path_map(groups: list[str]) -> list[tuple[str, str]]:
    """(old module path, new module path) for every input of the groups, longest first"""
    pairs = []
    for g in groups:
        out, ins = GROUPS[g]
        for name, _ in ins:
            pairs.append((module_of(name), module_of(out)))
    return sorted(set(pairs), key=lambda p: -len(p[0]))


def renamed_paths(groups: list[str]) -> list[tuple[str, str]]:
    """(`old::item`, `new::renamed`) for the renamed items"""
    out = []
    for g in groups:
        target, ins = GROUPS[g]
        for name, picks in ins:
            for old, new in RENAMES.get(name, {}).items():
                if picks is None or old in picks:
                    out.append((f"{module_of(name)}::{old}", f"{module_of(target)}::{new}"))
    return out


def rewrite_paths(text: str, groups: list[str]) -> str:
    for old, new in renamed_paths(groups):
        text = re.sub(rf"\b(crate|mlirformat)::{re.escape(old)}\b", rf"\1::{new}", text)
    for old, new in path_map(groups):
        text = re.sub(rf"\b(crate|mlirformat)::{re.escape(old)}::", rf"\1::{new}::", text)
        text = re.sub(rf"\b(crate|mlirformat)::{re.escape(old)}\b(?!::)", rf"\1::{new}", text)
    return text


def rename_items(text: str, renames: dict[str, str]) -> str:
    """`text` with each old name, where it is a whole word not after `.` or `::`, the new one"""
    for old, new in renames.items():
        text = re.sub(rf"(?<![\w.:]){re.escape(old)}\b(?=\s*[(<:!]|\s*$|\s*[,;)\]])", new, text)
    return text


def merge(group: str, read, groups: list[str]) -> str:
    out, ins = GROUPS[group]
    here = module_of(out)
    uses: list[tuple[str, str, str | None]] = []
    bodies: list[str] = []
    defined: set[str] = set()
    for name, picks in ins:
        _, items = rsitems.items(read(f"{SRC}/{name}"))
        picked = []
        for it in items:
            if it.kind == "use":
                uses.extend(rsitems.use_paths(it.body))
            elif it.kind == "trailer":
                continue
            elif picks is None or it.name in picks:
                picked.append(it.text)
                if it.name and it.kind != "macro":
                    defined.add(RENAMES.get(name, {}).get(it.name, it.name))
        if picks is not None:
            found = {it.name for it in items}
            missing = [p for p in picks if p not in found]
            assert not missing, f"{name}: no item {missing}"
        text = "".join(picked).strip("\n") + "\n"
        text = rename_items(text, RENAMES.get(name, {}))
        bodies.append(f"\n// ---- from {module_of(name)} ----\n\n" + rewrite_paths(text, groups))
    lines = set()
    bound: dict[tuple[str, str], str] = {}
    for vis, path, alias in sorted(set((v, rewrite_paths(p, groups), a) for v, p, a in uses)):
        if re.match(rf"(crate|mlirformat)::{re.escape(here)}::", path) and not vis:
            continue
        if path in (f"crate::{here}", f"mlirformat::{here}"):
            continue
        name = rsitems.bound_name(path, alias)
        if name in defined and not vis:
            continue
        code = "".join(bodies)
        if name is not None and not vis and name not in TRAIT_USES[out] and not re.search(rf"\b{re.escape(name)}\b", code):
            continue
        if name is not None:
            # one item may come in by two paths (`crate::Str`, `crate::common::Str`): the first
            if (vis, name) in bound:
                continue
            bound[(vis, name)] = path
        lines.add(rsitems.use_text(vis, path, alias).rstrip("\n"))
    lines.update(EXTRA_USES.get(out, []))
    head = HEADERS[out] + "\n".join(sorted(lines)) + "\n"
    code = "".join(bodies)
    for f in CRATE_VISIBLE.get(out, []):
        code, n = re.subn(rf"(?m)^fn {f}\b", f"pub(crate) fn {f}", code)
        assert n == 1, f"{out}: fn {f}"
    return head + code


def wholly_moved(groups: list[str], read=None) -> list[str]:
    """The inputs every item of which goes to some output: they are deleted"""
    picks: dict[str, set | None] = {}
    for g in groups:
        for name, p in GROUPS[g][1]:
            if p is None or picks.get(name, set()) is None:
                picks[name] = None
            else:
                picks.setdefault(name, set()).update(p)
    out = []
    for name, p in sorted(picks.items()):
        if p is None:
            out.append(name)
        elif read is not None:
            _, items = rsitems.items(read(f"{SRC}/{name}"))
            if all(it.name in p for it in items if it.kind not in ("use", "trailer")):
                out.append(name)
    return out


def lib_rs(text: str, groups: list[str], read) -> str:
    gone = {module_of(n) for n in wholly_moved(groups, read)}
    new = {module_of(GROUPS[g][0]) for g in groups}
    lines = []
    for line in text.split("\n"):
        m = re.match(r"(pub )?mod (\w+);$", line)
        if m and m.group(2) in gone:
            continue
        lines.append(line)
    text = "\n".join(lines)
    # the new modules, after the last `mod` line
    last = max(i for i, l in enumerate(text.split("\n")) if re.match(r"(pub )?mod \w+;$", l))
    ls = text.split("\n")
    present = {re.match(r"(?:pub )?mod (\w+);$", l).group(1) for l in ls if re.match(r"(pub )?mod \w+;$", l)}
    for m in sorted(new - present):
        ls.insert(last + 1, f"mod {m};")
    text = "\n".join(ls)
    return re.sub(r"^pub use (\w+)::", lambda mm: "pub use " + rewrite_paths(f"crate::{mm.group(1)}", groups)[len("crate::"):] + "::", text, flags=re.M)


def all_rs(lister) -> list[str]:
    return [p for p in lister() if p.endswith(".rs")]


def run(read, lister, groups: list[str]) -> dict[str, str | None]:
    out: dict[str, str | None] = {}
    for g in groups:
        out[f"{SRC}/{GROUPS[g][0]}"] = merge(g, read, groups)
    moved = wholly_moved(groups, read)
    for name in moved:
        out[f"{SRC}/{name}"] = None
    # props.rs is split between parse.rs and print.rs: deleted once all its items are taken
    for path in all_rs(lister):
        if path in out or path == f"{SRC}/lib.rs":
            continue
        text = read(path)
        new = rewrite_paths(text, groups)
        if new != text:
            out[path] = new
    out[f"{SRC}/lib.rs"] = rewrite_paths(lib_rs(read(f"{SRC}/lib.rs"), groups, read), groups)
    return out


def git_files(rev: str | None) -> list[str]:
    dirs = [CRATE, "crates/mlirbytecode", "crates/mlirpass", "crates/mlirllvm", "crates/mlirtarget", "tests", "src"]
    args = ["git", "ls-tree", "-r", "--name-only", rev, "--"] if rev else ["git", "ls-files", "--"]
    return subprocess.run(args + dirs, cwd=ROOT, capture_output=True, text=True, check=True).stdout.split()


def main():
    args = sys.argv[1:]
    if args and args[0] == "--check":
        rev, groups = args[1], args[2:]

        def show(path: str) -> str:
            return subprocess.run(["git", "show", f"{rev}:{path}"], cwd=ROOT, capture_output=True, text=True, check=True).stdout

        out = run(show, lambda: git_files(rev), groups)
        pattern = "merge_src.py " + " ".join(groups)
        moved = subprocess.run(["git", "log", "--format=%H", "-1", "--fixed-strings", f"--grep={pattern}"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
        assert moved, f"no commit names `{pattern}`"
        bad = 0
        for path, text in sorted(out.items()):
            there = subprocess.run(["git", "show", f"{moved}:{path}"], cwd=ROOT, capture_output=True, text=True)
            if text is None:
                if there.returncode == 0:
                    print(f"differs: {path} should be gone")
                    bad += 1
            elif there.returncode != 0 or there.stdout != text:
                print(f"differs: {path}")
                bad += 1
        print(f"merge_src --check {rev} {' '.join(groups)}: {len(out)} files, {bad} differ")
        sys.exit(1 if bad else 0)
    groups = args
    out = run(lambda p: (ROOT / p).read_text(), lambda: git_files(None), groups)
    for path, text in out.items():
        if text is None:
            subprocess.run(["git", "rm", "-q", path], cwd=ROOT, check=True)
        else:
            (ROOT / path).write_text(text)
    print(f"merge_src {' '.join(groups)}: {len(out)} files")


if __name__ == "__main__":
    main()
