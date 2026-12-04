#!/usr/bin/env python3
"""The intrinsics of mlirllvm (src/intrinsics/) and their reference.

  intrinsics.py list   the intrinsics the legalizer handled before src/intrinsics/ (the match in
                       src/codegen/legal/lower.rs's `intrinsic()` and its `hw_math` / `libm`
                       tables), each expanded to LLVM 23.1.5's intrinsics, into
                       scripts/intrinsics.list: the migration's list (run once, at the migration)
  intrinsics.py ref    the signature and properties of every intrinsic in scripts/intrinsics.list
                       and of every one src/intrinsics/ defines, as `llvm-tblgen --dump-json` reads
                       them from llvm/include/llvm/IR/Intrinsics.td, into tests/fixtures/intrinsics.txt
                       (never edited by hand)

LLVM_SRC is the llvm-project checkout (default ~/llvm-project), LLVM_TBLGEN its llvm-tblgen
(default $LLVM_SRC/build-mlir/bin/llvm-tblgen).
"""

import json
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
CRATE = os.path.dirname(HERE)
LIST = os.path.join(HERE, "intrinsics.list")
REF = os.path.join(CRATE, "tests", "fixtures", "intrinsics.txt")
LLVM_SRC = os.environ.get("LLVM_SRC", os.path.expanduser("~/llvm-project"))
TBLGEN = os.environ.get("LLVM_TBLGEN", os.path.join(LLVM_SRC, "build-mlir", "bin", "llvm-tblgen"))


def records():
    """Intrinsics.td as llvm-tblgen dumps it."""
    with tempfile.NamedTemporaryFile(suffix=".json") as out:
        subprocess.run([TBLGEN, "--dump-json", "-I", os.path.join(LLVM_SRC, "llvm", "include"),
                        os.path.join(LLVM_SRC, "llvm", "include", "llvm", "IR", "Intrinsics.td"), "-o", out.name], check=True)
        return json.load(open(out.name))


def intrinsics(d):
    """llvm name -> record name, of every intrinsic."""
    out = {}
    for n in d["!instanceof"]["Intrinsic"]:
        r = d[n]
        out[r["LLVMName"] or "llvm." + n[len("int_"):].replace("_", ".")] = n
    return out


def lower_rs():
    return open(os.path.join(CRATE, "src", "codegen", "legal", "lower.rs")).read()


def fn_body(src, header):
    """The text of the function that starts with `header`, to its closing brace."""
    i = src.index(header)
    j = src.index("{", i)
    depth = 0
    for k in range(j, len(src)):
        if src[k] == "{":
            depth += 1
        elif src[k] == "}":
            depth -= 1
            if depth == 0:
                return src[j:k]
    raise SystemExit("unbalanced " + header)


def arms(body):
    """(heads, guard) of each arm of the `match head` of `intrinsic()`: the string patterns and
    the guard's `base.starts_with("..")` / `base.contains("..")`."""
    m = body.index("match head {")
    out = []
    for line in body[m:].splitlines():
        line = line.strip()
        p = re.match(r'^((?:"[^"]+"\s*\|?\s*)+)(?:if (.*?))?=>', line)
        if not p:
            continue
        heads = re.findall(r'"([^"]+)"', p.group(1))
        guard = None
        if p.group(2):
            guard = re.findall(r'base\.(starts_with|contains)\("([^"]+)"\)', p.group(2)) or None
        out.append((heads, guard))
    return out


def table_keys(src, header):
    """The string patterns of the `match head` in the function `header` (`hw_math`, `libm`)."""
    lines = re.findall(r'^\s*((?:"[^"]+"\s*\|?\s*)+)=>', fn_body(src, header), re.M)
    return sorted({h for line in lines for h in re.findall(r'"([^"]+)"', line)})


def selects(name, heads, guard, target):
    """Whether the arm of `heads` and `guard` takes the intrinsic `name`."""
    base = name[len("llvm."):]
    if base.split(".")[0] not in heads:
        return False
    if guard is None:
        return not target
    return any(base.startswith(s) if kind == "starts_with" else s in base for kind, s in guard)


def do_list():
    d = records()
    names = intrinsics(d)
    src = lower_rs()
    body = fn_body(src, "fn intrinsic(&mut self")
    chosen = set()
    for heads, guard in arms(body):
        for n, rec in names.items():
            if selects(n, heads, guard, d[rec]["TargetPrefix"] != ""):
                chosen.add(n)
    for h in table_keys(src, "fn hw_math(head") + table_keys(src, "fn libm(head"):
        if "llvm." + h in names:
            chosen.add("llvm." + h)
    with open(LIST, "w") as f:
        f.write("# The intrinsics src/codegen/legal/lower.rs handled before src/intrinsics/ (scripts/intrinsics.py list).\n")
        for n in sorted(chosen):
            f.write(n + "\n")
    print(f"{len(chosen)} intrinsics -> {LIST}")


