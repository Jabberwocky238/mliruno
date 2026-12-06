#!/usr/bin/env python3
"""把旧 mliruno 的一个方言目录搬成新 #[mlir::op] 写法。

用法：scripts/port/port_dialect.py <旧方言目录> <新方言目录> [--skip a.rs,b.rs]

每个 op 文件：
- `#[mlir::op(..)]` 只保留 name、format、results(..)、traits(..)（只留不带参数的名字）、default_dialect、asm_name、asm_names；
  去掉 effects / ods / types / matches / kinds / interfaces / verifier / segments（verify 与接口不在 mlirformat）。
  旧的 `custom`（手写 Parse/Print）保留为注释 TODO，由人手补 IRParse/IRPrint。
- 结构体去掉生命周期：`Type<'a>` → `Type<'static>`，`Attribute<'a>` → `Attribute<'static>`。
- 去掉对旧接口的手写 impl（CastOpInterface、Print、Parse、VerifyOp ..）与 `#[cfg(test)] mod tests`（旧 mlir_cases!）。
不处理 mod.rs 与 `_*.rs`（方言级定义），由人手写。
"""
import re
import sys
from pathlib import Path

KEEP = {"format", "results", "traits", "default_dialect", "asm_name", "asm_names"}


def matching(s, i, open_c="(", close_c=")"):
    """s[i] 是 open_c：返回与之配对的 close_c 的下标（跳过字符串）"""
    depth, j = 0, i
    while j < len(s):
        c = s[j]
        if c == '"':
            j += 1
            while s[j] != '"':
                j += 2 if s[j] == "\\" else 1
        elif c == open_c:
            depth += 1
        elif c == close_c:
            depth -= 1
            if depth == 0:
                return j
        j += 1
    raise ValueError("unbalanced")


def top_split(s):
    """按同层逗号切分（跳过字符串、括号）"""
    out, depth, cur, j = [], 0, "", 0
    while j < len(s):
        c = s[j]
        if c == '"':
            k = j + 1
            while s[k] != '"':
                k += 2 if s[k] == "\\" else 1
            cur += s[j:k + 1]
            j = k + 1
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        if c == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
        j += 1
    if cur.strip():
        out.append(cur.strip())
    return out


def port_args(args):
    parts = top_split(args)
    kept, custom = [parts[0]], False
    for p in parts[1:]:
        key = re.match(r"[a-z_]+", p).group(0)
        if key == "custom":
            custom = True
            continue
        if key not in KEEP:
            continue
        if key == "traits":
            inner = p[p.index("(") + 1:p.rindex(")")]
            names = [t.strip() for t in top_split(inner) if re.fullmatch(r"[A-Za-z0-9_]+", t.strip())]
            p = "traits(" + ", ".join(names) + ")"
        kept.append(p)
    return kept, custom


def port_struct(body):
    body = re.sub(r"pub struct (\w+)<'a>", r"pub struct \1", body)
    body = body.replace("Type<'a>", "Type<'static>").replace("Attribute<'a>", "Attribute<'static>").replace("NamedAttr<'a>", "NamedAttr<'static>")
    return body


def port_file(src):
    i = src.index("#[mlir::op(")
    j = matching(src, i + len("#[mlir::op"))
    args = src[i + len("#[mlir::op("):j]
    kept, custom = port_args(args)
    k = src.index("pub struct", j)
    end = matching(src, src.index("{", k), "{", "}")
    struct = port_struct(src[k:end + 1])
    head = "use super::*;\n\n"
    if custom:
        head += "// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint\n"
    attr = "#[mlir::op(\n    " + ",\n    ".join(kept) + "\n)]\n"
    return head + attr + struct + "\n", custom


def main():
    old, new = Path(sys.argv[1]), Path(sys.argv[2])
    skip = set()
    if "--skip" in sys.argv:
        skip = set(sys.argv[sys.argv.index("--skip") + 1].split(","))
    new.mkdir(parents=True, exist_ok=True)
    customs = []
    for f in sorted(old.glob("*.rs")):
        if f.name == "mod.rs" or f.name.startswith("_") or f.name in skip:
            continue
        text, custom = port_file(f.read_text())
        (new / f.name).write_text(text)
        if custom:
            customs.append(f.name)
    print("ported", len(list(new.glob("*.rs"))), "files; custom (hand-written IR):", ", ".join(customs) or "none")


main()
