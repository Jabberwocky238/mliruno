#!/usr/bin/env python3
"""从 LLVM 生成的 AArch64GenSystemOperands.inc 抽出系统寄存器表，写成 crates/mlirformat/src/dialects/aarch64/sysreg_table.rs。

用法：gen_sysregs.py [AArch64GenSystemOperands.inc 路径]
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
INC = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/llvm-project/build/lib/Target/AArch64/AArch64GenSystemOperands.inc")
OUT = os.path.join(ROOT, "crates/mlirformat/src/dialects/aarch64/sysreg_table.rs")

text = open(INC).read()
body = text[text.index("constexpr SysReg SysRegsList[] = {"):]
body = body[: body.index("};")]
rows = []
for m in re.finditer(r'\{\s*\d+\s*/\*\s*"(\w+)"\s*\*/,\s*0x([0-9A-Fa-f]+),\s*(true|false),\s*(true|false),\s*\{([^}]*)\}\s*\}', body):
    name, enc, r, w, feats = m.groups()
    enc = int(enc, 16)
    flags = (1 if r == "true" else 0) | (2 if w == "true" else 0) | (4 if feats.strip() else 0)
    rows.append((name, enc, flags))
by_name = sorted(range(len(rows)), key=lambda i: rows[i][0].upper())
names = [rows[i][0].upper() for i in by_name]
assert len(set(names)) == len(names)

with open(OUT, "w") as f:
    f.write("//! 系统寄存器表（由 scripts/aarch64/gen_sysregs.py 从 LLVM 的 AArch64GenSystemOperands.inc 生成，勿手改）。\n")
    f.write("//!\n//! [`SYSREGS`] 按编号排列（同编号的保持 LLVM 的先后，打印取第一个合用的）；[`BY_NAME`] 是按大写名字排好的下标，供二分查找（名字不分大小写）。\n\n")
    f.write("/// 可读（`mrs`）\npub(super) const READ: u8 = 1;\n/// 可写（`msr`）\npub(super) const WRITE: u8 = 2;\n/// 要扩展特性才有\npub(super) const FEATURE: u8 = 4;\n\n")
    f.write(f"/// （名字，16 位编号 op0:op1:CRn:CRm:op2，标志）\npub(super) const SYSREGS: [(&str, u16, u8); {len(rows)}] = [\n")
    for n, e, fl in rows:
        f.write(f'    ("{n}", 0x{e:04X}, {fl}),\n')
    f.write("];\n\n")
    f.write(f"/// [`SYSREGS`] 的下标，按大写名字排序\npub(super) const BY_NAME: [u16; {len(rows)}] = [\n")
    for i in range(0, len(by_name), 16):
        f.write("    " + ", ".join(str(x) for x in by_name[i:i + 16]) + ",\n")
    f.write("];\n")
print(len(rows), "regs ->", OUT)
