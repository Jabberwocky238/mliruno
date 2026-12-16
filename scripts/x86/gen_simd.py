#!/usr/bin/env python3
"""按 LLVM 的 X86 指令表生成 x86 方言的向量机器 op（crates/mlirformat/src/dialects/x86/simd/）。

数据：`llvm-tblgen --dump-json` 读 llvm/lib/Target/X86/X86.td 的全部 X86Inst 记录（编码字段、操作数表、Intel 汇编串）。
每条记录换成 SDM 写法的一行：Opcode 列（`EVEX.512.0F.W0 58 /r`）与 Instruction 列（`vaddps zmm1 {k1}{z}, zmm2, zmm3 {er}`）；
同一编码只差掩码 / 舍入 / 广播的几条记录合成一行。一个 op = 一个助记符 + 一种操作数形式（`r` 寄存器、`m` 内存、`i` 立即数），
比如 `x86.vaddps_rrr`、`x86.vaddps_rrm`；不同宽度、VEX / EVEX 是同一 op 的不同行。

隐式读写的寄存器（条件标志、al..rbx 四组通用寄存器、xmm0）记在 op 的 `FLAGS` 与字段里；汇编里写死的操作数（`cl`、`xmm0`、`1`）
是 Op/En 的 `F`（Instruction 列写 `<cl>`）。隐式寄存器随位宽不同时按位宽拆成不同 op（`mul_r8`、`mul_r32`）。
MMX 寄存器是 `!x86.mm<n>`（Instruction 列写 `mm1`）。
暂不生成：栈指针等别的隐式操作数、VSIB、无 ModRM 的、AMX、32 位模式专用的。

用法：scripts/x86/gen_simd.py [--json x86.json] [--only 助记符,...]
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LLVM = os.path.expanduser("~/llvm-project")
OUT = os.path.join(ROOT, "crates/mlirformat/src/dialects/x86/simd")
X86 = os.path.join(ROOT, "crates/mlirformat/src/dialects/x86")

VREG = {"VR128": 0, "VR128X": 0, "FR32": 0, "FR64": 0, "FR16X": 0, "FR32X": 0, "FR64X": 0, "FR16": 0, "VR256": 1, "VR256X": 1, "VR512": 2}
# `GR32orGR64`（pextrw 等的目的）：编码不看 W，按 32 位写
GREG = {"GR8": 8, "GR16": 16, "GR32": 32, "GR64": 64, "GR32orGR64": 32, "GR16orGR32orGR64": 16}
MEM = {
    "i8mem": 1, "i16mem": 2, "i32mem": 4, "i64mem": 8, "i128mem": 16, "i256mem": 32, "i512mem": 64,
    "f16mem": 2, "f32mem": 4, "f64mem": 8, "f80mem": 10, "f128mem": 16, "f256mem": 32, "f512mem": 64,
    "shmem": 2, "ssmem": 4, "sdmem": 8, "opaquemem": 0, "anymem": 0,
    # `lea` 的地址操作数（不访存，宽度无意义）：64 位模式的 `lea r64, m` / `lea r32, m`
    "lea64mem": 0, "lea64_32mem": 0,
    "i512mem_GR16": 64, "i512mem_GR32": 64, "i512mem_GR64": 64,
}
IMM = {"u8imm", "i8imm", "i32u8imm", "i16u8imm", "i64u8imm", "u4imm"}
# 别的立即数类：（操作位宽，Opcode 列）。`i32i8imm` 是 32 位操作的 imm8（符号扩展），`i64i32imm` 是 64 位操作的 imm32
WIMM = {
    "i16imm": (16, "iw"), "i32imm": (32, "id"), "i64i32imm": (64, "id"), "i64imm": (64, "io"),
    "i16i8imm": (16, "ib"), "i32i8imm": (32, "ib"), "i64i8imm": (64, "ib"),
}
PP = {"PS": None, "NoPrfx": None, "PD": "66", "XS": "F3", "XD": "F2"}
MAP = {"TB": "0F", "T8": "0F38", "TA": "0F3A", "T_MAP4": "MAP4", "T_MAP5": "MAP5", "T_MAP7": "MAP7", "T_MAP6": "MAP6", "XOP8": "08", "XOP9": "09", "XOPA": "0A"}
# 隐式读写的寄存器 → （Opnd 写法，编号，字段名）
IMPLICIT = {}
for _n, _names in enumerate([("RAX", "EAX", "AX", "AL"), ("RCX", "ECX", "CX", "CL"), ("RDX", "EDX", "DX", "DL"), ("RBX", "EBX", "BX", "BL"),
                             ("RSP", "ESP", "SP", None), ("RBP", "EBP", "BP", None), ("RSI", "ESI", "SI", None), ("RDI", "EDI", "DI", None)]):
    for _bits, _r in zip((64, 32, 16, 8), _names):
        if _r:
            IMPLICIT[_r] = ("Opnd::R(%d)" % _bits, _n, _r.lower())
IMPLICIT["XMM0"] = ("Opnd::V(0)", 0, "xmm0")
# x87 的控制字 / 状态字（连同寄存器栈）合成一个隐式状态
X87_REGS = ("FPCW", "FPSW") + tuple("ST%d" % i for i in range(8))
IMPLICIT["X87"] = ("Opnd::X87", 0, "x87")
# `vzeroall` / `vzeroupper` 隐式写 ymm0..15，`emms` 写 mm0..7
for _n in range(16):
    IMPLICIT["YMM%d" % _n] = ("Opnd::V(1)", _n, "ymm%d" % _n)
for _n in range(8):
    IMPLICIT["MM%d" % _n] = ("Opnd::MM", _n, "mm%d" % _n)
# `ldtilecfg` 隐式写全部 tile 寄存器
for _n in range(8):
    IMPLICIT["TMM%d" % _n] = ("Opnd::T", _n, "tmm%d" % _n)
# 汇编里写死的操作数（与宏的 LITS 一致）
LITS = ["cl", "xmm0", "1", "al", "ax", "eax", "rax", "dx", "st", "es", "cs", "ss", "ds", "fs", "gs"]
# 系统寄存器类 → 种类（0 段、1 控制、2 调试），Instruction 列写 `sreg` / `cr` / `dr`
SYSREG = {"SEGMENT_REG": 0, "CONTROL_REG": 1, "DEBUG_REG": 2}
# 手写 op 已有的记录（`x86.push` / `x86.pop`），不再生成
COVERED = {"PUSH64r", "POP64r"}
# 3DNow!：`0F 0F /r` 之后才是 opcode（后缀字节）
LEGACY_MAP = {"OB": [], "TB": ["0F"], "T8": ["0F", "38"], "TA": ["0F", "3A"], "ThreeDNow": ["0F", "0F"]}


def tblgen_json():
    out = os.path.join(tempfile.gettempdir(), "x86-tblgen.json")
    td = os.path.join(LLVM, "llvm/lib/Target/X86")
    subprocess.run([os.path.join(LLVM, "build/bin/llvm-tblgen"), "--dump-json", "-I", os.path.join(LLVM, "llvm/include"), "-I", td, os.path.join(td, "X86.td"), "-o", out], check=True)
    return out


def simp(v):
    if isinstance(v, dict) and v.get("kind") == "def":
        return v["def"]
    if isinstance(v, dict) and v.get("kind") == "dag":
        return [[simp(a), n] for a, n in v["args"]]
    if isinstance(v, list):
        return [simp(x) for x in v]
    return v


# 可带 `lock` 前缀的指令（SDM LOCK：目的操作数是内存时）
LOCKABLE = {"add", "adc", "and", "btc", "btr", "bts", "cmpxchg", "cmpxchg8b", "cmpxchg16b", "dec", "inc", "neg", "not", "or", "sbb", "sub", "xadd", "xchg", "xor"}
# 条件码（opcode 低 4 位）的助记符写法，同 LLVM
CONDS = ["o", "no", "b", "ae", "e", "ne", "be", "a", "s", "ns", "p", "np", "l", "ge", "le", "g"]
# `ccmp` / `ctest` 的源条件码：10 / 11 是恒真 / 恒假
SCC_CONDS = CONDS[:10] + ["t", "f"] + CONDS[12:]
# 带条件码操作数的 Form → 展开后的 Form
CC_FORMS = {"MRMXrCC": "MRM0r", "MRMXmCC": "MRM0m", "MRMSrcRegCC": "MRMSrcReg", "MRMSrcMemCC": "MRMSrcMem", "MRMDestMem4VOp3CC": "MRMDestMem4VOp3", "MRMDestRegCC": "MRMDestReg", "MRMDestMemCC": "MRMDestMem"}


def expand_cc(r):
    """`set${cond}` / `cmov${cond}`：按 16 个条件码展开成 16 条（opcode 加条件码，去掉 ccode 操作数）"""
    # APX `ccmp` / `ctest`：条件码不进 opcode，记在 EVEX（`SCn`）；`{dfv=..}` 是 op 的属性 dfv
    if r.get("hasTwoConditionalOps") and "${cond}" in (r.get("AsmString") or ""):
        for cc, cname in enumerate(SCC_CONDS):
            x = dict(r)
            x["name"] = "%s_%s" % (r["name"], cname)
            x["scc"] = cc
            x["AsmString"] = r["AsmString"].replace("${cond}", cname).replace("\t$dcf", "")
            x["InOperandList"] = [a for a in r["InOperandList"] or [] if a[0] not in ("ccode", "cflags")]
            x["isCodeGenOnly"] = 0
            yield x
        return
    if r.get("Form") not in CC_FORMS or "${cond}" not in (r.get("AsmString") or ""):
        yield r
        return
    opc = int("".join(str(b) for b in reversed(r["Opcode"])), 2)
    for cc, cname in enumerate(CONDS):
        x = dict(r)
        x["name"] = "%s_%s" % (r["name"], cname)
        x["Form"] = CC_FORMS[r["Form"]]
        x["Opcode"] = [(opc + cc) >> i & 1 for i in range(8)]
        x["AsmString"] = r["AsmString"].replace("${cond}", cname)
        x["InOperandList"] = [a for a in r["InOperandList"] or [] if a[0] != "ccode"]
        # 带条件码的记录是 isCodeGenOnly，汇编器经别名（`sete`）用到它们
        x["isCodeGenOnly"] = 0
        yield x


def load(path):
    d = json.load(open(path))
    for name in d["!instanceof"]["X86Inst"]:
        r = {k: simp(v) for k, v in d[name].items() if not k.startswith("!")}
        r["name"] = name
        yield from expand_cc(r)


def aliases(path):
    """不带操作数的助记符别名（InstAlias，`xstorerng` 即 `xstore`）：指令名 → 别名"""
    d = json.load(open(path))
    out = {}
    for name in d["!instanceof"].get("InstAlias", []):
        r = d[name]
        ri = r.get("ResultInst") or {}
        args = ri.get("args") or []
        # 唯一的参数是整数常量（`aad` 即 `aad 10`）：记成 (别名, 常量)
        if len(args) == 1 and isinstance(args[0], list) and isinstance(args[0][0], int) and re.fullmatch(r"[a-z][a-z0-9]*", r.get("AsmString", "")):
            out.setdefault(ri["operator"]["def"], []).append((r["AsmString"], args[0][0]))
            continue
        if args or not re.fullmatch(r"[a-z][a-z0-9]*", r.get("AsmString", "")) or r.get("AsmVariantName") not in ("", "Intel"):
            continue
        out.setdefault(ri["operator"]["def"], []).append(r["AsmString"])
    return out


def intel(asm):
    """AsmString 的 Intel 写法：（助记符，操作数串）"""
    out, depth, i, alt = [], 0, 0, None
    # 顶层 `{att|intel}`：取 `|` 之后
    s = asm
    res = ""
    while i < len(s):
        c = s[i]
        if c == "{" and (i == 0 or s[i - 1] != "$"):
            # 找配对的 `}` 与其中顶层的 `|`
            j, dep, bar = i + 1, 0, None
            while j < len(s):
                if s[j] == "{":
                    dep += 1
                elif s[j] == "}":
                    if dep == 0:
                        break
                    dep -= 1
                elif s[j] == "|" and dep == 0 and bar is None:
                    bar = j
                j += 1
            if bar is None:
                # 没有 `|`：只有 AT&T 写法有（如 `vcvtpd2ps{x}`）
                pass
            else:
                res += s[bar + 1 : j]
            i = j + 1
            continue
        res += c
        i += 1
    res = res.replace("\\t", "\t")
    parts = res.split(None, 1)
    return (parts[0].lower() if parts else ""), (parts[1] if len(parts) > 1 else "")


def asm_operands(text):
    """Intel 操作数串 → [(名字, 修饰列表)]；`{${mask}}` → 'mask'，`{z}`、`{1to16}` 记为修饰"""
    ops = []
    for part in [p.strip() for p in text.split(",") if p.strip()]:
        if part == "{sae}":
            continue
        if part in LITS:
            ops.append(("=" + part, []))
            continue
        names = re.findall(r"\$\{?([A-Za-z0-9_]+)(?::[a-z]+)?\}?", part)
        if not names:
            return None
        main = names[0]
        deco = []
        if "{z}" in part:
            deco.append("z")
        m = re.search(r"\{1to(\d+)\}", part)
        if m:
            deco.append("1to" + m.group(1))
        if main == "rc":
            ops.append(("rc", deco))
            continue
        if len(names) > 1 and names[1] != "mask":
            return None
        if len(names) > 1:
            deco.append("mask")
        ops.append((main, deco))
    return ops


def cls_of(t):
    """操作数类 → （种类，值）：('V', l) ('K', None) ('R', bits) ('M', bytes) ('I', None)"""
    if t in VREG:
        return ("V", VREG[t])
    if re.fullmatch(r"VK\d+", t):
        return ("K", None)
    # vp2intersect 的结果：一对掩码寄存器（汇编写偶数号那个，`k0` 即 k0、k1）
    if re.fullmatch(r"VK\d+(?i:pair)", t):
        return ("K", "pair")
    if t == "VR64":
        return ("X", None)
    # AMX tile 寄存器
    if t == "TILE":
        return ("U", None)
    # AMX 的 `sibmem`：须带 SIB 字节的内存（不定宽度）
    if t == "sibmem":
        return ("M", "sib")
    if t == "RSTi":
        return ("S", None)
    if t in SYSREG:
        return ("Y", SYSREG[t])
    m = re.fullmatch(r"offset(?:16|32|64)_(8|16|32|64)", t)
    if m:
        return ("M", int(m.group(1)) // 8)
    m = re.fullmatch(r"(src|dst)idx(8|16|32|64)", t)
    if m:
        return ("T", (int(m.group(2)) // 8, m.group(1) == "dst"))
    # VSIB（gather / scatter）：`vy64xmem` 为 8 字节元素、ymm 变址（末尾的 x 指 EVEX 的 16..31 号）
    m = re.fullmatch(r"v([xyz])(32|64)x?mem", t)
    if m:
        return ("G", (int(m.group(2)) // 8, "xyz".index(m.group(1))))
    if t in GREG:
        return ("R", GREG[t])
    if t in MEM:
        return ("M", MEM[t])
    if t in IMM:
        return ("I", None)
    if t in WIMM:
        return ("I", WIMM[t][0])
    return None


def form_slots(form, n, has_v):
    """按 Form 给 MI 操作数（去掉写掩码、舍入、被绑的源之后）依次分配位置"""
    m = re.fullmatch(r"MRM([0-7])([rm])", form)
    if form in ("MRMSrcReg", "MRMSrcMem"):
        seq = ["R"] + (["V"] if has_v else []) + ["M"]
    elif form in ("MRMSrcReg4VOp3", "MRMSrcMem4VOp3"):
        seq = ["R", "M", "V"]
    elif form in ("MRMSrcRegOp4", "MRMSrcMemOp4"):
        seq = ["R", "V", "L", "M"]
    elif form == "MRMDestMem4VOp3":
        # cmpccxadd：MI 顺序是结果（ModRM.reg）、内存、vvvv
        seq = ["R", "M", "V"]
    elif form in ("MRMDestReg", "MRMDestMem"):
        seq = ["M"] + (["V"] if has_v else []) + ["R"]
    elif m:
        seq = (["V"] if has_v else []) + ["M"]
    elif form == "AddRegFrm":
        seq = ["O"]
    elif form in ("RawFrm", "RawFrmImm8", "RawFrmImm16"):
        # RawFrmImm8：`enter imm16, imm8`，两个立即数都在后面
        seq = []
    elif form in ("RawFrmDst", "RawFrmSrc"):
        seq = ["S"]
    elif form == "RawFrmDstSrc":
        seq = ["S", "S"]
    elif form == "RawFrmMemOffs":
        seq = ["A"]
    elif re.fullmatch(r"MRM_[0-9A-F]{2}", form):
        # ModRM 是写死的一个字节（`fldz` 的 D9 EE）：当作 opcode 的最后一个字节
        seq = []
    else:
        return None
    return seq


def row_of(r):
    """一条记录 → 行（dict）或 None（不生成）"""
    # `_REV`（另一个方向的寄存器形式）虽是 isCodeGenOnly，llvm-mc 编码时会换用它省字节（VEX 2 字节前缀）
    # `cfcmov` 的记录都是 isCodeGenOnly（llvm-mc 经别名用 ForceDisassemble 的那些）
    rev = (r["name"].endswith("_REV") or r["name"].startswith("CFCMOV")) and r.get("ForceDisassemble")
    if r["name"] in COVERED or r.get("isPseudo") or (r.get("isCodeGenOnly") and not rev) or r.get("isAsmParserOnly") or not r.get("AsmString"):
        return None
    # 64 位模式里不能编码的（`inc eax` 的 40+rd）：行带 `N.E.`，只在 32 位模式用
    ne64 = "Not64BitMode" in (r.get("Predicates") or [])
    # 控制流：带跳转目标（块）的另有手写 op（`jmp_rel8`、`jcc_rel32`、`call`）；间接调用 / 跳转、返回、远调用在这里，
    # 返回与无条件跳转是终结 op
    flow = any(r.get(k) for k in ("isBranch", "isCall", "isReturn", "isTerminator", "isBarrier", "isIndirectBranch"))
    if flow and any("brtarget" in t for t, _ in (r.get("InOperandList") or [])):
        return None
    term = flow and bool(r.get("isReturn") or r.get("isBarrier"))
    if flow:
        r = dict(r, InOperandList=[(t, n) for t, n in (r.get("InOperandList") or []) if t != "variable_ops"])
    # 隐式操作数：条件标志、通用寄存器、xmm0（MXCSR 不跟踪；栈指针等不生成）
    defs = r.get("Defs") or []
    # 写 ah（8 位乘除的余数 / 高半）：与 al 一起记成写 ax
    # 读 ah（`sahf`）：记成读 ax
    if "AH" in (r.get("Uses") or []):
        r = dict(r, Uses=["AX" if x == "AH" else x for x in r["Uses"]])
    if "AH" in defs:
        defs = ["AX" if x == "AL" else x for x in defs if x != "AH"]
        if "AX" not in defs:
            defs.insert(0, "AX")
    # MXCSR、方向标志 DF、影子栈指针 SSP 不跟踪
    untracked = ("MXCSR", "DF", "SSP")
    uses = [u for u in (r.get("Uses") or []) if u not in untracked]
    defs = [d for d in defs if d not in untracked]
    # x87 指令都读写 x87 状态（栈）
    if any(x in X87_REGS for x in defs + uses):
        uses = [x for x in uses if x not in X87_REGS] + ["X87"]
        defs = [x for x in defs if x not in X87_REGS] + ["X87"]
    if any(x != "EFLAGS" and x not in IMPLICIT for x in defs + uses):
        return None
    flags = ("EFLAGS" in uses, "EFLAGS" in defs, tuple(x for x in uses if x != "EFLAGS"), tuple(x for x in defs if x != "EFLAGS"))
    enc = r["OpEnc"]
    if enc == "EncNormal":
        if r["OpMap"] not in LEGACY_MAP:
            return None
    elif r["OpMap"] not in MAP:
        return None
    # XOP 与 VEX 同构（8F 转义、表 08 / 09 / 0A），下面按 VEX 处理
    xop = enc == "EncXOP"
    if xop:
        enc = "EncVEX"
    if (xop != r["OpMap"].startswith("XOP")) or enc not in ("EncNormal", "EncVEX", "EncEVEX") or (r.get("hasEVEX_U") and enc != "EncEVEX") or (r.get("hasEVEX_NF") and enc != "EncEVEX") or r.get("AdSize") not in ("AdSizeX", "AdSize32", "AdSize64", "AdSize16"):
        return None
    opsize = r.get("OpSize")
    if opsize not in ("OpSizeFixed", "OpSize32", "OpSize16") or (opsize == "OpSize16" and enc != "EncNormal"):
        return None
    if r.get("explicitOpPrefix") not in (None, "NoExplicitOpPrefix", "ExplicitVEX", "ExplicitEVEX", "ExplicitREX2"):
        return None
    # APX 的 EVEX 表 4（提升的传统指令）：EVEX.b 是 ND（新目的寄存器在 vvvv；`imulzu` / `setzucc` 的 ZU），aaa 第 2 位是 NF
    map4 = r["OpMap"] == "T_MAP4"
    nd = map4 and bool(r.get("hasEVEX_B"))
    nf = enc == "EncEVEX" and bool(r.get("hasEVEX_NF"))
    # 汇编写 `{nf}`（不写标志）；`cfcmov` 的 NF 位只是选形式（存 / 取）
    nf_asm = nf and not r["name"].startswith("CFCMOV")
    mn, text = intel(r["AsmString"])
    if not mn or not re.fullmatch(r"[a-z][a-z0-9]*", mn):
        return None
    aops = asm_operands(text)
    if aops is None:
        return None
    outs = r["OutOperandList"] or []
    ins = r["InOperandList"] or []
    kinds = {}
    for t, n in outs + ins:
        kinds[n] = t
    tied = {}
    out_names = {n for _, n in outs}
    for c in (r.get("Constraints") or "").split(","):
        m = re.fullmatch(r"\s*\$(\w+)\s*=\s*\$(\w+)\s*", c)
        if m:
            # 统一成"源 = 结果"（`cmov` 写的是 `$dst = $src1`，`imul` 写 `$src1 = $dst`）
            a, b = m.group(1), m.group(2)
            if a in out_names and b not in out_names:
                a, b = b, a
            tied[a] = b
        elif re.fullmatch(r"\s*@earlyclobber\s+\$\w+\s*", c):
            # 只约束寄存器分配（结果不与源同寄存器），编码不管
            continue
        elif c.strip():
            return None
    # 汇编里写被绑的源（`inc $src1`）而不写结果时，当作结果
    named = {n for n, _ in aops}
    for a, b in list(tied.items()):
        if a in named and b not in named:
            aops = [(b if n == a else n, dl) for n, dl in aops]
    rc = any(t == "AVX512RC" for t, _ in ins)
    # gather / scatter 的写掩码执行后被改写（`$mask = $mask_wb`）：结果 `mask_out`
    kwb = tied.get("mask") == "mask_wb" and re.fullmatch(r"VK\d+WM", kinds.get("mask_wb", "")) is not None
    # 结果绑在非首个源上（VEX gather 的 `$mask = $mask_wb`）：编码位置随那个源
    first_in = ins[0][1] if ins else None
    late = {b: a for a, b in tied.items() if a != first_in}
    mi = []
    for t, n in outs + ins:
        if n in late or (kwb and n == "mask_wb") or t == "AVX512RC":
            continue
        if n in tied and tied[n] in late and not kwb:
            mi.append(tied[n])
            continue
        # `mask`：EVEX 写掩码（maskmovq 的 `mask` 是普通寄存器）
        if (n == "mask" and kinds[n].startswith("VK")) or n in tied:
            continue
        mi.append(n)
    form = r["Form"]
    # MRMX：ModRM.reg 不用（`nop dword ptr [..]` 的 0F 1F），编成 0
    if form in ("MRMXm", "MRMXr"):
        form = "MRM0" + form[-1]
    # MRMnX（`sfence` 的 0F AE F8）：mod = 11、reg = n、r/m 不用（编成 0）的 ModRM 是写死的一个字节
    m = re.fullmatch(r"MRM([0-7])X", form)
    if m:
        form = "MRM_%02X" % (0xC0 | int(m.group(1)) << 3)
    # 强制 SIB 的形式（AMX）：SIB 由 Instruction 列的 `sibmem` 表示
    if form in ("MRMSrcMemFSIB", "MRMDestMemFSIB"):
        form = form[:-4]
    seq = form_slots(form, len(mi), bool(r.get("hasVEX_4V")) and not map4)
    # 表 4 的 vvvv 是 MI 的第一个（新目的寄存器 / `push2` 的第一个）
    if map4 and seq is not None and r.get("hasVEX_4V"):
        seq = ["V"] + seq
    if seq is None:
        return None
    # 剩下的：立即数 → I；寄存器（`/is4`，SrcReg 形式第 4 个）→ L
    slots = {}
    k = 0
    for n in mi:
        c = cls_of(kinds[n])
        if c is None:
            return None
        if k < len(seq):
            s = seq[k]
            k += 1
        elif c[0] == "I":
            s = "I"
        elif c[0] == "V" and "L" not in slots.values() and enc == "EncVEX":
            s = "L"
        else:
            return None
        slots[n] = s
    if k < len(seq):
        return None
    # 两个立即数：按编码次序第二个记 `J`（汇编次序可能相反：`lcall seg, off` 先编偏移）
    imms = [n for n in slots if slots[n] == "I"]
    if len(imms) == 2:
        slots[imms[1]] = "J"
    mem_form = form.endswith("m") or "Mem" in form
    # 汇编顺序
    names = [n for n, _ in aops if n != "rc" and not n.startswith("=")]
    if sorted(names) != sorted(slots):
        return None
    for n, _ in aops:
        if n.startswith("="):
            slots[n] = "F"
    deco = 0
    ops = []
    bcst = None
    for n, dl in aops:
        if n == "rc":
            continue
        if n.startswith("="):
            ops.append((n, "F", n[1:]))
            continue
        kind, val = cls_of(kinds[n])
        if "mask" in dl:
            deco |= 1
        if "z" in dl:
            deco |= 2
        b = [x for x in dl if x.startswith("1to")]
        if kind == "M" and b:
            bcst = (int(b[0][3:]) * val, val)
        ops.append((n, kind, val))
    if r.get("hasEVEX_K"):
        deco |= 1
    if r.get("hasEVEX_Z"):
        deco |= 2
    if rc:
        deco |= 4
    if r.get("hasEVEX_B") and not mem_form and not rc and not map4:
        deco |= 8
    if r.get("hasEVEX_B") and mem_form and bcst is None and not map4:
        return None
    # 角色
    roles = []
    for n, kind, val in ops:
        if kind == "F":
            roles.append("Fixed")
        elif kind == "S":
            roles.append("St")
        elif kind == "Y":
            roles.append("Sys(%d)" % val)
        elif kind == "T":
            roles.append("Str(%d)" % val[1])
        elif kind in ("M", "G"):
            roles.append("Mem")
        elif kind == "I":
            # 第二个立即数（`enter`、`extrq`）
            roles.append("Imm2" if slots.get(n) == "J" else "Imm")
        elif kind == "K" and val == "pair":
            roles.append("KPair")
        elif any(o == n for _, o in outs):
            src = [a for a, b in tied.items() if b == n and a != "src0"]
            roles.append("Tied" if src else "Def")
        else:
            roles.append("Use")
    # 8 / 16 位通用寄存器结果只写低位：旧值读入合并
    roles = ["Tied" if role == "Def" and kind == "R" and val in (8, 16) else role for role, (n, kind, val) in zip(roles, ops)]
    opc = int("".join(str(b) for b in reversed(r["Opcode"])), 2)
    w = r.get("hasREX_W")
    # 地址宽度由寄存器定（enqcmd / movdir64b / umonitor）：AdSize32 的行带 `67`（64 位模式才出）
    adsize = r.get("AdSize")
    # AdSize16（`enqcmd di, [bx]`）：16 位寻址的行（Opcode 列的 `a16`），64 位模式没有；只收传统编码、ModRM 的
    if adsize == "AdSize16":
        if enc != "EncNormal" or form in ("RawFrmMemOffs", "RawFrmDst", "RawFrmSrc", "RawFrmDstSrc"):
            return None
        ne64 = True
    if adsize != "AdSizeX" and form != "RawFrmMemOffs" and ((enc != "EncNormal" and not (enc == "EncEVEX" and adsize in ("AdSize32", "AdSize64"))) or form in ("RawFrmDst", "RawFrmSrc", "RawFrmDstSrc")):
        return None
    # `mov r16, sreg` 与 `mov r32, sreg` 同一编码（llvm-mc 都不带 `66`，按模式改写成 eax / ax）
    if r["name"] in ("MOV16rs", "MOV32rs"):
        opsize = "OpSizeFixed"
    if enc == "EncNormal":
        col = ["67"] if adsize == "AdSize32" and form != "RawFrmMemOffs" else []
        if opsize == "OpSize16":
            col.append("66")
        # `xsha1` 等的 F3 是编码的一部分（REP 前缀）
        if r.get("hasREPPrefix"):
            col.append("F3")
        if PP[r["OpPrefix"]]:
            col.append(PP[r["OpPrefix"]])
        # APX 的 `pushp` / `popp` / `jmpabs`：总带 REX2（写在 REX.W 的位置）
        if r.get("explicitOpPrefix") == "ExplicitREX2":
            col.append("REX2")
        if w:
            col.append("REX.W")
        col += LEGACY_MAP[r["OpMap"]] + ([] if r["OpMap"] == "ThreeDNow" else ["%02X" % opc])
        if "V" in slots.values():
            return None
    else:
        widths = [v for _, k, v in ops if k == "V"]
        if r.get("ignoresVEX_L"):
            l = "LIG"
        elif r.get("hasEVEX_B") and not mem_form and widths and not map4:
            # 嵌入舍入 / {sae} 的寄存器形式：L'L 另作他用，长度按寄存器宽度归到同一行
            l = ["128", "256", "512"][max(widths)]
        elif r.get("hasEVEX_L2"):
            l = "512"
        elif r.get("hasVEX_L"):
            l = "256"
        else:
            l = "128"
        if enc == "EncVEX" and l == "512":
            return None
        parts = ["XOP" if xop else "VEX" if enc == "EncVEX" else "EVEX", l]
        if PP[r["OpPrefix"]]:
            parts.append(PP[r["OpPrefix"]])
        parts.append(MAP[r["OpMap"]])
        parts.append("WIG" if r.get("IgnoresW") and enc == "EncVEX" else ("W1" if w else "W0"))
        if "scc" in r:
            parts.append("SC%d" % r["scc"])
        if nd:
            parts.append("ND")
        if nf:
            parts.append("NF")
        # AVX10.2 的 256 位 `{sae}`：EVEX.U = 0
        if r.get("hasEVEX_U"):
            parts.append("U0")
        if enc == "EncVEX" and r["OpMap"] in ("T_MAP5", "T_MAP6"):
            return None
        col = (["67"] if adsize == "AdSize32" else []) + [".".join(parts), "%02X" % opc]
    m = re.fullmatch(r"MRM([0-7])[rm]", form)
    fixed_modrm = re.fullmatch(r"MRM_([0-9A-F]{2})", form)
    if fixed_modrm:
        if enc != "EncNormal":
            return None
        col.append(fixed_modrm.group(1))
    elif form == "AddRegFrm":
        if enc != "EncNormal" or opc & 7:
            return None
        col[-1] += "+rd"
    elif form in ("RawFrm", "RawFrmImm8", "RawFrmImm16", "RawFrmDst", "RawFrmSrc", "RawFrmDstSrc", "RawFrmMemOffs"):
        # 不带 ModRM 的 VEX 只有没有操作数的（`vzeroupper`）
        if enc != "EncNormal" and not (enc == "EncVEX" and form == "RawFrm" and not slots):
            return None
    else:
        col.append("/" + m.group(1) if m else "/r")
        if r["OpMap"] == "ThreeDNow":
            col.append("%02X" % opc)
    if "A" in slots.values():
        # moffs：64 位地址（`movabs`）8 字节；32 位地址只在 32 位模式用（64 位模式里 llvm-mc 不取）
        if r.get("AdSize") == "AdSize64":
            col.append("io")
        elif w:
            # 64 位操作只在 64 位模式，那里 32 位地址要 `67`，llvm-mc 不取
            return None
        else:
            col.append("id")
            ne64 = True
    if "L" in slots.values():
        col.append("/is4")
    elif "I" in slots.values():
        its = [WIMM[kinds[n]][1] if kinds[n] in WIMM else "ib" for n in slots if slots[n] in ("I", "J")]
        # 两个立即数（`enter` 的 `iw ib`、`extrq` / `insertq` 的 `ib ib`）：第二个只能是 ib，只在传统编码
        # 远调用 / 远跳转：`iw iw` / `id iw`
        if not (len(its) == 1 or (len(its) == 2 and enc == "EncNormal" and tuple(its) in (("iw", "ib"), ("ib", "ib"), ("iw", "iw"), ("id", "iw")))):
            return None
        col += its
    op_en = "".join(slots[n] for n, _, _ in ops) or "ZO"
    # 宏里 `I` / `O` / `OI` / `D` 是专门的形式；opcode（不算前缀）至多 3 字节
    # 操作数宽度：16 位模式里 16 / 32 位操作的 `66` 反过来
    if enc == "EncNormal" and opsize in ("OpSize16", "OpSize32"):
        col.append("o16" if opsize == "OpSize16" else "o32")
    if ne64:
        col.append("N.E.")
    if adsize == "AdSize16":
        col.append("a16")
    # 写死的 ModRM 字节另算（`hreset` 的 `F3 0F 3A F0 C0`）
    if op_en == "D" or len([c for c in col if re.fullmatch(r"[0-9A-F]{2}", c)]) - len([c for c in col if c in ("66", "67", "F2", "F3")]) > 3 + bool(fixed_modrm):
        return None
    scale = r.get("CD8_Scale") or []
    cd8 = int("".join(str(b) for b in reversed(scale)), 2) if scale else 0
    mem_bytes = [v for _, k, v in ops if k == "M"]
    # 只靠操作位宽区分、汇编写法一样的行（`push 1000`、`push cs`）：llvm-mc 取哪种，另一种记 `{alt}`
    kinds_only = {k for _, k, _ in ops}
    o16 = opsize == "OpSize16"
    # `ret imm16` / `retf imm16`：16 位模式里 llvm-mc 也取 32 位的（`66 C2`）；
    # 远调用 / 远跳转的内存形式 Intel 写 `call` / `jmp`（同近的，llvm-mc 取近的）
    alt = (mn in ("ret", "retf") and kinds_only == {"I"} and o16) or (r["name"] in ("FARCALL32m", "FARJMP32m")) or mn in ("push", "pop", "pushf", "popf") and (
        (kinds_only == {"I"} and o16) or (kinds_only <= {"F"} and ops and ops[0][2] in ("cs", "ds", "es", "fs", "gs", "ss") and not o16) or (not ops and not o16)
    )
    return {
        "term": term,
        "call": bool(r.get("isCall")),
        "ret": bool(r.get("isReturn")),
        "alt": alt,
        "flags": flags,
        "kwb": kwb,
        "force": r.get("explicitOpPrefix") in ("ExplicitVEX", "ExplicitEVEX"),
        "nf": nf_asm,
        "dfv": "scc" in r,
        # 没有 CD8 的 EVEX 行（APX 提升的通用寄存器指令）不压缩：N = 1
        "n": (cd8 if cd8 and mem_bytes and cd8 != mem_bytes[0] else 0 if cd8 else 1) if enc == "EncEVEX" and mem_form and bcst is None else 0,
        "name": r["name"],
        "mn": mn,
        "esc": enc,
        "col": " ".join(col),
        "en": op_en,
        "ops": ops,
        "roles": roles,
        "deco": deco,
        "bcst": bcst,
        "mem_form": mem_form,
        "rev": r["name"].endswith("_REV") or bool(r.get("DisassembleOnly")) or (bool(r.get("ForceDisassemble")) and not r["name"].startswith("CFCMOV")),
    }


def opnd_text(kind, val, i, bcst):
    if kind == "F":
        return "<%s>" % val
    if kind == "V":
        return ["xmm", "ymm", "zmm"][val] + str(i)
    if kind == "K":
        return "k" + str(i)
    if kind == "X":
        return "mm" + str(i)
    if kind == "U":
        return "tmm" + str(i)
    if kind == "S":
        return "st" + str(i)
    if kind == "Y":
        return ["sreg", "cr", "dr"][val]
    if kind == "T":
        return "%sidx%d" % ("dst" if val[1] else "src", val[0] * 8)
    if kind == "R":
        return "r%d" % val
    if kind == "I":
        return "imm%d" % val if val else "imm8"
    if kind == "G":
        return "vm%d%s" % (val[0] * 8, "xyz"[val[1]])
    if kind == "M":
        if bcst:
            return "m%d/m%dbcst" % (bcst[0] * 8, bcst[1] * 8)
        if val == "sib":
            return "sibmem"
        return "m%d" % (val * 8) if val else "m"


def merge_rows(rows):
    """同一编码（Opcode 列、Op/En、寄存器种类）的记录合成一行：修饰取并，广播与整块内存合成 `m512/m32bcst`"""
    out = {}
    for x in rows:
        regs = tuple((k, v) for _, k, v in x["ops"] if k != "M")
        key = (x["col"], x["en"], regs, x.get("asm_mn"))
        y = out.get(key)
        if y is None:
            y = dict(x, ops=list(x["ops"]), mem=None, bc=None)
            out[key] = y
        y["deco"] |= x["deco"]
        y["n"] = y["n"] or x["n"]
        y["force"] = y["force"] and x["force"]
        y["rev"] = y["rev"] and x["rev"]
        for _, k, v in x["ops"]:
            if k == "M":
                if x["bcst"]:
                    y["bc"] = x["bcst"]
                else:
                    y["mem"] = v
    res = []
    for y in out.values():
        if any(k == "M" for _, k, _ in y["ops"]):
            if y["mem"] is None and y["bc"]:
                y["mem"] = y["bc"][0]
            if y["bc"] and y["bc"][0] != y["mem"]:
                y["bc"] = (y["mem"], y["bc"][1])
        res.append(y)
    return res


def asm_col(y):
    parts = []
    for i, (n, k, v) in enumerate(y["ops"]):
        if k == "M":
            t = opnd_text(k, y["mem"], i + 1, y["bc"])
        else:
            t = opnd_text(k, v, i + 1, None)
        if i == 0 and y["deco"] & 1:
            t += " {k1}"
            if y["deco"] & 2:
                t += "{z}"
        parts.append(t)
    if y["deco"] & 4:
        parts[-1] += " {er}"
    elif y["deco"] & 8:
        parts[-1] += " {sae}"
    return ("{nf} " if y.get("nf") else "") + (("{evex} " if y["esc"] == "EncEVEX" else "{vex} ") if y.get("force") else "{alt} " if y.get("alt") else "") + (y["rep"] + " " if y.get("rep") else "") + y.get("asm_mn", y["mn"]) + (" {dfv}" if y.get("dfv") else "") + " " + ", ".join(parts)


def camel(s):
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))


def rust_op(name, rows, ir=None):
    """一个 op 的源文件；`ir` 为 IR 里的 op 名（缺省同文件名，按模式区分的一对共用一个）"""
    first = rows[0]
    roles = first["roles"]
    # J26：没有结果寄存器、读通用寄存器的（cmp / test）带宽度属性，调用方指定比较宽度（读 Q 型值也能选 32 / 64 位那行）
    gw = (ir or name) in J26_GEN and not any(r in ("Def", "Tied") for r in roles) and any(r == "Use" for r in roles)
    fread, fwrite, iuses, idefs = first["flags"]
    kwb = first["kwb"]
    kinds = [k for _, k, _ in first["ops"]]
    ident = camel(name)
    full = "x86." + (ir or name)
    has_mask = any(y["deco"] & 1 for y in rows)
    has_zero = any(y["deco"] & 2 for y in rows)
    has_rc = any(y["deco"] & 12 for y in rows)
    has_dfv = any(y.get("dfv") for y in rows)
    has_mem = "Mem" in roles
    has_bcst = any(y["bc"] for y in rows)
    has_imm = "Imm" in roles
    has_st = "St" in roles
    has_sys = any(r.startswith("Sys") for r in roles)
    has_str = any(r.startswith("Str") for r in roles)
    # 内存宽度由寄存器定不下来：同样的寄存器种类、不同的内存宽度
    seen = {}
    ambiguous = False
    for y in rows:
        # 立即数的位宽不在 IR 里（只是个数），不能用来区分行
        regs = tuple((k, v) for _, k, v in y["ops"] if k not in ("M", "I"))
        sizes = (y["mem"], y["bc"][0] if y["bc"] else None)
        if regs in seen and seen[regs] != sizes:
            ambiguous = True
        seen[regs] = sizes
    defs = []
    uses = []
    for i, (role, (n, k, v)) in enumerate(zip(roles, first["ops"])):
        ty = {"V": "Vreg", "K": "Kreg", "R": "Gpr", "X": "Mmx", "U": "Tmm"}.get(k)
        if role in ("Def", "Tied"):
            defs.append(ty)
        if role == "KPair":
            defs += [ty, ty]
        if role in ("Use", "Tied"):
            uses.append(i)
    optional = (2 if has_mem else 0) + (2 if has_mask else 0)
    mcfmt = " | ".join(y["col"] + ("" if y["en"] == first["en"] else " (%s)" % y["en"]) for y in rows)
    asmfmt = " | ".join(asm_col(y) for y in rows)
    lines = []
    lines.append("//! `%s`：`%s`（%s）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。" % (full, first["mn"], "、".join({"r": "寄存器", "k": "掩码寄存器", "g": "通用寄存器", "m": "内存", "i": "立即数", "f": "写死的操作数", "x": "MMX 寄存器", "t": "tile 寄存器", "s": "x87 的 st(i)", "y": "段寄存器", "c": "控制寄存器", "d": "调试寄存器", "q": "串指令的内存"}[c] for c in (name.rsplit("_", 1)[1] if "_" in name else "").rstrip("0123456789")) or "无操作数"))
    lines.append("")
    ity = {"R": "Gpr", "V": "Vreg", "X": "X87", "T": "Tmm", "M": "Mmx"}
    idef_tys = [ity[IMPLICIT[x][0][6]] for x in idefs]
    if defs or uses or fread or fwrite or iuses or idefs or kwb:
        lines.append("use alloc::vec;")
        lines.append("")
    # 近调用 / 近返回：隐式读（调用参数、返回值所在的物理寄存器）、调用的隐式写（返回值），同 LLVM MIR 的 `implicit $rdi`；
    # 只在 IR 里，汇编 / 机器码不打印，读回得到空
    near_call = first["mn"] == "call" and any(y.get("call") for y in rows)
    near_ret = first["mn"] == "ret" and any(y.get("ret") for y in rows)
    if near_call or near_ret:
        lines.append("use alloc::vec::Vec;")
        lines.append("")
    if near_call:
        lines.append("use mlircontext::{Ty, ValueId};")
        lines.append("")
    elif uses or has_mem or has_mask or fread or iuses or near_ret:
        lines.append("use mlircontext::ValueId;")
        lines.append("")
    tys = sorted(set(t for t in defs if t) | set(idef_tys) | ({"Eflags"} if fwrite else set()) | ({"Kreg"} if kwb else set()))
    if "Gpr" in tys or "Eflags" in tys or "X87" in tys:
        lines.append("use super::super::reg::{%s};" % ", ".join(t for t in ("Eflags", "Gpr", "X87") if t in tys))
    for t in tys:
        if t in ("Vreg", "Kreg", "Mmx", "Tmm"):
            lines.append("use super::super::vreg::%s;" % t)
    if has_mem:
        lines.append("use super::super::mem::{Addr, Mem};")
    sdm_items = ["Args", "Decoded", "SdmInsn", "Track"]
    if len(rows) > 1:
        sdm_items.insert(2, "EncVariant")
    if has_rc:
        sdm_items.insert(3 if len(rows) > 1 else 2, "Rc")
    lines.append("use super::super::sdm::{%s};" % ", ".join(sorted(sdm_items, key=lambda s: (s[0].islower(), s))))
    if iuses or idefs:
        sdm_items.append("Opnd")
        lines[-1] = "use super::super::sdm::{%s};" % ", ".join(sorted(sdm_items, key=lambda s: (s[0].islower(), s)))
    lines.append("use super::super::vinsn::{Flags, %sRole, Vals, args, bind};" % ("OpWidth, " if gw else ""))
    crate_items = ["ParseError", "PrintError", "SsaCfg", "mlir"]
    if defs or fwrite or idefs or kwb:
        crate_items.insert(2, "Reg")
    lines.append("use crate::{%s};" % ", ".join(crate_items))
    lines.append("")
    lines.append("/// `%s`" % first["mn"])
    lines.append("#[mlir::op(")
    lines.append('    "%s",' % full)
    lines.append("    generic_only,")
    lines.append('    mcfmt = "%s",' % mcfmt)
    lines.append('    asmfmt = "%s",' % asmfmt)
    ns = {y["n"] for y in rows if y["esc"] == "EncEVEX" and y["mem_form"]}
    disp8n = ns.pop() if len(ns) == 1 and 0 not in ns else 0
    traits = (["AttrSizedOperandSegments"] if optional >= 2 else []) + (["IsTerminator"] if any(y.get("term") for y in rows) else [])
    lines.append('    op_en = "%s"%s' % (first["en"], "," if traits or disp8n else ""))
    if disp8n:
        lines.append('    disp8n = "%d"%s' % (disp8n, "," if traits else ""))
    if traits:
        lines.append("    traits(%s)" % ", ".join(traits))
    lines.append(")]")
    lines.append("#[derive(PartialEq)]")
    lines.append("pub struct %s {" % ident)
    for j, i in enumerate(uses):
        lines.append("    /// 第 %d 个操作数（读）" % (i + 1))
        lines.append("    pub src%d: ValueId," % (j + 1))
    for x in iuses:
        lines += ["    /// 隐式读的 `%s`" % x.lower(), "    pub %s: ValueId," % IMPLICIT[x][2]]
    if fread:
        lines += ["    /// 读的条件标志", "    pub flags: ValueId,"]
    if has_mem:
        lines += ["    /// 内存操作数的基址", "    pub base: Option<ValueId>,", "    /// 内存操作数的变址", "    pub index: Option<ValueId>,"]
    if has_mask:
        lines += ["    /// 写掩码（`!x86.k`）", "    pub mask: Option<ValueId>,", "    /// 合并掩码时目的寄存器的旧值", "    pub merge: Option<ValueId>,"]
    if near_call or near_ret:
        lines += ["    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印", "    pub implicit_uses: Vec<ValueId>,"]
    if has_mem:
        lines += ["    /// 内存操作数的倍数、位移等", "    #[attr]", "    pub addr: Addr,"]
        if has_bcst:
            lines += ["    /// 内存操作数广播（`{1toN}`）", "    #[attr]", "    pub bcst: bool,"]
        if ambiguous:
            lines += ["    /// 内存宽度（字节；0：由寄存器定）", "    #[attr]", "    pub msize: u16,"]
    if has_imm:
        lines += ["    /// 立即数", "    #[attr]", "    pub imm: i64,"]
    if "Imm2" in roles:
        lines += ["    /// 第二个立即数", "    #[attr]", "    pub imm2: i64,"]
    if has_st:
        lines += ["    /// x87 栈里的下标：`st(i)`", "    #[attr]", "    pub st: u8,"]
    if has_sys:
        lines += ["    /// 系统寄存器（段 / 控制 / 调试寄存器）的编号", "    #[attr]", "    pub sreg: u8,"]
    if has_str:
        lines += ["    /// 源的段超越（0：不写；1..6 依次 `es` `cs` `ss` `ds` `fs` `gs`）", "    #[attr]", "    pub seg: u8,"]
        lines += ["    /// 地址宽度（0：64 位；32：`[esi]` / `[edi]`）", "    #[attr]", "    pub asize: u8,"]
    if has_zero:
        lines += ["    /// `{z}`：没选中的元素清零", "    #[attr]", "    pub zero: bool,"]
    if has_rc:
        lines += ["    /// 嵌入舍入 / `{sae}`", "    #[attr]", "    pub rc: Rc,"]
    if has_dfv:
        lines += ["    /// 条件不成立时写的标志 `{dfv=..}`：OF SF ZF CF 依次第 3..0 位", "    #[attr]", "    pub dfv: u8,"]
    if len(rows) > 1:
        lines += ["    /// 编码变体（0：最短）", "    #[attr]", "    pub enc: EncVariant,"]
    if gw:
        lines += ["    /// 操作宽度：读的通用寄存器按这个宽度取（`None`：按操作数值的类型；比较 / 测试没有结果寄存器定宽度）", "    #[attr]", "    pub width: Option<OpWidth>,"]
    for j, t in enumerate(defs):
        lines += ["    /// 结果寄存器", "    #[dtype]", "    pub %s: %s," % ("dst" if j == 0 else "dst%d" % (j + 1), t)]
    for x, t in zip(idefs, idef_tys):
        lines += ["    /// 隐式写的 `%s`" % x.lower(), "    #[dtype]", "    pub %s_out: %s," % (IMPLICIT[x][2], t)]
    if fwrite:
        lines += ["    /// 条件标志结果", "    #[dtype]", "    pub eflags: Eflags,"]
    if kwb:
        lines += ["    /// 改写后的写掩码（完成的元素清零）", "    #[dtype]", "    pub mask_out: Kreg,"]
    if near_call:
        lines += ["    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印", "    #[dtype]", "    pub implicit_defs: Vec<Ty>,"]
    lines.append("}")
    lines.append("")
    lines.append("const ROLES: &[Role] = &[%s];" % ", ".join("Role::" + r for r in roles))
    lines.append("")
    fx = lambda xs: "&[%s]" % ", ".join("(%s, %d)" % IMPLICIT[x][:2] for x in xs)
    lines.append("const FLAGS: Flags = Flags { read: %s, write: %s, uses: %s, defs: %s, kwb: %s };" % ("true" if fread else "false", "true" if fwrite else "false", fx(iuses), fx(idefs), "true" if kwb else "false"))
    lines.append("")
    lines.append("impl<'a> SdmInsn<'a> for %s {" % ident)
    lines.append("    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {")
    vals = []
    dl = ["self.%s.to_type()" % ("dst" if j == 0 else "dst%d" % (j + 1)) for j in range(len(defs))] + ["self.%s_out.to_type()" % IMPLICIT[x][2] for x in idefs] + (["self.eflags.to_type()"] if fwrite else []) + (["self.mask_out.to_type()"] if kwb else [])
    ul = ["self.src%d" % (j + 1) for j in range(len(uses))] + ["self.%s" % IMPLICIT[x][2] for x in iuses] + (["self.flags"] if fread else [])
    if dl:
        vals.append("defs: vec![%s]" % ", ".join(dl))
    if ul:
        vals.append("uses: vec![%s]" % ", ".join(ul))
    if has_mem:
        vals.append("mem: Mem::of(self.base, self.index, &self.addr)")
        if has_bcst:
            vals.append("bcst: self.bcst")
        if ambiguous:
            vals.append("msize: self.msize")
    if has_imm:
        vals.append("imm: self.imm")
    if "Imm2" in roles:
        vals.append("imm2: self.imm2")
    if has_st:
        vals.append("st: self.st")
    if has_sys:
        vals.append("sreg: self.sreg")
    if has_str:
        vals += ["seg: self.seg", "asize: self.asize"]
    if has_mask:
        vals += ["mask: self.mask", "merge: self.merge"]
    if has_zero:
        vals.append("zero: self.zero")
    if has_rc:
        vals.append("rc: self.rc")
    if has_dfv:
        vals.append("dfv: Some(self.dfv)")
    if len(rows) > 1:
        vals.append("enc: self.enc")
    if gw:
        vals.append("width: self.width")
    lines.append("        let v = Vals { %s, ..Vals::default() };" % ", ".join(vals) if vals else "        let v = Vals::default();")
    lines.append('        args(ROLES, FLAGS, &v, ssa, "%s")' % full)
    lines.append("    }")
    lines.append("")
    lines.append("    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {")
    bind_at = len(lines)
    if ul:
        lines.append("        let mut u = v.uses.iter().copied();")
    if defs or idefs or kwb:
        lines.append("        let mut t = v.defs.iter();")
    fields = []
    for j in range(len(uses)):
        fields.append("src%d: u.next().unwrap_or_default()" % (j + 1))
    for x in iuses:
        fields.append("%s: u.next().unwrap_or_default()" % IMPLICIT[x][2])
    if fread:
        fields.append("flags: u.next().unwrap_or_default()")
    if has_mem:
        fields += ["base: v.mem.base", "index: v.mem.index", "addr: v.mem.addr()"]
        if has_bcst:
            fields.append("bcst: v.bcst")
        if ambiguous:
            fields.append("msize: v.msize")
    if has_imm:
        fields.append("imm: v.imm")
    if "Imm2" in roles:
        fields.append("imm2: v.imm2")
    if has_st:
        fields.append("st: v.st")
    if has_sys:
        fields.append("sreg: v.sreg")
    if has_str:
        fields += ["seg: v.seg", "asize: v.asize"]
    if has_mask:
        fields += ["mask: v.mask", "merge: v.merge"]
    if has_zero:
        fields.append("zero: v.zero")
    if has_rc:
        fields.append("rc: v.rc")
    if has_dfv:
        fields.append("dfv: v.dfv.unwrap_or(0)")
    if len(rows) > 1:
        fields.append("enc: v.enc")
    for j, ty in enumerate(defs):
        fields.append("%s: t.next().and_then(|x| %s::from_type(x).ok()).unwrap_or_default()" % ("dst" if j == 0 else "dst%d" % (j + 1), ty))
    for x, t in zip(idefs, idef_tys):
        fields.append("%s_out: t.next().and_then(|x| %s::from_type(x).ok()).unwrap_or_default()" % (IMPLICIT[x][2], t))
    if fwrite:
        fields.append("eflags: Eflags")
    if kwb:
        fields.append("mask_out: t.next().and_then(|x| Kreg::from_type(x).ok()).unwrap_or_default()")
    # 字段都不取读到的值（只写条件标志的 `clac`）：不绑 `v`
    uses_v = ul or defs or idefs or any("v." in f for f in fields)
    lines.insert(bind_at, '        %sbind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "%s")?;' % ("let v = " if uses_v else "", full))
    lines.append("        Ok(Self { %s, ..Self::default() })" % ", ".join(fields) if fields else "        Ok(Self::default())")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n", ident


# 注册函数每份的 op 数（见 main 里注册的生成）
REGISTER_CHUNK = 64


# 通用寄存器按编号的名字（按宽度合并的 op 里隐式读写的通用寄存器这样命名，不再 al / ax / eax / rax 各一套）
GPR_NAMES = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"]
WIDTH = {8: "OpWidth::W8", 16: "OpWidth::W16", 32: "OpWidth::W32", 64: "OpWidth::W64"}


def wide_name(x):
    """按宽度合并的 op 里隐式读写的寄存器 `x` 的字段名"""
    kind, n, nm = IMPLICIT[x]
    return GPR_NAMES[n] if kind.startswith("Opnd::R") else nm


def wide_regs(y):
    """一行里能区分宽度的操作数：寄存器种类与位宽、内存宽度（立即数的位宽不在 IR 里）"""
    return (tuple((k, v) for _, k, v in y["ops"] if k not in ("M", "I")), y["mem"], y["bc"][0] if y["bc"] else None)


# 只靠机器模式区分的一对（SPEC 12.23 J24）：两个宽度的编码相同，只差隐式地址寄存器 eax / rax（或 32 位那行 N.E.）。
# IR 里是同一个 op（名字不带位宽），结构体按模式两个，各模式只注册自己那个（同 riscv 按 XLEN 注册，见 `X86Mode::mode_ops`）
MODE_SPLIT = {"invlpgb", "vmrun", "vmload", "vmsave", "monitor", "monitorx", "clzero", "invlpga", "pvalidate", "maskmovdqu_rr", "maskmovq_rr", "leave"}


# 累加器 + 立即数的行并进 `_ri` 的 ALU 助记符（J26：原来手写的 alu.rs 就这样）
ALU_ACC = {"add", "adc", "and", "cmp", "or", "sbb", "sub", "xor", "test"}


# J23 试点（SPEC 12.23）：先只把这些助记符按宽度拆开的族合成一个 op，量过 release 编译时间与产物再扩到全部；None 为全部合并
WIDE_PILOT = {"add", "sub"}


def wide_unfit(name, members, taken, ops):
    """按宽度拆开的一族不能合成一个 op 的原因；能合时为 None"""
    if name in taken or name in ops:
        return "与已有 op 重名"
    if any(rows is None for _, rows in members):
        return "有的宽度没生成"
    rows = [y for _, ys in members for y in ys]
    first = rows[0]
    if len({(y["flags"][0], y["flags"][1], y["kwb"]) for y in rows}) != 1:
        return "读写条件标志随宽度不同"
    if any(r.startswith(("Str", "Sys")) or r in ("KPair", "St") for y in rows for r in y["roles"]):
        return "有串指令 / 系统寄存器 / x87 栈 / 掩码对的位置"
    if first["mn"] in ("call", "ret") and any(y.get("call") or y.get("ret") for y in rows):
        return "近调用 / 近返回"
    if len({tuple(k for _, k, _ in y["ops"]) for y in rows}) != 1:
        return "操作数种类随宽度不同"
    if len({y["n"] for y in rows if y["esc"] == "EncEVEX" and y["mem_form"]}) > 1:
        return "EVEX 压缩位移的 N 随宽度不同"
    # 同一宽度里同一个寄存器隐式读或写两次（8 位 `mul` 写 al 又写 ax）：按编号命名会重名
    for _, ys in members:
        for xs in (ys[0]["flags"][2], ys[0]["flags"][3]):
            names = [wide_name(x) for x in xs]
            if len(names) != len(set(names)):
                return "同一宽度里同一寄存器隐式读写两次"
    defs = {tuple(r in ("Def", "Tied") for r in ys[0]["roles"]) for _, ys in members}
    if len(defs) != 1:
        return "结果个数随宽度不同"
    # 各宽度的行须由操作数分得开（地址宽 / 模式区分的归 J24）
    seen = {}
    for b, ys in members:
        for y in ys:
            k = wide_regs(y)
            if seen.setdefault(k, b) != b:
                return "各宽度的操作数写法一样（按模式区分，归 J24）"
    if len(rows) > 127:
        return "行太多"
    return None


def rust_op_wide(name, members):
    """按宽度合并的 op 的源文件：`members` 为（位宽，各行）；角色、隐式读写、字段随宽度，属性 `width` 选"""
    rows = [y for _, ys in members for y in ys]
    row_width = [b for b, ys in members for _ in ys]
    first = rows[0]
    fread, fwrite = first["flags"][0], first["flags"][1]
    kwb = first["kwb"]
    ident = camel(name)
    full = "x86." + name
    widths = [b for b, _ in members]
    every = len(widths) == 4
    has_mask = any(y["deco"] & 1 for y in rows)
    has_zero = any(y["deco"] & 2 for y in rows)
    has_rc = any(y["deco"] & 12 for y in rows)
    has_dfv = any(y.get("dfv") for y in rows)
    roles0 = members[0][1][0]["roles"]
    has_mem = "Mem" in roles0
    has_bcst = any(y["bc"] for y in rows)
    has_imm = "Imm" in roles0
    seen = {}
    ambiguous = False
    for y in rows:
        regs = tuple((k, v) for _, k, v in y["ops"] if k not in ("M", "I"))
        sizes = (y["mem"], y["bc"][0] if y["bc"] else None)
        if regs in seen and seen[regs] != sizes:
            ambiguous = True
        seen[regs] = sizes
    # 各宽度：角色、隐式读写
    per = []
    for b, ys in members:
        y0 = ys[0]
        per.append({"bits": b, "roles": y0["roles"], "iuses": y0["flags"][2], "idefs": y0["flags"][3], "ops": y0["ops"]})
    npos = len(first["ops"])
    # 显式读：按操作数位置命名（`src<位置>`）；只在部分宽度读的（16 位部分写的旧值）是 Option
    use_pos = []
    for i in range(npos):
        has = [p["roles"][i] in ("Use", "Tied") for p in per]
        if any(has):
            use_pos.append((i, not all(has)))
    defs = []
    for i, (role, (_, k, _)) in enumerate(zip(roles0, first["ops"])):
        if role in ("Def", "Tied"):
            defs.append({"V": "Vreg", "K": "Kreg", "R": "Gpr", "X": "Mmx", "U": "Tmm"}.get(k))
    ity = {"R": "Gpr", "V": "Vreg", "X": "X87", "T": "Tmm", "M": "Mmx"}
    # 隐式读写：按寄存器（编号）合并各宽度，按首次出现排；不是每个宽度都有的为 Option
    def union(key):
        names, tys = [], {}
        for p in per:
            for x in p[key]:
                nm = wide_name(x)
                if nm not in names:
                    names.append(nm)
                    tys[nm] = ity[IMPLICIT[x][0][6]]
        opt = {nm: not all(nm in [wide_name(x) for x in p[key]] for p in per) for nm in names}
        return names, tys, opt
    iu, _, iu_opt = union("iuses")
    idn, idty, id_opt = union("idefs")
    optional = (2 if has_mem else 0) + (2 if has_mask else 0) + sum(1 for _, o in use_pos if o) + sum(1 for nm in iu if iu_opt[nm])
    opt_results = sum(1 for nm in idn if id_opt[nm])
    mcfmt = " | ".join(y["col"] + ("" if y["en"] == first["en"] else " (%s)" % y["en"]) for y in rows)
    asmfmt = " | ".join(asm_col(y) for y in rows)
    lines = []
    lines.append("//! `%s`：`%s`（%s；%s 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。" % (full, first["mn"], "、".join({"r": "寄存器", "k": "掩码寄存器", "g": "通用寄存器", "m": "内存", "i": "立即数", "f": "写死的操作数", "x": "MMX 寄存器", "t": "tile 寄存器"}[c] for c in (name.rsplit("_", 1)[1] if "_" in name else "")) or "无操作数", " / ".join(str(b) for b in widths)))
    lines.append("")
    lines.append("use alloc::format;")
    lines.append("use alloc::vec;")
    lines.append("")
    # 只在部分宽度才有的隐式结果是 `Option<Type>`（宏的寄存器类型结果只能是单个）
    any_opt_res = any(id_opt[nm] for nm in idn)
    ctx_items = (["Type"] if any_opt_res else []) + (["ValueId"] if use_pos or has_mem or has_mask or fread or iu else [])
    if ctx_items:
        lines.append("use mlircontext::%s;" % (ctx_items[0] if len(ctx_items) == 1 else "{%s}" % ", ".join(ctx_items)))
        lines.append("")
    tys = sorted(set(t for t in defs if t) | set(idty.values()) | ({"Eflags"} if fwrite else set()) | ({"Kreg"} if kwb else set()))
    if "Gpr" in tys or "Eflags" in tys or "X87" in tys:
        lines.append("use super::super::reg::{%s};" % ", ".join(t for t in ("Eflags", "Gpr", "X87") if t in tys))
    for t in tys:
        if t in ("Vreg", "Kreg", "Mmx", "Tmm"):
            lines.append("use super::super::vreg::%s;" % t)
    if has_mem:
        lines.append("use super::super::mem::{Addr, Mem};")
    sdm_items = ["Args", "Decoded", "EncVariant", "SdmInsn", "Track"]
    if has_rc:
        sdm_items.append("Rc")
    if any(p["iuses"] or p["idefs"] for p in per):
        sdm_items.append("Opnd")
    lines.append("use super::super::sdm::{%s};" % ", ".join(sorted(sdm_items, key=lambda s: (s[0].islower(), s))))
    lines.append("use super::super::vinsn::{Flags, OpWidth, Role, Vals, args, bind};")
    crate_items = ["ParseError", "PrintError", "SsaCfg", "mlir"]
    if defs or fwrite or idn or kwb:
        crate_items.insert(2, "Reg")
    lines.append("use crate::{%s};" % ", ".join(crate_items))
    lines.append("")
    lines.append("/// `%s`" % first["mn"])
    lines.append("#[mlir::op(")
    lines.append('    "%s",' % full)
    lines.append("    generic_only,")
    lines.append('    mcfmt = "%s",' % mcfmt)
    lines.append('    asmfmt = "%s",' % asmfmt)
    ns = {y["n"] for y in rows if y["esc"] == "EncEVEX" and y["mem_form"]}
    disp8n = ns.pop() if len(ns) == 1 and 0 not in ns else 0
    traits = (["AttrSizedOperandSegments"] if optional >= 2 else []) + (["AttrSizedResultSegments"] if opt_results >= 2 else []) + (["IsTerminator"] if any(y.get("term") for y in rows) else [])
    lines.append('    op_en = "%s"%s' % (first["en"], "," if traits or disp8n else ""))
    if disp8n:
        lines.append('    disp8n = "%d"%s' % (disp8n, "," if traits else ""))
    if traits:
        lines.append("    traits(%s)" % ", ".join(traits))
    lines.append(")]")
    lines.append("#[derive(PartialEq)]")
    lines.append("pub struct %s {" % ident)
    for i, opt in use_pos:
        lines.append("    /// 第 %d 个操作数（读%s）" % (i + 1, "；只在部分写的宽度读旧值" if opt else ""))
        lines.append("    pub src%d: %s," % (i + 1, "Option<ValueId>" if opt else "ValueId"))
    for nm in iu:
        lines += ["    /// 隐式读的 `%s`（按宽度取低位%s）" % (nm, "；只在部分宽度" if iu_opt[nm] else ""), "    pub %s: %s," % (nm, "Option<ValueId>" if iu_opt[nm] else "ValueId")]
    if fread:
        lines += ["    /// 读的条件标志", "    pub flags: ValueId,"]
    if has_mem:
        lines += ["    /// 内存操作数的基址", "    pub base: Option<ValueId>,", "    /// 内存操作数的变址", "    pub index: Option<ValueId>,"]
    if has_mask:
        lines += ["    /// 写掩码（`!x86.k`）", "    pub mask: Option<ValueId>,", "    /// 合并掩码时目的寄存器的旧值", "    pub merge: Option<ValueId>,"]
    if has_mem:
        lines += ["    /// 内存操作数的倍数、位移等", "    #[attr]", "    pub addr: Addr,"]
        if has_bcst:
            lines += ["    /// 内存操作数广播（`{1toN}`）", "    #[attr]", "    pub bcst: bool,"]
        if ambiguous:
            lines += ["    /// 内存宽度（字节；0：由寄存器定）", "    #[attr]", "    pub msize: u16,"]
    if has_imm:
        lines += ["    /// 立即数", "    #[attr]", "    pub imm: i64,"]
    if "Imm2" in roles0:
        lines += ["    /// 第二个立即数", "    #[attr]", "    pub imm2: i64,"]
    if has_zero:
        lines += ["    /// `{z}`：没选中的元素清零", "    #[attr]", "    pub zero: bool,"]
    if has_rc:
        lines += ["    /// 嵌入舍入 / `{sae}`", "    #[attr]", "    pub rc: Rc,"]
    if has_dfv:
        lines += ["    /// 条件不成立时写的标志 `{dfv=..}`：OF SF ZF CF 依次第 3..0 位", "    #[attr]", "    pub dfv: u8,"]
    lines += ["    /// 编码变体（0：最短）", "    #[attr]", "    pub enc: EncVariant,"]
    lines += ["    /// 操作宽度（%s 位）" % " / ".join(str(b) for b in widths), "    #[attr]", "    pub width: OpWidth,"]
    for j, t in enumerate(defs):
        lines += ["    /// 结果寄存器", "    #[dtype]", "    pub %s: %s," % ("dst" if j == 0 else "dst%d" % (j + 1), t)]
    for nm in idn:
        lines += ["    /// 隐式写的 `%s`%s" % (nm, "（只在部分宽度；类型是那个宽度的 `%s`）" % idty[nm] if id_opt[nm] else ""), "    #[dtype]", "    pub %s_out: %s," % (nm, "Option<Type<'static>>" if id_opt[nm] else idty[nm])]
    if fwrite:
        lines += ["    /// 条件标志结果", "    #[dtype]", "    pub eflags: Eflags,"]
    if kwb:
        lines += ["    /// 改写后的写掩码（完成的元素清零）", "    #[dtype]", "    pub mask_out: Kreg,"]
    lines.append("}")
    lines.append("")
    fx = lambda xs: "&[%s]" % ", ".join("(%s, %d)" % IMPLICIT[x][:2] for x in xs)
    lines.append("/// 各宽度的角色与隐式读写")
    lines.append("fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {")
    lines.append("    match w {")
    for p in per:
        lines.append("        %s => Some((&[%s], Flags { read: %s, write: %s, uses: %s, defs: %s, kwb: %s }))," % (WIDTH[p["bits"]], ", ".join("Role::" + r for r in p["roles"]), "true" if fread else "false", "true" if fwrite else "false", fx(p["iuses"]), fx(p["idefs"]), "true" if kwb else "false"))
    if not every:
        lines.append("        _ => None,")
    lines.append("    }")
    lines.append("}")
    lines.append("")
    lines.append("/// 各行（`mcfmt` 的次序）的宽度")
    lines.append("const ROW_WIDTH: &[OpWidth] = &[%s];" % ", ".join(WIDTH[b] for b in row_width))
    lines.append("")
    # 某宽度下的读 / 结果（按那个宽度的次序）
    def uses_of(p, read):
        out = []
        for i, opt in use_pos:
            if p["roles"][i] in ("Use", "Tied"):
                out.append(read("src%d" % (i + 1), opt))
        for x in p["iuses"]:
            nm = wide_name(x)
            out.append(read(nm, iu_opt[nm]))
        if fread:
            out.append(read("flags", False))
        return out
    def defs_of(p, res):
        out = [res("dst" if j == 0 else "dst%d" % (j + 1), t, False) for j, t in enumerate(defs)]
        for x in p["idefs"]:
            nm = wide_name(x)
            out.append(res(nm + "_out", idty[nm], id_opt[nm]))
        if fwrite:
            out.append("eflags")
        if kwb:
            out.append(res("mask_out", "Kreg", False))
        return out
    common = []
    if has_mem:
        common.append("mem: Mem::of(self.base, self.index, &self.addr)")
        if has_bcst:
            common.append("bcst: self.bcst")
        if ambiguous:
            common.append("msize: self.msize")
    if has_imm:
        common.append("imm: self.imm")
    if "Imm2" in roles0:
        common.append("imm2: self.imm2")
    if has_mask:
        common += ["mask: self.mask", "merge: self.merge"]
    if has_zero:
        common.append("zero: self.zero")
    if has_rc:
        common.append("rc: self.rc")
    if has_dfv:
        common.append("dfv: Some(self.dfv)")
    common.append("enc: self.enc")
    lines.append("impl<'a> SdmInsn<'a> for %s {" % ident)
    lines.append("    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {")
    lines.append('        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("%s：没有 {} 位的形式", self.width.bits()))) };' % full)
    lines.append("        let (defs, uses) = match self.width {")
    for p in per:
        dl = [("self.eflags.to_type()" if d == "eflags" else d) for d in defs_of(p, lambda f, t, o: "self.%s.clone().unwrap_or_else(|| %s::default().to_type())" % (f, t) if o else "self.%s.to_type()" % f)]
        ul = uses_of(p, lambda f, o: "self.%s%s" % (f, ".unwrap_or_default()" if o else ""))
        lines.append("            %s => (vec![%s], vec![%s])," % (WIDTH[p["bits"]], ", ".join(dl), ", ".join(ul)))
    if not every:
        lines.append("            _ => (vec![], vec![]),")
    lines.append("        };")
    lines.append("        let v = Vals { defs, uses, %s, ..Vals::default() };" % ", ".join(common))
    lines.append('        args(roles, flags, &v, ssa, "%s")' % full)
    lines.append("    }")
    lines.append("")
    lines.append("    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {")
    lines.append("        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();")
    lines.append('        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("%s：没有 {} 位的形式", w.bits()))) };' % full)
    lines.append('        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "%s")?;' % full)
    if any(uses_of(q, lambda f, o: f) for q in per):
        lines.append("        let mut u = v.uses.iter().copied();")
    if defs or idn or kwb:
        lines.append("        let mut t = v.defs.iter();")
    cf = []
    if has_mem:
        cf += ["base: v.mem.base", "index: v.mem.index", "addr: v.mem.addr()"]
        if has_bcst:
            cf.append("bcst: v.bcst")
        if ambiguous:
            cf.append("msize: v.msize")
    if has_imm:
        cf.append("imm: v.imm")
    if "Imm2" in roles0:
        cf.append("imm2: v.imm2")
    if has_mask:
        cf += ["mask: v.mask", "merge: v.merge"]
    if has_zero:
        cf.append("zero: v.zero")
    if has_rc:
        cf.append("rc: v.rc")
    if has_dfv:
        cf.append("dfv: v.dfv.unwrap_or(0)")
    cf += ["enc: v.enc", "width: w"]
    lines.append("        Ok(match w {")
    for p in per:
        fs = uses_of(p, lambda f, o: "%s: %s" % (f, "u.next()" if o else "u.next().unwrap_or_default()"))
        fs += cf
        for d in defs_of(p, lambda f, t, o: "%s: t.next().cloned()" % f if o else "%s: t.next().and_then(|x| %s::from_type(x).ok()).unwrap_or_default()" % (f, t)):
            fs.append("eflags: Eflags" if d == "eflags" else d)
        lines.append("            %s => Self { %s, ..Self::default() }," % (WIDTH[p["bits"]], ", ".join(fs)))
    if not every:
        lines.append("            _ => Self::default(),")
    lines.append("        })")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n", ident


# J26：顶层手写的 ALU 一族（经 alu.rs 的 Fields 影子结构体）改由生成器出，生成时不再当作"已有"
J26_GEN = {"adc_mi", "adc_mr", "adc_ri", "adc_rm", "adc_rr", "add_mi", "add_mr", "add_ri", "add_rm", "add_rr", "and_mi", "and_mr", "and_ri", "and_rm", "and_rr", "cmp_mi", "cmp_mr", "cmp_ri", "cmp_rm", "cmp_rr", "lea", "or_mi", "or_mr", "or_ri", "or_rm", "or_rr", "sbb_mi", "sbb_mr", "sbb_ri", "sbb_rm", "sbb_rr", "sub_mi", "sub_mr", "sub_ri", "sub_rm", "sub_rr", "test_mi", "test_mr", "test_ri", "test_rr", "xor_mi", "xor_mr", "xor_ri", "xor_rm", "xor_rr"}


def existing_names():
    names = set()
    for f in os.listdir(X86):
        if f.endswith(".rs"):
            for m in re.finditer(r'#\[mlir::op\(\s*"x86\.([a-z0-9_.]+)"', open(os.path.join(X86, f)).read()):
                names.add(m.group(1))
    return names - J26_GEN


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    ap.add_argument("--only", help="只生成这些助记符（逗号分隔）")
    ap.add_argument("--dry", action="store_true")
    ap.add_argument("--out", help="写到这个目录（缺省为方言的 simd/）")
    a = ap.parse_args()
    path = a.json or tblgen_json()
    only = set(a.only.split(",")) if a.only else None
    rows = []
    alias = aliases(path)
    for r in load(path):
        x = row_of(r)
        if x and (only is None or x["mn"] in only):
            rows.append(x)
            # 没有操作数的指令的别名：另一种写法的行，编码一样（读回时取前面的原名）
            for al in alias.get(r["name"], []):
                if not x["ops"] and isinstance(al, str):
                    rows.append(dict(x, asm_mn=al, name=x["name"] + "_" + al))
                # 立即数写死的别名：只有一个 ib 操作数的行，ib 换成那个字节，成了没有操作数的另一个 op
                elif isinstance(al, tuple) and x["en"] == "I" and " ib" in x["col"]:
                    col = x["col"].replace(" ib", " %02X" % (al[1] & 0xFF), 1)
                    rows.append(dict(x, mn=al[0], col=col, en="ZO", ops=[], roles=[], name=x["name"] + "_" + al[0]))
            # 串指令另有 `rep`（F3）/ `repne`（F2）的写法（SDM 的 `REP MOVS`），llvm-mc 对哪条都接受
            if "S" in x["en"]:
                for pre, b in (("rep", "F3"), ("repne", "F2")):
                    rows.append(dict(x, col=b + " " + x["col"], rep=pre, name=x["name"] + "_" + pre))
            # 可加锁的指令（目的是内存）：另有 `lock`（F0）的写法；编码取行时更长、排在后面，读入时记成 `enc`
            if x["mn"] in LOCKABLE and x["en"].startswith("M") and x["esc"] == "EncNormal":
                rows.append(dict(x, col="F0 " + x["col"], rep="lock", name=x["name"] + "_lock"))
            # 64 位模式里 `pushf` / `popf` 即 `pushfq` / `popfq`（llvm-mc 的别名）；16 位的那条只在 32 位模式
            # 间接调用 / 跳转另有 `notrack`（3E，CET 不查落点）的写法
            if r["name"] in ("CALL16m", "CALL16r", "CALL32m", "CALL32r", "CALL64m", "CALL64r", "JMP16m", "JMP16r", "JMP32m", "JMP32r", "JMP64m", "JMP64r"):
                rows.append(dict(x, col="3E " + x["col"], rep="notrack", name=x["name"] + "_notrack"))
            # 32 位远调用 / 远跳转的内存形式也写 `lcall` / `ljmp`
            if x["name"] in ("FARCALL32m", "FARJMP32m"):
                rows.append(dict(x, mn="l" + x["mn"], alt=False, name=x["name"] + "_l"))
            if x["mn"] in ("pushfq", "popfq"):
                rows.append(dict(x, asm_mn=x["mn"][:-1], name=x["name"] + "_alias"))
            if x["mn"] in ("pushf", "popf"):
                x["col"] += " N.E."
    # 累加器 + 立即数（`add eax, imm32` 的 `05 id`，Op/En `I`）并进同助记符的 `_ri`：寄存器位置是累加器才用这行（宏的 Acc 位置），
    # 编码比 `81 /0 id` 短一字节，同 LLVM 优先取它。操作数、角色、隐式读写照 `_ri` 那行（累加器是显式的寄存器，不再隐式读写）
    acc = {"al": 8, "ax": 16, "eax": 32, "rax": 64}
    ri_of = {}
    for x in rows:
        if x["mn"] in ALU_ACC and [k for _, k, _ in x["ops"]] == ["R", "I"] and x["roles"][1] == "Imm":
            ri_of.setdefault((x["mn"], bool(x.get("nf")), x["force"], x["ops"][0][2]), x)
    for x in rows:
        if x["mn"] in ALU_ACC and [k for _, k, _ in x["ops"]] == ["F", "I"] and x["ops"][0][2] in acc:
            y = ri_of.get((x["mn"], bool(x.get("nf")), x["force"], acc[x["ops"][0][2]]))
            if y:
                x.update(ops=y["ops"], roles=y["roles"], flags=y["flags"])
    groups = {}
    for x in rows:
        shape = "".join({"Mem": "m", "Imm": "i", "Imm2": "i", "Fixed": "f", "St": "s", "Sys(0)": "y", "Sys(1)": "c", "Sys(2)": "d", "Str(0)": "q", "Str(1)": "q"}.get(role, "r") for role in x["roles"])
        # `{nf}` 的（不写标志）与 `{evex}` 强制的提升形式各成一个 op（`add_nf_rr`、`add_evex_rr`）
        key = x["mn"] + ("_nf" if x.get("nf") else "") + ("_evex" if x["force"] and x["esc"] == "EncEVEX" else "")
        groups.setdefault((key, shape), []).append(x)
    # 同一位置寄存器种类不一（`vcmpps` 的结果 VEX 为 xmm、EVEX 为 k）：按种类拆开，k 写 `k`、通用寄存器写 `g`
    split = {}
    for (mn, shape), xs in groups.items():
        sigs = {tuple(k for _, k, _ in x["ops"]) for x in xs}
        if len(sigs) == 1:
            split[(mn, shape)] = xs
            continue
        for x in xs:
            sig = "".join({"K": "k", "R": "g", "X": "x", "U": "t"}.get(k, c) for c, (_, k, _) in zip(shape, x["ops"]))
            split.setdefault((mn, sig), []).append(x)
    groups = split
    # 隐式读写的寄存器或角色随位宽不同（`mul` 8 位读 al、32 位读 eax；16 位结果是部分写）：按位宽拆开，名字后缀位宽；
    # 拆开的一族之后能合并的再合成一个带宽度属性的 op（`wide`：族 → 各宽度）
    split = {}
    wide = {}
    for (mn, shape), xs in groups.items():
        if len({(x["flags"], tuple(x["roles"])) for x in xs}) == 1:
            split[(mn, shape)] = xs
            continue
        for x in xs:
            lit = {"al": 8, "ax": 16, "eax": 32, "rax": 64}
            imp = [int(IMPLICIT[r][0][8:-1]) for r in x["flags"][2] + x["flags"][3] if IMPLICIT[r][0].startswith("Opnd::R")]
            bits = max([v for _, k, v in x["ops"] if k == "R"] + [v * 8 for _, k, v in x["ops"] if k == "M" and v] + [lit.get(v, 0) for _, k, v in x["ops"] if k == "F"] + [0]) or max(imp + [0])
            split.setdefault((mn, "%s%d" % (shape, bits)), []).append(x)
            wide.setdefault((mn, shape), set()).add(bits)
    groups = split
    taken = existing_names()
    ops = {}
    skipped = []
    for (mn, shape), xs in sorted(groups.items()):
        name = "%s_%s" % (mn, shape) if shape else mn
        # 按位宽拆开的（`mov_ri32`）与手写的 op（`mov_ri`）同形式也算重名
        # 累加器 + 立即数（`add eax, imm32`）：手写的 ALU op（`add_ri`）已含 Op/En `I` 的行，且按 LLVM 优先取 imm8 的行
        if name in taken or name.rstrip("0123456789") in taken or (shape.startswith("fi") and mn + "_ri" in taken):
            skipped.append((name, "与已有 op 重名"))
            continue
        merged = merge_rows(xs)
        if len({tuple(y["roles"]) for y in merged}) != 1 or len({y["flags"] for y in merged}) != 1:
            skipped.append((name, "角色不一致"))
            continue
        if len({tuple(k for _, k, _ in y["ops"]) for y in merged}) != 1 or any(len({(k, v) for y in merged for _, k, v in [y["ops"][i]] if k != "V"}) > 1 for i in range(len(merged[0]["ops"]))):
            # 同一位置的种类须一致（向量宽度可变，通用寄存器位宽可变）
            kinds = [{y["ops"][i][1] for y in merged} for i in range(len(merged[0]["ops"]))]
            if any(len(k) > 1 for k in kinds):
                skipped.append((name, "同一位置种类不一致"))
                continue
        # 常规写法在前：先 VEX、再 EVEX、传统；同类里 _REV / 只解码的放后
        order = {"EncNormal": 0, "EncVEX": 1, "EncEVEX": 2}
        lorder = {"128": 0, "256": 1, "512": 2, "LIG": 0}
        merged.sort(key=lambda y: (y["rev"], order[y["esc"]], lorder.get([t for t in y["col"].split() if "." in t][0].split(".")[1], 0) if y["esc"] != "EncNormal" else 0))
        ops[name] = [(None, merged)]
    # 按宽度拆开的一族合成一个 op（SPEC 12.23 J23：宽度是 op 的枚举字段 `width`）：各宽度的行拼起来，角色、隐式读写按宽度选
    kept = []
    for (mn, shape), bits in sorted(wide.items()):
        names = {b: "%s_%s%d" % (mn, shape, b) for b in sorted(bits)}
        name = "%s_%s" % (mn, shape) if shape else mn
        why = wide_unfit(name, [(b, ops.get(n, [(None, None)])[0][1]) for b, n in names.items()], taken, ops)
        if why:
            kept.append((name, why))
            continue
        ops[name] = [(b, ops.pop(n)[0][1]) for b, n in names.items()]
    print("op: %d，行：%d，跳过：%d；按宽度合并 %d 族，留着拆开 %d 族" % (len(ops), sum(len(r) for v in ops.values() for _, r in v), len(skipped), sum(1 for v in ops.values() if v[0][0]), len(kept)), file=sys.stderr)
    for n, why in kept:
        print("  留着拆开 %s：%s" % (n, why), file=sys.stderr)
    for n, why in [x for x in skipped if x[1] != "与已有 op 重名"][:40]:
        print("  跳过 %s：%s" % (n, why), file=sys.stderr)
    if a.dry:
        return
    # 先全部生成好再写，中途出错不留半截
    files = {}
    idents = []
    for name, members in sorted(ops.items()):
        src, ident = rust_op(name, members[0][1]) if members[0][0] is None else rust_op_wide(name, members)
        files[name + ".rs"] = src
        idents.append((name, ident))
    mod = [
        "//! x86 的向量机器 op（SSE / AVX / AVX-512 …）：由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。",
        "//!",
        "//! 一个 op = 一个助记符 + 一种操作数形式（`_rrm`：寄存器、寄存器、内存；`i` 立即数）；不同宽度、VEX / EVEX、",
        "//! 掩码与舍入是同一 op 的不同行 / 属性。编码与汇编都由宏按 SDM 写法生成（`sdm.rs`），字段转换见 `vinsn.rs`。",
        "",
    ]
    for name, _ in idents:
        mod.append("mod %s;" % name)
    mod.append("")
    for name, ident in idents:
        mod.append("pub use %s::%s;" % (name, ident))
    mod.append("")
    mod.append("// 宏生成的代码经 `super::sdm` 找方言共用编码器")
    mod.append("use super::sdm;")
    mod.append("use super::{X86, X86Mode};")
    mod.append("use crate::Dialect;")
    mod.append("")
    # 注册分成每份 REGISTER_CHUNK 个 op 的小函数（#[inline(never)]）：几千个 op 的 register_op / asm / mc 全内联进一个函数时，
    # 单个函数几百 KB（x86::simd::register::<Bits64> 381 KB），release 编译里 LLVM 的选指令与寄存器分配（region split）
    # 对它非线性爆炸，单核 80 分钟以上
    chunks = [idents[i:i + REGISTER_CHUNK] for i in range(0, len(idents), REGISTER_CHUNK)]
    mod.append("/// 注册全部向量机器 op（分成 %d 个小函数，见 `register_part_*`）" % len(chunks))
    mod.append("pub(super) fn register<M: X86Mode>(d: &mut X86<M>) {")
    for k in range(len(chunks)):
        mod.append("    register_part_%d(d);" % k)
    mod.append("}")
    for k, chunk in enumerate(chunks):
        mod.append("")
        mod.append("#[inline(never)]")
        mod.append("fn register_part_%d<M: X86Mode>(d: &mut X86<M>) {" % k)
        for _, ident in chunk:
            mod.append("    d.register_op::<%s>();" % ident)
            mod.append("    d.register_asm::<%s>();" % ident)
            mod.append("    d.register_mc::<%s>();" % ident)
        mod.append("}")
    files["mod.rs"] = "\n".join(mod) + "\n"
    out = a.out or OUT
    os.makedirs(out, exist_ok=True)
    for f in os.listdir(out):
        if f.endswith(".rs") and f not in files:
            os.remove(os.path.join(out, f))
    for f, src in files.items():
        path = os.path.join(out, f)
        if not os.path.exists(path) or open(path).read() != src:
            open(path, "w").write(src)
    groups = {}
    for x in rows:
        shape = "".join({"Mem": "m", "Imm": "i", "Imm2": "i", "Fixed": "f", "St": "s", "Sys(0)": "y", "Sys(1)": "c", "Sys(2)": "d", "Str(0)": "q", "Str(1)": "q"}.get(role, "r") for role in x["roles"])
        # `{nf}` 的（不写标志）与 `{evex}` 强制的提升形式各成一个 op（`add_nf_rr`、`add_evex_rr`）
        key = x["mn"] + ("_nf" if x.get("nf") else "") + ("_evex" if x["force"] and x["esc"] == "EncEVEX" else "")
        groups.setdefault((key, shape), []).append(x)
    # 同一位置寄存器种类不一（`vcmpps` 的结果 VEX 为 xmm、EVEX 为 k）：按种类拆开，k 写 `k`、通用寄存器写 `g`
    split = {}
    for (mn, shape), xs in groups.items():
        sigs = {tuple(k for _, k, _ in x["ops"]) for x in xs}
        if len(sigs) == 1:
            split[(mn, shape)] = xs
            continue
        for x in xs:
            sig = "".join({"K": "k", "R": "g", "X": "x", "U": "t"}.get(k, c) for c, (_, k, _) in zip(shape, x["ops"]))
            split.setdefault((mn, sig), []).append(x)
    groups = split
    # 隐式读写的寄存器或角色随位宽不同（`mul` 8 位读 al、32 位读 eax；16 位结果是部分写）：按位宽拆开，名字后缀位宽；
    # 拆开的一族之后能合并的再合成一个带宽度属性的 op（`wide`：族 → 各宽度）
    split = {}
    wide = {}
    for (mn, shape), xs in groups.items():
        if len({(x["flags"], tuple(x["roles"])) for x in xs}) == 1:
            split[(mn, shape)] = xs
            continue
        for x in xs:
            lit = {"al": 8, "ax": 16, "eax": 32, "rax": 64}
            imp = [int(IMPLICIT[r][0][8:-1]) for r in x["flags"][2] + x["flags"][3] if IMPLICIT[r][0].startswith("Opnd::R")]
            bits = max([v for _, k, v in x["ops"] if k == "R"] + [v * 8 for _, k, v in x["ops"] if k == "M" and v] + [lit.get(v, 0) for _, k, v in x["ops"] if k == "F"] + [0]) or max(imp + [0])
            split.setdefault((mn, "%s%d" % (shape, bits)), []).append(x)
            wide.setdefault((mn, shape), set()).add(bits)
    groups = split
    taken = existing_names()
    ops = {}
    skipped = []
    for (mn, shape), xs in sorted(groups.items()):
        name = "%s_%s" % (mn, shape) if shape else mn
        # 按位宽拆开的（`mov_ri32`）与手写的 op（`mov_ri`）同形式也算重名
        # 累加器 + 立即数（`add eax, imm32`）：手写的 ALU op（`add_ri`）已含 Op/En `I` 的行，且按 LLVM 优先取 imm8 的行
        if name in taken or name.rstrip("0123456789") in taken or (shape.startswith("fi") and mn + "_ri" in taken):
            skipped.append((name, "与已有 op 重名"))
            continue
        merged = merge_rows(xs)
        if len({tuple(y["roles"]) for y in merged}) != 1 or len({y["flags"] for y in merged}) != 1:
            skipped.append((name, "角色不一致"))
            continue
        if len({tuple(k for _, k, _ in y["ops"]) for y in merged}) != 1 or any(len({(k, v) for y in merged for _, k, v in [y["ops"][i]] if k != "V"}) > 1 for i in range(len(merged[0]["ops"]))):
            # 同一位置的种类须一致（向量宽度可变，通用寄存器位宽可变）
            kinds = [{y["ops"][i][1] for y in merged} for i in range(len(merged[0]["ops"]))]
            if any(len(k) > 1 for k in kinds):
                skipped.append((name, "同一位置种类不一致"))
                continue
        # 常规写法在前：先 VEX、再 EVEX、传统；同类里 _REV / 只解码的放后
        order = {"EncNormal": 0, "EncVEX": 1, "EncEVEX": 2}
        lorder = {"128": 0, "256": 1, "512": 2, "LIG": 0}
        merged.sort(key=lambda y: (y["rev"], order[y["esc"]], lorder.get([t for t in y["col"].split() if "." in t][0].split(".")[1], 0) if y["esc"] != "EncNormal" else 0))
        ops[name] = [(None, merged)]
    # 按宽度拆开的一族合成一个 op（SPEC 12.23 J23：宽度是 op 的枚举字段 `width`）：各宽度的行拼起来，角色、隐式读写按宽度选
    kept = []
    # 按模式区分的一对：文件名 → （IR 名，位宽）
    mode_pair = {}
    for (mn, shape), bits in sorted(wide.items()):
        names = {b: "%s_%s%d" % (mn, shape, b) for b in sorted(bits)}
        name = "%s_%s" % (mn, shape) if shape else mn
        if name in MODE_SPLIT:
            why = wide_unfit(name, [(b, ops.get(n, [(None, None)])[0][1]) for b, n in names.items()], taken, ops)
            assert why and "按模式区分" in why and sorted(bits) == [32, 64], (name, why, bits)
            for b, n in names.items():
                mode_pair[n] = (name, b)
            kept.append((name, why))
            continue
        if WIDE_PILOT is not None and mn not in WIDE_PILOT:
            kept.append((name, "J23 试点只合并 %s" % "、".join(sorted(WIDE_PILOT))))
            continue
        why = wide_unfit(name, [(b, ops.get(n, [(None, None)])[0][1]) for b, n in names.items()], taken, ops)
        if why:
            kept.append((name, why))
            continue
        ops[name] = [(b, ops.pop(n)[0][1]) for b, n in names.items()]
    print("op: %d，行：%d，跳过：%d；按宽度合并 %d 族，留着拆开 %d 族" % (len(ops), sum(len(r) for v in ops.values() for _, r in v), len(skipped), sum(1 for v in ops.values() if v[0][0]), len(kept)), file=sys.stderr)
    for n, why in kept:
        print("  留着拆开 %s：%s" % (n, why), file=sys.stderr)
    for n, why in [x for x in skipped if x[1] != "与已有 op 重名"][:40]:
        print("  跳过 %s：%s" % (n, why), file=sys.stderr)
    if a.dry:
        return
    # 先全部生成好再写，中途出错不留半截
    files = {}
    idents = []
    for name, members in sorted(ops.items()):
        src, ident = rust_op(name, members[0][1], mode_pair.get(name, (None,))[0]) if members[0][0] is None else rust_op_wide(name, members)
        files[name + ".rs"] = src
        idents.append((name, ident))
    mod = [
        "//! x86 的向量机器 op（SSE / AVX / AVX-512 …）：由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。",
        "//!",
        "//! 一个 op = 一个助记符 + 一种操作数形式（`_rrm`：寄存器、寄存器、内存；`i` 立即数）；不同宽度、VEX / EVEX、",
        "//! 掩码与舍入是同一 op 的不同行 / 属性。编码与汇编都由宏按 SDM 写法生成（`sdm.rs`），字段转换见 `vinsn.rs`。",
        "",
    ]
    for name, _ in idents:
        mod.append("mod %s;" % name)
    mod.append("")
    for name, ident in idents:
        mod.append("pub use %s::%s;" % (name, ident))
    mod.append("")
    mod.append("// 宏生成的代码经 `super::sdm` 找方言共用编码器")
    mod.append("use super::sdm;")
    mod.append("use super::{X86, X86Mode};")
    mod.append("use crate::Dialect;")
    mod.append("")
    # 注册分成每份 REGISTER_CHUNK 个 op 的小函数（#[inline(never)]）：几千个 op 的 register_op / asm / mc 全内联进一个函数时，
    # 单个函数几百 KB（x86::simd::register::<Bits64> 381 KB），release 编译里 LLVM 的选指令与寄存器分配（region split）
    # 对它非线性爆炸，单核 80 分钟以上
    common = [(n, i) for n, i in idents if n not in mode_pair]
    chunks = [common[i:i + REGISTER_CHUNK] for i in range(0, len(common), REGISTER_CHUNK)]
    mod.append("/// 注册全部向量机器 op（分成 %d 个小函数，见 `register_part_*`；只靠模式区分的一对除外，见 [`register_mode32`] / [`register_mode64`]）" % len(chunks))
    mod.append("pub(super) fn register<M: X86Mode>(d: &mut X86<M>) {")
    for k in range(len(chunks)):
        mod.append("    register_part_%d(d);" % k)
    mod.append("}")
    for k, chunk in enumerate(chunks):
        mod.append("")
        mod.append("#[inline(never)]")
        mod.append("fn register_part_%d<M: X86Mode>(d: &mut X86<M>) {" % k)
        for _, ident in chunk:
            mod.append("    d.register_op::<%s>();" % ident)
            mod.append("    d.register_asm::<%s>();" % ident)
            mod.append("    d.register_sdm::<%s>();" % ident)
        mod.append("}")
    for bits, other in ((32, "16 / 32 位"), (64, "64 位")):
        mod.append("")
        mod.append("/// 只靠模式区分的一对里 %s模式用的那个（隐式地址寄存器 %s）" % (other, "eax" if bits == 32 else "rax"))
        mod.append("pub(super) fn register_mode%d<M: X86Mode>(d: &mut X86<M>) {" % bits)
        for name, ident in idents:
            if mode_pair.get(name, (None, 0))[1] == bits:
                mod.append("    d.register_op::<%s>();" % ident)
                mod.append("    d.register_asm::<%s>();" % ident)
                mod.append("    d.register_sdm::<%s>();" % ident)
        mod.append("}")
    files["mod.rs"] = "\n".join(mod) + "\n"
    out = a.out or OUT
    os.makedirs(out, exist_ok=True)
    for f in os.listdir(out):
        if f.endswith(".rs") and f not in files:
            os.remove(os.path.join(out, f))
    for f, src in files.items():
        path = os.path.join(out, f)
        if not os.path.exists(path) or open(path).read() != src:
            open(path, "w").write(src)


if __name__ == "__main__":
    main()
