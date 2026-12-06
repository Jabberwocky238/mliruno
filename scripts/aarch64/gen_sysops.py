#!/usr/bin/env python3
"""从 LLVM 生成的 AArch64GenSystemOperands.inc 抽出 SYS / SYSL / SYSP 的别名表（at、dc、ic、tlbi、plbi、gic、gsb、gicr、tlbip），
写成 crates/mlirformat/src/dialects/aarch64/sysop_table.rs。

用法：gen_sysops.py [AArch64GenSystemOperands.inc 路径]
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
INC = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/llvm-project/build/lib/Target/AArch64/AArch64GenSystemOperands.inc")
OUT = os.path.join(ROOT, "crates/mlirformat/src/dialects/aarch64/sysop_table.rs")
text = open(INC).read()

# （表在 .inc 里的名字，Rust 常量名，助记符，寄存器用法怎么取）
TABLES = [
    ("ATsList", "AT", "at", "required"),
    ("DCsList", "DC", "dc", "required"),
    ("ICsList", "IC", "ic", "bool"),
    ("TLBITable", "TLBI", "tlbi", "reguse"),
    ("PLBITable", "PLBI", "plbi", "reguse"),
    ("GICTable", "GIC", "gic", "bool"),
    ("GSBTable", "GSB", "gsb", "none"),
    ("GICRTable", "GICR", "gicr", "required"),
    ("TLBIPTable", "TLBIP", "tlbip", "reguse"),
]
REG = {"none": 0, "optional": 1, "required": 2}


def rows(table, how):
    start = re.search(rf"constexpr \w+ {table}\[\] = {{\n", text)
    body = text[start.end():]
    body = body[: body.index("\n };") if "\n };" in body else body.index("\n};")]
    out = []
    for l in body.splitlines():
        m = re.match(r'\s*\{\s*\d+\s*/\*\s*"([^"]+)"\s*\*/,\s*0x([0-9A-Fa-f]+),?(.*)\}\s*,\s*//', l)
        if not m:
            continue
        name, enc, rest = m.group(1).lower(), int(m.group(2), 16), m.group(3)
        if how == "bool":
            reg = REG["required"] if re.match(r"\s*true", rest) else REG["none"]
        elif how == "reguse":
            r = re.match(r"\s*REG_(\w+)", rest).group(1).lower()
            reg = REG[r]
        else:
            reg = REG[how]
        out.append((name, enc, reg))
    assert out, table
    return out


with open(OUT, "w") as f:
    f.write("//! SYS / SYSL / SYSP 的别名表（由 scripts/aarch64/gen_sysops.py 从 LLVM 的 AArch64GenSystemOperands.inc 生成，勿手改）。\n//!\n")
    f.write("//! 每项（名字，14 位编号 op1:CRn:CRm:op2，寄存器用法）；寄存器用法：[`REG_NONE`] 不带、[`REG_OPTIONAL`] 可带、[`REG_REQUIRED`] 必带。\n\n")
    f.write("/// 不带寄存器\npub(super) const REG_NONE: u8 = 0;\n/// 可带寄存器（缺省 xzr）\npub(super) const REG_OPTIONAL: u8 = 1;\n/// 必带寄存器\npub(super) const REG_REQUIRED: u8 = 2;\n")
    for table, const, mnem, how in TABLES:
        rs = rows(table, how)
        f.write(f"\n/// `{mnem}` 的操作\npub(super) const {const}: [(&str, u16, u8); {len(rs)}] = [\n")
        for n, e, r in rs:
            f.write(f'    ("{n}", 0x{e:04X}, {r}),\n')
        f.write("];\n")
print("->", OUT)