def render_type(d, t):
    """A type of a signature: a named one's def, `Class<field=value...>` of an anonymous one."""
    name = t["def"]
    if not name.startswith("anonymous_"):
        return name
    r = d[name]
    cls = r["!superclasses"][-1]
    fields = []
    if cls == "LLVMScalarOrSameVectorWidth":
        # the element type is only in the encoded signature: IIT_SAME_VEC_WIDTH_ARG, the index, the
        # element's IIT code
        ints = {1: "llvm_i1_ty", 2: "llvm_i8_ty", 3: "llvm_i16_ty", 4: "llvm_i32_ty", 5: "llvm_i64_ty"}
        sig = r["Sig"]
        if sig[0] != 28 or len(sig) != 3 or sig[2] not in ints:
            raise SystemExit(f"{name}: an LLVMScalarOrSameVectorWidth this script does not decode: {sig}")
        fields.append("ElTy=" + ints[sig[2]])
    for k in sorted(r):
        if k.startswith("!") or k in ("IIT_Vecs", "IITs", "VT", "Sig", "TypeSig", "isAny", "ArgCode", "isOverloaded"):
            continue
        v = r[k]
        if isinstance(v, dict) and "def" in v:
            v = render_type(d, v)
        elif isinstance(v, list):
            v = "[" + ",".join(render_type(d, x) if isinstance(x, dict) and "def" in x else str(x) for x in v) + "]"
        fields.append(f"{k}={v}")
    return f"{cls}<{','.join(fields)}>"


def render_prop(d, p):
    """A property: `IntrNoMem`, `NoCapture<ArgNo=1>`."""
    name = p["def"]
    if not name.startswith("anonymous_"):
        return name
    r = d[name]
    cls = r["!superclasses"][-1]
    fields = []
    for k in sorted(r):
        if k.startswith("!") or k == "IsDefault":
            continue
        v = r[k]
        if isinstance(v, dict) and "def" in v:
            v = v["def"] if not v["def"].startswith("anonymous_") else render_prop(d, v)
        fields.append(f"{k}={v}")
    return f"{cls}<{','.join(fields)}>"


def defined():
    """The intrinsics src/intrinsics/ defines: each `fn name` returning a literal `"llvm.*"`."""
    out = set()
    root = os.path.join(CRATE, "src", "intrinsics")
    for dirpath, _, files in os.walk(root):
        for f in files:
            if f.endswith(".rs"):
                # a test's own intrinsics (a plugin's, in a `#[cfg(test)]` module) are not the crate's
                src = open(os.path.join(dirpath, f)).read().split("#[cfg(test)]")[0]
                out.update(re.findall(r'fn name\(&self\) -> &str \{\s*"(llvm\.[^"]+)"', src))
    return out


def do_ref():
    d = records()
    names = intrinsics(d)
    want = {l.strip() for l in open(LIST) if l.strip() and not l.startswith("#")} | defined()
    os.makedirs(os.path.dirname(REF), exist_ok=True)
    with open(REF, "w") as f:
        f.write("# llvm-tblgen --dump-json llvm/include/llvm/IR/Intrinsics.td (LLVM 23.1.5), by scripts/intrinsics.py ref: do not edit.\n")
        for n in sorted(want):
            if n not in names:
                raise SystemExit(f"{n} is not an intrinsic of Intrinsics.td")
            r = d[names[n]]
            f.write(n + "\n")
            f.write("  ret: " + " ".join(render_type(d, t) for t in r["RetTypes"]) + "\n")
            f.write("  params: " + " ".join(render_type(d, t) for t in r["ParamTypes"]) + "\n")
            props = [render_prop(d, p) for p in r["IntrProperties"]]
            if r["DisableDefaultAttributes"] == 0:
                props.append("DefaultAttrs")
            f.write("  props: " + " ".join(props) + "\n")
            f.write("  target: " + r["TargetPrefix"] + "\n")
    print(f"{len(want)} intrinsics -> {REF}")


if __name__ == "__main__":
    {"list": do_list, "ref": do_ref}[sys.argv[1] if len(sys.argv) > 1 else "list"]()
