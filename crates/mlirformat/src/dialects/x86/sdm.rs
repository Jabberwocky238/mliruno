//! 按 Intel SDM 写法（Opcode 列 + Op/En）编码 / 解码一条传统（非 VEX）指令：`#[mlir::op]` 的 SDM 形式 `mcfmt`
//! 生成的代码调这里。不是 op。
//!
//! - 宏在编译期把 `mcfmt = "8: 10 /r | 16: 66 11 /r | 32: 11 /r | 64: REX.W 11 /r", op_en = "MR"` 解析成 [`Row`] 表
//!   （op 的关联常量 `SDM`）与 `MATCH`，生成的 `MCPrint` / `MCParse` 调 [`encode`] / [`decode`]；
//!   op 的字段与按 Op/En 排好的操作数之间的转换由 op 实现 [`SdmOp`]（各族共用的辅助函数）。
//! - 一个 op 可以有多行（不同位宽、不同编码）：编码时在合用的行里取最短的（一样长取先写的，同 llvm-mc），
//!   [`Args::row`] 可强制某一行（op 的 `enc` 属性），机器码逐字节读回。
//! - 只做 64 位模式、64 位寻址（不出 67 前缀）；多余的 REX 不接受（读回要逐字节一致）。
//! - VEX / EVEX 行（`VEX.256.66.0F.WIG 58 /r`、`EVEX.512.0F.W0 58 /r`）由 [`Raw`] 编码；EVEX 的掩码 `{k}{z}`、
//!   嵌入舍入 `{er}` / `{sae}`、广播 `m32bcst` 与 disp8*N 都在这里（N 取内存操作数的字节数，广播时取元素的字节数）。
//! - 行可带 SDM 的 Instruction 列（[`Row::ops`]，宏的 SDM 形式 `asmfmt`）：汇编读写也在这里（[`asm_parse`]、
//!   [`asm_print`]），读到的结果与机器码解码相同（[`Decoded`]），op 只管字段与物理操作数之间的转换。

use alloc::format;
use alloc::vec::Vec;

use mlircontext::BlockId;

use alloc::string::String;
use mlircontext::{Type, ValueId};

use super::common::asm_int;
use super::enc::{MemPhys, Rm, imm as read_imm, modrm, write_modrm};
use super::fixups::{PLT32, REL8, REL16, REL32};
use super::mem::{Disp, Mem, SEGS, asm_disp_hint};
use super::reg::{Gpr, Size};
use super::symbol::Symbol;
use super::vex::{Raw, decode as vex_decode};
use super::vreg::{Kreg, Mmx, Tmm, Vreg};
use mlircontext::Context;

pub(super) use super::sdm_parse::{SdmSrc, SdmTable};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Reg, SsaCfg, Target};

/// ModRM.reg 字段：`/r`（寄存器操作数）或 `/digit`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RegField {
    None,
    R,
    Digit(u8),
}

/// 加在最后一个 opcode 字节上的：`+rb` / `+rw` / `+rd` / `+ro`（寄存器编号低 3 位，高位进 REX.B）、`+cc`（条件码）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Plus {
    None,
    R,
    Cc,
}

/// 立即数 / 位移：`ib` `iw` `id` `io`、`cb` `cd`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ImmKind {
    None,
    Ib,
    Iw,
    Id,
    Io,
    Cb,
    Cd,
    /// 两个立即数（`enter` 的 `iw ib`）：第二个在 [`Slot::Imm2`]
    IwIb,
    /// 两个立即数（`extrq` 的 `ib ib`）
    IbIb,
    /// 远调用 / 远跳转的偏移、段（`lcall` 的 `iw iw` / `id iw`）
    IwIw,
    IdIw,
}

impl ImmKind {
    /// 第二个立即数（[`Slot::Imm2`]）的字节数（0：没有）
    const fn len2(self) -> usize {
        match self {
            Self::IwIb | Self::IbIb => 1,
            Self::IwIw | Self::IdIw => 2,
            _ => 0,
        }
    }

    const fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Ib | Self::Cb => 1,
            Self::Iw | Self::IbIb => 2,
            Self::IwIb => 3,
            Self::IwIw => 4,
            Self::IdIw => 6,
            Self::Id | Self::Cd => 4,
            Self::Io => 8,
        }
    }
}

/// Op/En 里一个操作数的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    /// ModRM.reg（`R`）
    Reg,
    /// ModRM.r/m（`M`）：寄存器或内存
    Rm,
    /// opcode 低 3 位（`O`）
    Opc,
    /// 隐含的 al / ax / eax / rax（ALU 表的 `I`）
    Acc,
    /// 立即数（`I`）
    Imm,
    /// 第二个立即数（Op/En 的第二个 `I`；行的 `iw ib` / `ib ib`），1 字节
    Imm2,
    /// 相对位移（`D`）
    Rel,
    /// VEX / EVEX 的 vvvv（`V`）
    V,
    /// imm8 的高 4 位里的寄存器（`L`，Opcode 列的 `/is4`）
    Is4,
    /// 汇编里写死的操作数（`F`，Instruction 列的 `<cl>`、`<xmm0>`、`<1>`）：不编码，读写由 op 的隐式操作数记
    Fixed,
    /// 串指令的内存操作数（`S`，Instruction 列的 `srcidx8` / `dstidx8` 等：`byte ptr [rsi]` / `byte ptr es:[rdi]`）：
    /// 不编码，地址宽度编成 `67`、源的段超越编成段前缀
    Str,
    /// 绝对地址 moffs（`A`，SDM 的 FD / TD；`mov eax, dword ptr [addr]` 的 `A1`）：地址紧跟 opcode，长度是行的 `id` / `io`
    Moffs,
}

/// 编码方式（Opcode 列的开头）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Esc {
    Legacy,
    Vex,
    Evex,
}

/// VEX / EVEX 行的 `VEX.L.pp.map.W`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Vx {
    pub(super) esc: Esc,
    /// 向量长度 0 / 1 / 2（128 / 256 / 512）；`LIG` 为 `None`（编成 0）
    pub(super) l: Option<u8>,
    /// 隐含前缀：0 无、1 `66`、2 `F3`、3 `F2`
    pub(super) pp: u8,
    /// opcode 表：1 `0F`、2 `0F38`、3 `0F3A`、5 `MAP5`、6 `MAP6`
    pub(super) map: u8,
    /// `W0` / `W1`；`WIG` 为 `None`（编成 0）
    pub(super) w: Option<bool>,
    /// APX（EVEX 表 4 等）：EVEX.ND（新目的寄存器在 vvvv，占 EVEX.b 的位）
    pub(super) nd: bool,
    /// APX：EVEX.NF（不写标志，占 aaa 的第 2 位；汇编写 `{nf}`）
    pub(super) nf: bool,
    /// APX `ccmp` / `ctest` 的源条件码（EVEX.V̄' 与 aaa 的 4 位；mcfmt `SC0`..`SC15`）；dfv 在 vvvv
    pub(super) scc: Option<u8>,
    /// AVX10.2 的 EVEX.U = 0（256 位的 `{sae}` / 舍入，mcfmt `U0`）：P1 第 2 位编 0
    pub(super) u0: bool,
}

/// 传统编码的行
pub(super) const LEGACY: Vx = Vx { esc: Esc::Legacy, l: None, pp: 0, map: 0, w: None, nd: false, nf: false, scc: None, u0: false };

/// Instruction 列里一个操作数的种类（行里写的；实参里另有 [`Opnd::B`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Opnd {
    /// `xmm` / `ymm` / `zmm`（0 / 1 / 2）
    V(u8),
    /// 掩码寄存器 `k`
    K,
    /// MMX 寄存器 `mm`
    MM,
    /// AMX tile 寄存器 `tmm`
    T,
    /// x87 栈里的 `st(i)`（Instruction 列写 `st1`；op 里是下标属性）
    ST,
    /// x87 的全部状态（只作隐式读写）
    X87,
    /// 通用寄存器（位宽）
    R(u8),
    /// 内存（字节数；0：不定宽度）
    M(u16),
    /// 内存或广播 `m512/m32bcst`（总字节数，元素字节数）
    MB(u16, u8),
    /// VSIB 内存 `vm32x` / `vm64z`（gather / scatter；元素字节数，变址向量 0 / 1 / 2：`xmm` / `ymm` / `zmm`）。
    /// 实参的种类仍是 [`Opnd::M`]（元素宽度），变址宽度在 [`MemPhys::vsib`]
    VM(u8, u8),
    /// 实参：广播（总字节数，元素字节数）
    B(u16, u8),
    /// `imm8`
    Ib,
    /// `imm16` / `imm32` / `imm64`：这个位宽的操作的立即数（编码长度看行的 [`ImmKind`]，比它短时按符号扩展）
    I(u8),
    /// 系统寄存器：0 段寄存器（`es` `cs` `ss` `ds` `fs` `gs`）、1 控制寄存器 `cr0..cr15`、2 调试寄存器 `dr0..dr15`
    Sys(u8),
    /// 串指令的内存操作数（字节数，是否目的 `es:[rdi]`；实参里字节数 0 为不定）
    Str(u16, bool),
    /// 写死的操作数（汇编里的写法）
    Lit(&'static str),
}

/// 行的修饰：可带写掩码 `{k1}`
pub(super) const MASK: u16 = 1;
/// 可带 `{z}`
pub(super) const ZERO: u16 = 2;
/// 可带嵌入舍入 `{er}`
pub(super) const ER: u16 = 4;
/// 可带 `{sae}`
pub(super) const SAE: u16 = 8;
/// 只在汇编写了 `{vex}` / `{evex}` 前缀（记成 `enc`）时用
pub(super) const FORCE: u16 = 16;
/// Opcode 列的 `N.E.`：64 位模式里不能编码（只在 32 位模式用，如 `inc eax` 的 40+rd）
pub(super) const NE64: u16 = 32;
/// Instruction 列行首的 `{alt}`：编码取行时排在后面（llvm-mc 不取的写法，如 64 位模式的 `push imm16`）
pub(super) const ALT: u16 = 64;
/// Instruction 列行首的 `{nf}`：汇编须写这个伪前缀（APX 不写标志的形式）
pub(super) const NFASM: u16 = 128;
/// Opcode 列写了 `REX2`（APX 的 `pushp` / `popp` / `jmpabs`）：总出 REX2 前缀
pub(super) const REX2: u16 = 256;
/// Instruction 列的 `sibmem`（AMX 的 `tileloadd` 等）：内存须带 SIB 字节（变址是行跨距），不能 RIP 相对
pub(super) const FSIB: u16 = 512;
/// 16 位寻址的行（Opcode 列的 `a16`，`enqcmd r16, [m]`）：内存按 16 位寻址；寄存器形式（`umonitor ax`）16 位模式以外带 `67`
pub(super) const A16: u16 = 1024;

/// 比较谓词写进助记符的别名（`vcmpeqps` 即 `vcmpps` 带立即数 0）：行的立即数是谓词
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Cc {
    /// 没有别名
    #[default]
    None,
    /// `cmp<cc>ps` 等（谓词 0..7）
    Sse,
    /// `vcmp<cc>ps` 等（谓词 0..31）
    Avx,
    /// `vpcmp<cc>{b,w,d,q}`（没有 `eq`：`vpcmpeqd` 是另一条指令）
    Pcmp,
    /// `vpcmp<cc>{ub,uw,ud,uq}`
    Pcmpu,
    /// `vpcom<cc>{b,w,d,q,ub,uw,ud,uq}`
    Pcom,
}

/// SSE / AVX 比较谓词，下标即立即数
const FP_CC: [&str; 32] = [
    "eq", "lt", "le", "unord", "neq", "nlt", "nle", "ord", "eq_uq", "nge", "ngt", "false", "neq_oq", "ge", "gt", "true", "eq_os", "lt_oq",
    "le_oq", "unord_s", "neq_us", "nlt_uq", "nle_uq", "ord_s", "eq_us", "nge_uq", "ngt_uq", "false_os", "neq_os", "ge_oq", "gt_oq", "true_us",
];
/// SSE / AVX 比较谓词的另一种写法（只读不写）
const FP_CC_ALT: [(&str, u8); 14] = [
    ("eq_oq", 0), ("lt_os", 1), ("le_os", 2), ("unord_q", 3), ("neq_uq", 4), ("nlt_us", 5), ("nle_us", 6), ("ord_q", 7),
    ("nge_us", 9), ("ngt_us", 10), ("false_oq", 11), ("ge_os", 13), ("gt_os", 14), ("true_uq", 15),
];
/// `vpcmp` 的谓词（3、7 没有名字）
const PCMP_CC: [(&str, u8); 6] = [("eq", 0), ("lt", 1), ("le", 2), ("neq", 4), ("nlt", 5), ("nle", 6)];
/// `vpcom` 的谓词，下标即立即数
const PCOM_CC: [&str; 8] = ["lt", "le", "gt", "ge", "eq", "neq", "false", "true"];

impl Cc {
    /// 谓词插在这个前缀之后
    fn prefix(self) -> &'static str {
        match self {
            Cc::None => "",
            Cc::Sse => "cmp",
            Cc::Avx => "vcmp",
            Cc::Pcmp | Cc::Pcmpu => "vpcmp",
            Cc::Pcom => "vpcom",
        }
    }

    /// 谓词名的值
    fn value(self, name: &str) -> Option<u8> {
        match self {
            Cc::None => None,
            Cc::Sse | Cc::Avx => {
                let limit = if self == Cc::Sse { 8 } else { 32 };
                let v = FP_CC.iter().position(|n| *n == name).map(|v| v as u8).or_else(|| FP_CC_ALT.iter().find(|(n, _)| *n == name).map(|(_, v)| *v))?;
                (v < limit).then_some(v)
            }
            Cc::Pcmp | Cc::Pcmpu => PCMP_CC.iter().find(|(n, v)| *n == name && (*v != 0 || self == Cc::Pcmpu)).map(|(_, v)| *v),
            Cc::Pcom => PCOM_CC.iter().position(|n| *n == name).map(|v| v as u8),
        }
    }

    /// 立即数对应的谓词名（没有为 `None`：照常写立即数）
    fn name(self, imm: i64) -> Option<&'static str> {
        let v = u8::try_from(imm).ok()?;
        match self {
            Cc::None => None,
            Cc::Sse => FP_CC.get(usize::from(v)).filter(|_| v < 8).copied(),
            Cc::Avx => FP_CC.get(usize::from(v)).copied(),
            Cc::Pcmp | Cc::Pcmpu => PCMP_CC.iter().find(|(_, x)| *x == v && (v != 0 || self == Cc::Pcmpu)).map(|(n, _)| *n),
            Cc::Pcom => PCOM_CC.get(usize::from(v)).copied(),
        }
    }

    /// 助记符 `mn` 是行助记符 `base` 的别名时给出谓词
    fn alias(self, mn: &str, base: &str) -> Option<u8> {
        let pre = self.prefix();
        let suffix = base.strip_prefix(pre)?;
        let mid = mn.strip_prefix(pre)?.strip_suffix(suffix)?;
        if pre.is_empty() || mid.is_empty() {
            return None;
        }
        self.value(mid)
    }

    /// 立即数为 `imm` 时写成的助记符
    fn spell(self, base: &str, imm: i64) -> Option<String> {
        let pre = self.prefix();
        let suffix = base.strip_prefix(pre).filter(|_| !pre.is_empty())?;
        Some(format!("{pre}{}{suffix}", self.name(imm)?))
    }
}

/// EVEX 的嵌入舍入 / 抑制异常：op 的属性 `rc`（0 无，1..4 为 `rn` `rd` `ru` `rz`-sae，5 为 `sae`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rc {
    #[default]
    None,
    Rn,
    Rd,
    Ru,
    Rz,
    Sae,
}

impl Rc {
    const ALL: [Self; 6] = [Self::None, Self::Rn, Self::Rd, Self::Ru, Self::Rz, Self::Sae];

    const fn text(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Rn => "{rn-sae}",
            Self::Rd => "{rd-sae}",
            Self::Ru => "{ru-sae}",
            Self::Rz => "{rz-sae}",
            Self::Sae => "{sae}",
        }
    }
}

impl crate::PropValue for Rc {
    fn from_attr(a: Option<&mlircontext::Attribute<'_>>, spec: &mlircontext::Slot) -> Result<Self, ()> {
        u8::from_attr(a, spec).and_then(|v| Self::ALL.get(usize::from(v)).copied().ok_or(()))
    }

    fn to_attr(&self, spec: &mlircontext::Slot) -> Option<mlircontext::Attribute<'static>> {
        if *self == Self::None { None } else { (*self as u8).to_attr(spec) }
    }

    fn parse(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> Result<Self, ParseError> {
        let at = p.pos();
        let v = u8::parse(p, spec)?;
        Self::ALL.get(usize::from(v)).copied().ok_or_else(|| ParseError::new(at, "rc 应为 0..=5"))
    }

    fn print(&self, spec: &mlircontext::Slot) -> String {
        (*self as u8).print(spec)
    }

    fn present(&self, _: &mlircontext::Slot) -> bool {
        *self != Self::None
    }

    fn absent(_: &mlircontext::Slot) -> Self {
        Self::None
    }

    fn ahead(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> bool {
        u8::ahead(p, spec)
    }
}

/// EVEX 的掩码、舍入与各操作数的种类（只用于带 Instruction 列的行）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ext {
    /// 按 Op/En 顺序的种类（内存：编码时 `M(0)` 为宽度由行定，`B(0, 0)` 为广播）
    pub(super) cls: Vec<Opnd>,
    /// 写掩码寄存器（0：不带）
    pub(super) mask: u8,
    pub(super) zero: bool,
    pub(super) rc: Rc,
    /// `{vex3}`：VEX 用 3 字节的（C4）
    pub(super) vex3: bool,
    /// APX `ccmp` / `ctest` 的 `{dfv=..}`：OF SF ZF CF 依次第 3..0 位（`None`：不是这种指令）
    pub(super) dfv: Option<u8>,
    /// 种类取自值类型、位宽未必是读的位宽的位置（位图）：同一条指令里同一寄存器以另一位宽出现过
    /// （`cmpbexadd [rax], ecx, eax` 的 eax 读到的是 rax 的值），严格匹配不上时这些位置只比种类不比位宽
    pub(super) loose: u32,
}

/// SDM 一行：Opcode 列与 Op/En
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    /// 操作位宽（8 / 16 / 32 / 64；0：不分位宽）
    pub(super) size: u8,
    /// opcode 之前的前缀（`F0`、`66`、`F2`、`F3`）
    pub(super) prefix: Vec<u8>,
    /// REX.W
    pub(super) w: bool,
    pub(super) opcode: Vec<u8>,
    pub(super) plus: Plus,
    pub(super) reg: RegField,
    pub(super) imm: ImmKind,
    /// Op/En：各操作数的位置（按汇编里的顺序）
    pub(super) en: Vec<Slot>,
    /// VEX / EVEX 的字段（传统编码为 [`LEGACY`]）
    pub(super) vx: Vx,
    /// Instruction 列：助记符（没写为空）
    pub(super) mnemonic: String,
    /// Instruction 列：各操作数的种类（没写为空，汇编由 op 自己读写）
    pub(super) ops: Vec<Opnd>,
    /// Instruction 列的修饰（[`MASK`] [`ZERO`] [`ER`] [`SAE`]）
    pub(super) deco: u16,
    /// 操作数宽度属性：16 / 32（16 位模式里 `66` 的有无据此翻转：16 不出、32 出）；0：与宽度无关
    pub(super) osz: u8,
    /// EVEX disp8*N 的 N（0：按内存宽度 / 广播元素定，见 [`disp_n`]；宏参数 `disp8n`）
    pub(super) n: u8,
    /// 立即数是比较谓词、可写进助记符（宏按助记符定）
    pub(super) cc: Cc,
    /// 指令末尾的 opcode 后缀字节（3DNow! 的 `0F 0F /r BF`）
    pub(super) suffix: Option<u8>,
    /// 宽度组（mcfmt 的 `w32:` 等）：按宽度合并的 op 只在自己宽度的行里选；0：不分组
    pub(super) group: u8,
}

/// 位移的目标
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Rel {
    /// 块：位移填 0，登记 fixup `rel8` / `rel32`
    Block(BlockId),
    /// 符号：位移填 0，登记 fixup `plt32`（只用于 `cd`）
    Symbol(Symbol),
    /// 已知位移（相对指令末尾）
    Offset(i64),
}

/// 一个操作数
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Arg {
    Reg(u8),
    Mem(MemPhys),
    Imm(i64),
    Rel(Rel),
}

/// 编码一条指令所需的全部（op 经 [`SdmOp::sdm_args`] 给出）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Args {
    /// 操作位宽（0：不分位宽）
    pub(super) size: u8,
    /// 按 Op/En 顺序的操作数
    pub(super) ops: Vec<Arg>,
    /// 条件码（`+cc`）
    pub(super) cc: u8,
    /// 强制用第几行（`None`：取最短）
    pub(super) row: Option<usize>,
    /// 只在这个宽度组（[`Row::group`]）的行里选；0：不限
    pub(super) group: u8,
    /// 落空目标（条件跳转的第二个 successor）
    pub(super) falls: Option<BlockId>,
    pub(super) ext: Ext,
    /// 机器模式（op 不填，编码、解码、汇编读入时按方言的模式定）
    pub(super) mode: Mode,
}

impl Args {
    /// 按方言的机器模式（[`crate::Dialect::mode`]）定 [`Mode`]
    fn in_mode(&self, mode: u32) -> Self {
        Self { mode: Mode::of(mode), ..self.clone() }
    }
}

/// 行 `r` 在这个模式下的前缀：16 位模式里 16 位操作不带 `66`，32 位操作反而要 `66`
fn row_prefix(r: &Row, mode: Mode) -> Vec<u8> {
    let mut p = r.prefix.to_vec();
    if mode == Mode::M16 {
        match r.osz {
            16 => {
                if let Some(i) = p.iter().position(|x| *x == 0x66) {
                    p.remove(i);
                }
            }
            32 if !p.contains(&0x66) => {
                let at = usize::from(p.first() == Some(&0xF0));
                p.insert(at, 0x66);
            }
            _ => {}
        }
    }
    p
}

/// x86 的机器模式：缺省的操作数 / 地址宽度，能不能用 REX
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Mode {
    /// 16 位（`-code16`）：16 位操作数与 16 位寻址为缺省，32 位的要 `66` / `67`；没有 REX
    M16,
    /// 32 位保护模式（i386）：32 位寻址，没有 REX，没有 rip 相对
    M32,
    /// 64 位长模式
    #[default]
    M64,
}

/// x86 方言的机器模式（[`crate::dialects::x86::X86`] 的类型参数）：[`Bits16`]、[`Bits32`]、[`Bits64`]
pub trait X86Mode: core::fmt::Debug + Sized {
    /// 缺省的操作数 / 地址位数：16 / 32 / 64
    const BITS: u32;

    /// 只在这个模式注册的 op：只靠模式区分的一对（`x86.invlpgb` 等，编码相同、隐式地址寄存器 eax / rax）里这个模式用的那个
    /// （SPEC 12.23 J24；同 riscv 按 XLEN 注册）
    fn mode_ops(d: &mut super::X86<Self>);
}

/// 16 位模式（`-code16` 三元组）：16 位操作数与 16 位寻址为缺省，32 位的要 `66` / `67`
#[derive(Debug)]
pub struct Bits16;

/// 32 位保护模式（i386 三元组）：编码不带 REX，32 位寻址，没有 rip 相对
#[derive(Debug)]
pub struct Bits32;

/// 64 位长模式（x86_64）
#[derive(Debug)]
pub struct Bits64;

impl X86Mode for Bits16 {
    const BITS: u32 = 16;

    fn mode_ops(d: &mut super::X86<Self>) {
        super::generated::register_mode32(d);
    }
}

impl X86Mode for Bits32 {
    const BITS: u32 = 32;

    fn mode_ops(d: &mut super::X86<Self>) {
        super::generated::register_mode32(d);
    }
}

impl X86Mode for Bits64 {
    const BITS: u32 = 64;

    fn mode_ops(d: &mut super::X86<Self>) {
        super::generated::register_mode64(d);
    }
}

impl Mode {
    /// 方言的机器模式（[`crate::Dialect::mode`]）或 [`X86Mode::BITS`]：16 / 32 为对应模式，其余（0：缺省）为 64 位
    pub(super) fn of(mode: u32) -> Self {
        match mode {
            16 => Self::M16,
            32 => Self::M32,
            _ => Self::M64,
        }
    }

    /// 写回方言的机器模式（64 位为缺省的 0）
    pub(super) fn raw(self) -> u32 {
        match self {
            Self::M16 => 16,
            Self::M32 => 32,
            Self::M64 => 0,
        }
    }

    /// 缺省地址宽度：16 / 32 / 64
    pub(super) fn bits(self) -> u8 {
        match self {
            Self::M16 => 16,
            Self::M32 => 32,
            Self::M64 => 64,
        }
    }

    /// 没有 REX / REX2（只有 0..8 号寄存器，没有 64 位操作）：16、32 位模式
    pub(super) fn no_rex(self) -> bool {
        self != Self::M64
    }
}

/// 解码的结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Decoded {
    /// 用的是第几行
    pub(super) row: usize,
    /// 这一行就是编码时会取的那行（不用记 `enc`）
    pub(super) canonical: bool,
    pub(super) size: u8,
    /// 按 Op/En 顺序的操作数（位移为 [`Rel::Offset`]，相对指令末尾）
    pub(super) ops: Vec<Arg>,
    pub(super) cc: u8,
    /// 指令字节数（汇编读入为 0）
    pub(super) len: usize,
    pub(super) ext: Ext,
    /// 汇编里内存没写宽度时为模式的栈宽（16 / 32 / 64），否则 0：隐式读栈指针、按位宽拆成几个 op 的
    /// （`call [m]`、`push [m]`）只让栈宽相符的那个读
    pub(super) stack: u8,
}

/// 读入时跟踪寄存器（汇编与机器码两种游标）
pub(super) trait Track {
    /// 当前 op 的编码表（第一次用到时解析、分派时设上）
    fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable>;
    fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId;
    fn def_reg(&mut self, unit: Option<u32>);
    fn fail<T>(&self, msg: String) -> Result<T, ParseError>;
}

impl Track for AsmCursor<'_> {
    fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        AsmCursor::sdm_rows(self)
    }

    fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId {
        AsmCursor::read_reg(self, ssa, unit, ty)
    }

    fn def_reg(&mut self, unit: Option<u32>) {
        AsmCursor::def_reg(self, unit);
    }

    fn fail<T>(&self, msg: String) -> Result<T, ParseError> {
        self.err(msg)
    }
}

impl Track for McCursor<'_> {
    fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        McCursor::sdm_rows(self)
    }

    fn read_reg<'a>(&mut self, ssa: &mut SsaCfg<'a>, unit: u32, ty: Type<'a>) -> ValueId {
        McCursor::read_reg(self, ssa, unit, ty)
    }

    fn def_reg(&mut self, unit: Option<u32>) {
        McCursor::def_reg(self, unit);
    }

    fn fail<T>(&self, msg: String) -> Result<T, ParseError> {
        self.err(msg)
    }
}

/// 行带 Instruction 列的 op（汇编也由宏生成）：字段与按 Op/En 排好的物理操作数之间的转换，汇编与机器码共用
pub(super) trait SdmInsn<'a>: Sized {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError>;

    /// 由读到的操作数建 op：读寄存器、登记写入
    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError>;
}

/// op 的字段与按 Op/En 排好的操作数之间的转换（各族共用的辅助函数实现）
pub(super) trait SdmOp<'a>: Sized {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError>;

    /// 由解码结果建 op：读寄存器、登记写入（`p` 已越过这条指令）
    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError>;
}

/// op 的编码变体属性 `enc`：0（缺省，不写）为取最短的一行，`k` 为强制用第 `k` 行（从 1 数，按 `mcfmt` 里写的顺序）。
/// 机器码读回不是最短的那种写法时记下，以便逐字节写回。最高位（[`VEX3`]）是 `{vex3}`（VEX 用 3 字节的）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EncVariant(pub u8);

impl EncVariant {
    /// 给 [`Args::row`]
    pub(super) fn row(self) -> Option<usize> {
        usize::from(self.0 & !VEX3).checked_sub(1)
    }

    /// `{vex3}`（最高位）
    pub(super) fn vex3(self) -> bool {
        self.0 & VEX3 != 0
    }

    /// 解码结果要记的变体
    pub(super) fn of(d: &Decoded) -> Self {
        let row = if d.canonical { 0 } else { u8::try_from(d.row + 1).unwrap_or(0) };
        Self(row | if d.ext.vex3 { VEX3 } else { 0 })
    }
}

impl crate::PropValue for EncVariant {
    fn from_attr(a: Option<&mlircontext::Attribute<'_>>, spec: &mlircontext::Slot) -> Result<Self, ()> {
        u8::from_attr(a, spec).map(Self)
    }

    fn to_attr(&self, spec: &mlircontext::Slot) -> Option<mlircontext::Attribute<'static>> {
        if self.0 == 0 { None } else { self.0.to_attr(spec) }
    }

    fn parse(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> Result<Self, ParseError> {
        u8::parse(p, spec).map(Self)
    }

    fn print(&self, spec: &mlircontext::Slot) -> alloc::string::String {
        self.0.print(spec)
    }

    fn present(&self, _: &mlircontext::Slot) -> bool {
        self.0 != 0
    }

    fn absent(_: &mlircontext::Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> bool {
        u8::ahead(p, spec)
    }
}

/// 立即数 `v` 放得进位宽 `size` 的一行的 `k` 里
fn imm_fits(k: ImmKind, size: u8, v: i64) -> bool {
    match k {
        // 两个立即数的按无符号或有符号都收
        ImmKind::IwIb => i16::try_from(v).is_ok() || u16::try_from(v).is_ok(),
        ImmKind::IbIb => i8::try_from(v).is_ok() || u8::try_from(v).is_ok(),
        ImmKind::IwIw => i16::try_from(v).is_ok() || u16::try_from(v).is_ok(),
        ImmKind::IdIw => i32::try_from(v).is_ok() || u32::try_from(v).is_ok(),
        ImmKind::Ib => size == 8 || i8::try_from(v).is_ok() || (size == 0 && u8::try_from(v).is_ok()),
        ImmKind::Iw => i16::try_from(v).is_ok() || (size == 16 && u16::try_from(v).is_ok()),
        ImmKind::Id => i32::try_from(v).is_ok() || (size == 32 && u32::try_from(v).is_ok()),
        ImmKind::Io => true,
        _ => false,
    }
}

/// 位宽 `w` 的操作的立即数 `v`（可写成有符号或无符号）编成 `k` 后按符号扩展回来不变
fn imm_w_fits(k: ImmKind, w: u8, v: i64) -> bool {
    if k.len2() != 0 {
        return imm_fits(k, 0, v);
    }
    let t = if w >= 64 {
        v
    } else {
        let bits = u32::from(w);
        if v < -(1i64 << (bits - 1)) || v >= 1i64 << bits {
            return false;
        }
        v << (64 - bits) >> (64 - bits)
    };
    match k {
        ImmKind::Ib => i8::try_from(t).is_ok(),
        ImmKind::Iw => i16::try_from(t).is_ok(),
        ImmKind::Id => i32::try_from(t).is_ok(),
        ImmKind::Io => true,
        _ => false,
    }
}

/// 操作数 `a` 放得进行 `r` 的位置 `s`（`c`：行的 Instruction 列在这个位置写的种类）
fn fits(r: &Row, s: Slot, c: Option<Opnd>, a: &Arg, loose: bool) -> bool {
    match (s, a) {
        (Slot::Imm, Arg::Imm(v)) if let Some(Opnd::I(w)) = c => imm_w_fits(r.imm, w, *v),
        // VSIB 的行只收向量变址（宽度合得上）的内存，别的行只收通用寄存器变址的
        (Slot::Rm, Arg::Mem(m)) => {
            (m.vsib == if let Some(Opnd::VM(_, l)) = c { l + 1 } else { 0 } || loose && m.vsib != 0 && matches!(c, Some(Opnd::VM(..))))
                // 地址宽度 32 位的行（`enqcmd r32, [m]`）：内存须是 32 位寻址（或不带寄存器）
                && (!a32_row(r) || m.a32 || (m.base.is_none() && m.index.is_none() && !m.rip))
                && (r.deco & A16 == 0 || m.a16 || (m.base.is_none() && m.index.is_none() && !m.rip))
        }
        (Slot::Reg | Slot::Opc | Slot::V | Slot::Is4, Arg::Reg(_)) | (Slot::Rm, Arg::Reg(_)) => true,
        (Slot::Acc, Arg::Reg(n)) => *n == 0,
        (Slot::Imm, Arg::Imm(v)) => imm_fits(r.imm, r.size, *v),
        (Slot::Imm2, Arg::Imm(v)) if r.imm.len2() == 2 => i16::try_from(*v).is_ok() || u16::try_from(*v).is_ok(),
        (Slot::Imm2, Arg::Imm(v)) => i8::try_from(*v).is_ok() || u8::try_from(*v).is_ok(),
        (Slot::Rel, Arg::Rel(Rel::Offset(v))) => if r.imm == ImmKind::Cb { i8::try_from(*v).is_ok() } else { i32::try_from(*v).is_ok() },
        (Slot::Rel, Arg::Rel(Rel::Block(_))) => true,
        (Slot::Rel, Arg::Rel(Rel::Symbol(_))) => r.imm == ImmKind::Cd,
        (Slot::Fixed, _) => true,
        (Slot::Str, Arg::Mem(m)) => str_fits(m, matches!(c, Some(Opnd::Str(_, true)))),
        (Slot::Moffs, Arg::Mem(m)) => {
            m.base.is_none() && m.index.is_none() && !m.rip && !m.sib && m.disp_len == 0 && match m.disp {
                Disp::Imm(v) => r.imm == ImmKind::Io || (i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v),
                Disp::Symbol(_) => false,
            }
        }
        _ => false,
    }
}

/// 串指令的内存操作数：只有基址 rsi（源）/ rdi（目的），目的的段只能是 es
fn str_fits(m: &MemPhys, dst: bool) -> bool {
    m.base == Some(if dst { 7 } else { 6 })
        && m.index.is_none()
        && m.disp == Disp::Imm(0)
        && !m.rip
        && !m.sib
        && m.disp_len == 0
        && (!dst || m.seg.is_none_or(|s| s == 0))
}

/// 实参的种类 `a` 合得上行里写的 `r`
fn class_fits(r: Opnd, a: Opnd) -> bool {
    match (r, a) {
        (Opnd::M(n) | Opnd::MB(n, _), Opnd::M(m)) => n == m || m == 0,
        (Opnd::VM(e, _), Opnd::M(m)) => u16::from(e) == m || m == 0,
        (Opnd::MB(n, e), Opnd::B(m, f)) => (n, e) == (m, f) || (f == 0 && (m == 0 || m == n)),
        (Opnd::Lit(_), _) | (Opnd::I(_), Opnd::Ib) => true,
        (Opnd::Str(n, _), Opnd::M(m)) => n == m || m == 0,
        (Opnd::Str(n, d), Opnd::Str(m, e)) => d == e && (n == m || m == 0),
        (r, a) => r == a,
    }
}

/// 掩码、舍入合得上行的修饰
fn deco_fits(r: &Row, e: &Ext, mem: bool) -> bool {
    e.dfv.is_some() == r.vx.scc.is_some()
        && (e.mask == 0 || r.deco & MASK != 0)
        && (!e.zero || r.deco & ZERO != 0)
        && match e.rc {
            Rc::None => true,
            Rc::Sae => r.deco & SAE != 0 && !mem,
            _ => r.deco & ER != 0 && !mem,
        }
}

/// 同种寄存器、只差位宽
fn same_kind(r: Opnd, a: Opnd) -> bool {
    matches!((r, a), (Opnd::R(_), Opnd::R(_)) | (Opnd::V(_), Opnd::V(_)))
}

/// 行 `r` 合用于 `a`（`loose`：`a.ext.loose` 的位置只比种类）
fn usable_with(r: &Row, a: &Args, loose: bool) -> bool {
    let lz = |i: usize| loose && i < 32 && a.ext.loose >> i & 1 != 0;
    r.size == a.size
        && (a.group == 0 || r.group == a.group)
        && r.en.len() == a.ops.len()
        && r.en.iter().zip(&a.ops).enumerate().all(|(i, (s, x))| fits(r, *s, r.ops.get(i).copied(), x, lz(i)))
        && (r.ops.is_empty() && a.ext.cls.is_empty()
            || r.ops.len() == a.ext.cls.len() && r.ops.iter().zip(&a.ext.cls).enumerate().all(|(i, (r, a))| class_fits(*r, *a) || lz(i) && same_kind(*r, *a)))
        && deco_fits(r, &a.ext, a.ops.iter().any(|x| matches!(x, Arg::Mem(_))))
}

/// 编码时取哪一行：强制的那行，或合用的行里最短的（一样长取立即数短的，再一样取先写的）
pub(super) fn choose(rows: &[Row], a: &Args, op: &str) -> Result<usize, PrintError> {
    // 严格匹配不上才放宽 `a.ext.loose` 的位置
    let loose = a.ext.loose != 0 && !rows.iter().any(|r| usable_with(r, a, false));
    let usable = |r: &Row, a: &Args| usable_with(r, a, loose);
    if let Some(i) = a.row {
        return match rows.get(i) {
            Some(r) if usable(r, a) => Ok(i),
            _ => Err(PrintError::new(format!("{op}: 编码变体 enc = {} 不适用", i + 1))),
        };
    }
    // 能用 VEX 就不用 EVEX（同 llvm-mc，哪怕 EVEX 的 disp8*N 更短）；再比总长；等长时取立即数更短的行
    // （同 LLVM：`66 83 /0 ib` 优先于 `66 05 iw`）
    let mut best: Option<(usize, (bool, bool, bool, usize, usize))> = None;
    // 强制的行（`{vex}` / `{evex}`）排在最后：只有它们能用时（APX 的 `{evex} div` 这种全是强制行的 op）才取
    let forced_only = !rows.iter().any(|r| r.deco & FORCE == 0 && usable(r, a));
    for (i, r) in rows.iter().enumerate() {
        if !usable(r, a) || (r.deco & FORCE != 0) != forced_only {
            continue;
        }
        // 编不出（如 VEX 行遇上 16 号以上的寄存器）就不用这行
        let Ok((b, _)) = bytes(r, a, op) else { continue };
        // 操作数宽度与模式不符（要 `66` 翻转）的行排后（`lcall seg, off` 在 32 位模式取 32 位的，同 llvm-mc）
        let osz_off = r.osz != 0 && r.osz != if a.mode == Mode::M16 { 16 } else { 32 };
        let key = (r.vx.esc == Esc::Evex, r.deco & ALT != 0, osz_off, b.len(), r.imm.len());
        if best.is_none_or(|(_, m)| key < m) {
            best = Some((i, key));
        }
    }
    best.map(|(i, _)| i).ok_or_else(|| PrintError::new(format!("{op}: 操作数没有合用的编码")))
}

/// 位置 `s` 上的操作数
fn arg<'x>(r: &Row, a: &'x Args, s: Slot) -> Option<&'x Arg> {
    r.en.iter().position(|x| *x == s).and_then(|i| a.ops.get(i))
}

/// 符号 / 块的 fixup：（指令内字节位置，种类，目标，addend）
type Pending = (usize, crate::FixupKind, Target, i64);

/// 按行 `r` 写出字节，以及要登记的 fixup
fn bytes(r: &Row, a: &Args, op: &str) -> Result<(Vec<u8>, Vec<Pending>), PrintError> {
    // 16 位寻址的行：不带寄存器的绝对地址也按 16 位寻址编
    let a16;
    let a = if r.deco & A16 != 0 && a.ops.iter().any(|x| matches!(x, Arg::Mem(m) if !m.a16)) {
        a16 = Args { ops: a.ops.iter().map(|x| match x { Arg::Mem(m) => Arg::Mem(MemPhys { a16: true, a32: false, ..m.clone() }), x => x.clone() }).collect(), ..a.clone() };
        &a16
    } else {
        a
    };
    if r.vx.esc != Esc::Legacy {
        let (mut b, fixup) = raw(r, a, op)?.encode(op)?;
        // EVEX.U = 0：P1（62 之后第 2 个字节）的第 2 位
        if r.vx.u0
            && let Some(i) = b.iter().position(|x| *x == 0x62)
            && let Some(p1) = b.get_mut(i + 2)
        {
            *p1 &= !4;
        }
        // 段超越在最前（`64 C5 ..`）
        let seg = match arg(r, a, Slot::Rm) {
            Some(Arg::Mem(m)) => m.seg_prefix(),
            _ => None,
        };
        let fixup = fixup.map(|(at, k, t, ad)| (at + usize::from(seg.is_some()), k, t, ad));
        if let Some(s) = seg {
            b.insert(0, s);
        }
        // 长立即数（XOP 的 `lwpins .., imm32`）跟在后面
        if matches!(r.imm, ImmKind::Iw | ImmKind::Id) {
            let Some(Arg::Imm(v)) = arg(r, a, Slot::Imm) else { return Err(PrintError::new(format!("{op}: 缺立即数"))) };
            b.extend_from_slice(&v.to_le_bytes()[..r.imm.len()]);
        }
        return Ok((b, fixup.into_iter().collect()));
    }
    // 16..32 号只能是通用寄存器（APX，经 REX2）；向量寄存器在传统编码里只有 0..16
    let gpr_at = |i: usize| r.ops.is_empty() || matches!(r.ops.get(i), Some(Opnd::R(_)));
    if a.ops.iter().enumerate().any(|(i, x)| matches!(x, Arg::Reg(16..)) && !gpr_at(i)) {
        return Err(PrintError::new(format!("{op}: 传统编码只能用 0..16 号向量寄存器")));
    }
    if r.deco & NE64 != 0 && a.mode == Mode::M64 {
        return Err(PrintError::new(format!("{op}: 这一行只在 32 位模式能编码")));
    }
    if a.mode.no_rex() && (r.w || a.ops.iter().any(|x| matches!(x, Arg::Reg(8..))) || r.ops.contains(&Opnd::R(64)) || (r.ops.is_empty() && a.size == 64)) {
        return Err(PrintError::new(format!("{op}: 32 位模式没有 REX（64 位操作、8..15 号寄存器）")));
    }
    let mut b = Vec::with_capacity(16);
    let mut fixups = Vec::new();
    let prefix = row_prefix(r, a.mode);
    let mode = a.mode.bits();
    if let Some(Arg::Mem(m)) = arg(r, a, Slot::Rm).or_else(|| arg(r, a, Slot::Moffs)) {
        // `lock`（F0）最前，段超越、`67` 随后（同 llvm-mc：`F0 65 67 66 01 ..`）
        let lock = usize::from(prefix.first() == Some(&0xF0));
        b.extend_from_slice(&prefix[..lock]);
        if let Some(s) = m.seg_prefix() {
            b.push(s);
        }
        if m.addr_prefix(mode) || (a32_row(r) && mode != 32) {
            b.push(0x67);
        }
        b.extend(prefix[lock..].iter().filter(|x| **x != 0x67));
    } else if r.en.contains(&Slot::Str) {
        // 串指令：`rep` / `repne`、`67`、源的段超越、`66`（同 llvm-mc：`F3 67 64 66 A5`）
        let strs: Vec<&MemPhys> = a.ops.iter().zip(&r.en).filter(|(_, s)| **s == Slot::Str).filter_map(|(x, _)| if let Arg::Mem(m) = x { Some(m) } else { None }).collect();
        let first = strs.first().copied();
        if strs.iter().any(|m| (m.a32, m.a16) != first.map_or((false, false), |f| (f.a32, f.a16))) {
            return Err(PrintError::new(format!("{op}: 串指令的两个操作数地址宽度须相同")));
        }
        let rep = prefix.iter().take_while(|p| matches!(p, 0xF2 | 0xF3)).count();
        b.extend_from_slice(&prefix[..rep]);
        if first.is_some_and(|m| m.addr_prefix(mode)) {
            b.push(0x67);
        }
        let src = r.en.iter().zip(&r.ops).zip(&a.ops).find_map(|((s, c), x)| match (s, c, x) {
            // 缺省的 `ds:` 不出前缀（同 llvm-mc）
            (Slot::Str, Opnd::Str(_, false), Arg::Mem(m)) if m.seg != Some(3) => m.seg_prefix(),
            _ => None,
        });
        b.extend(src);
        b.extend_from_slice(&prefix[rep..]);
    } else {
        // 地址宽度由寄存器定的行（`umonitor eax`）：`67` 只在 32 位模式不出
        if r.deco & A16 != 0 && mode != 16 {
            b.push(0x67);
        }
        b.extend(prefix.iter().filter(|x| **x != 0x67 || mode != 32));
    }
    let reg_num = |x: Option<&Arg>| match x {
        Some(Arg::Reg(n)) => Some(*n),
        _ => None,
    };
    let reg = match r.reg {
        RegField::R => reg_num(arg(r, a, Slot::Reg)).ok_or_else(|| PrintError::new(format!("{op}: ModRM.reg 缺寄存器")))?,
        RegField::Digit(d) => d,
        RegField::None => 0,
    };
    let rm: Option<Rm> = match arg(r, a, Slot::Rm) {
        Some(Arg::Reg(n)) => Some(Rm::Reg(*n)),
        Some(Arg::Mem(m)) => Some(Rm::Mem(m.clone())),
        _ => None,
    };
    let opc = if r.plus == Plus::R { reg_num(arg(r, a, Slot::Opc)) } else { None };
    let (x, bb) = match &rm {
        Some(Rm::Reg(n)) => (0, *n),
        Some(Rm::Mem(m)) => (m.index.unwrap_or(0), m.base.unwrap_or(0)),
        None => (0, opc.unwrap_or(0)),
    };
    // 8 位操作用到 spl / bpl / sil / dil：没有别的位也要 REX
    // 带 Instruction 列的行按种类看哪些是 8 位寄存器
    let byte_reg = |i: usize| if r.ops.is_empty() { a.size == 8 } else { r.ops.get(i) == Some(&Opnd::R(8)) };
    let rex8 = a.ops.iter().zip(&r.en).enumerate().any(|(i, (x, s))| byte_reg(i) && matches!((s, x), (Slot::Reg | Slot::Rm | Slot::Opc, Arg::Reg(4..=7))));
    let bits = u8::from(r.w) << 3 | (reg >> 3 & 1) << 2 | (x >> 3 & 1) << 1 | (bb >> 3 & 1);
    // APX 的扩展寄存器（16..32 号）：REX2（`D5`，带 R4 / X4 / B4，M0 代替 `0F`）
    let hi = (reg >> 4 & 1) << 2 | (x >> 4 & 1) << 1 | (bb >> 4 & 1);
    let mut opcode: &[u8] = &r.opcode;
    if hi != 0 || r.deco & REX2 != 0 {
        if a.mode.no_rex() {
            return Err(PrintError::new(format!("{op}: 32 位模式没有 r16..r31")));
        }
        let Some(m0) = rex2_map_of(r) else { return Err(PrintError::new(format!("{op}: 这条指令不能用 REX2（r16..r31）"))) };
        b.push(0xD5);
        b.push(m0 << 7 | hi << 4 | bits);
        opcode = &opcode[usize::from(m0)..];
    } else if bits != 0 || rex8 {
        if a.mode.no_rex() {
            return Err(PrintError::new(format!("{op}: 32 位模式没有 REX（spl / bpl / sil / dil）")));
        }
        b.push(0x40 | bits);
    }
    b.extend_from_slice(opcode);
    let last = b.len() - 1;
    match r.plus {
        Plus::R => b[last] += opc.ok_or_else(|| PrintError::new(format!("{op}: opcode+r 缺寄存器")))? & 7,
        Plus::Cc => b[last] += a.cc & 15,
        Plus::None => {}
    }
    if r.reg != RegField::None {
        let rm = rm.ok_or_else(|| PrintError::new(format!("{op}: ModRM.r/m 缺操作数")))?;
        if let Some((at, kind, s)) = write_modrm(&mut b, reg, &rm, mode, op)? {
            fixups.push((at, kind, Target::Symbol(s.name.clone()), s.addend));
        }
    }
    let at = b.len();
    match (r.imm, arg(r, a, Slot::Imm), arg(r, a, Slot::Rel)) {
        (ImmKind::None, ..) => {}
        (k, ..) if r.en.contains(&Slot::Moffs) => {
            let Some(Arg::Mem(MemPhys { disp: Disp::Imm(v), .. })) = arg(r, a, Slot::Moffs) else { return Err(PrintError::new(format!("{op}: 缺绝对地址"))) };
            b.extend_from_slice(&v.to_le_bytes()[..moffs_len(k, a, arg(r, a, Slot::Moffs))]);
        }
        (k @ (ImmKind::Ib | ImmKind::Iw | ImmKind::Id | ImmKind::Io), Some(Arg::Imm(v)), _) => b.extend_from_slice(&v.to_le_bytes()[..k.len()]),
        (k @ (ImmKind::IwIb | ImmKind::IbIb | ImmKind::IwIw | ImmKind::IdIw), Some(Arg::Imm(v)), _) => {
            let Some(Arg::Imm(v2)) = arg(r, a, Slot::Imm2) else { return Err(PrintError::new(format!("{op}: 缺第二个立即数"))) };
            b.extend_from_slice(&v.to_le_bytes()[..k.len() - k.len2()]);
            b.extend_from_slice(&v2.to_le_bytes()[..k.len2()]);
        }
        (k @ (ImmKind::Cb | ImmKind::Cd), _, Some(Arg::Rel(t))) => {
            // 16 位模式的 `cd` 是 rel16
            let n = if k == ImmKind::Cd && a.mode == Mode::M16 && r.osz != 32 { 2 } else { k.len() };
            let v = match t {
                Rel::Offset(v) => *v,
                Rel::Block(blk) => {
                    fixups.push((at, if k == ImmKind::Cb { REL8 } else if n == 2 { REL16 } else { REL32 }, Target::Block(*blk), 0));
                    0
                }
                Rel::Symbol(s) => {
                    fixups.push((at, if n == 2 { REL16 } else { PLT32 }, Target::Symbol(s.name.clone()), s.addend));
                    0
                }
            };
            b.extend_from_slice(&v.to_le_bytes()[..n]);
        }
        _ => return Err(PrintError::new(format!("{op}: 缺立即数 / 位移"))),
    }
    if let Some(x) = r.suffix {
        b.push(x);
    }
    Ok((b, fixups))
}

/// EVEX disp8*N 的 N：广播时为元素的字节数，否则为内存操作数的字节数
fn disp_n(r: &Row, row: Option<&Opnd>, bcst: bool) -> u8 {
    if r.n != 0 && !bcst {
        return r.n;
    }
    match row {
        Some(Opnd::MB(_, e)) if bcst => *e,
        Some(Opnd::MB(n, _) | Opnd::M(n)) => u8::try_from((*n).clamp(1, 64)).unwrap_or(1),
        Some(Opnd::VM(e, _)) => *e,
        _ => 1,
    }
}

/// VEX / EVEX 行：拼出编码字段
fn raw(r: &Row, a: &Args, op: &str) -> Result<Raw, PrintError> {
    let reg_at = |s: Slot| match arg(r, a, s) {
        Some(Arg::Reg(n)) => Ok(*n),
        _ => Err(PrintError::new(format!("{op}: 缺寄存器操作数"))),
    };
    let reg = match r.reg {
        RegField::R => reg_at(Slot::Reg)?,
        RegField::Digit(d) => d,
        RegField::None => 0,
    };
    let mut vvvv = if r.en.contains(&Slot::V) { reg_at(Slot::V)? } else { 0 };
    // ccmp / ctest：vvvv 是 dfv（不取反，故先取反抵消），V̄' 是 scc 的第 3 位，aaa 是低 3 位
    let mut aaa = a.ext.mask;
    if let Some(scc) = r.vx.scc {
        vvvv = (!a.ext.dfv.unwrap_or(0) & 15) | ((scc >> 3 & 1) ^ 1) << 4;
        aaa = scc & 7;
    }
    let at = r.en.iter().position(|s| *s == Slot::Rm);
    let bcst = at.and_then(|i| a.ext.cls.get(i)).is_some_and(|c| matches!(c, Opnd::B(..)));
    let (rm, n) = match at.map(|i| &a.ops[i]) {
        Some(Arg::Reg(m)) => (Rm::Reg(*m), 1),
        Some(Arg::Mem(m)) if r.deco & FSIB != 0 => {
            if m.rip {
                return Err(PrintError::new(format!("{op}: sibmem 不能 RIP 相对")));
            }
            (Rm::Mem(MemPhys { sib: true, ..m.clone() }), disp_n(r, at.and_then(|i| r.ops.get(i)), bcst))
        }
        Some(Arg::Mem(m)) => (Rm::Mem(m.clone()), disp_n(r, at.and_then(|i| r.ops.get(i)), bcst)),
        // 没有 ModRM 的行（`vzeroupper`）
        None if r.reg == RegField::None => (Rm::Reg(0), 1),
        _ => return Err(PrintError::new(format!("{op}: 缺 r/m 操作数"))),
    };
    let imm = match (arg(r, a, Slot::Imm), arg(r, a, Slot::Is4)) {
        (None, None) => None,
        _ if matches!(r.imm, ImmKind::Iw | ImmKind::Id) => None,
        (i, l) => {
            let lo = match i {
                Some(Arg::Imm(v)) => *v as u8,
                _ => 0,
            };
            Some(match l {
                Some(Arg::Reg(n)) => n << 4 | (lo & 15),
                _ => lo,
            })
        }
    };
    let (l, b) = match a.ext.rc {
        Rc::None => (r.vx.l.unwrap_or(0), bcst),
        Rc::Sae => (0, true),
        rc => (rc as u8 - 1, true),
    };
    Ok(Raw {
        evex: r.vx.esc == Esc::Evex,
        map: r.vx.map,
        pp: r.vx.pp,
        w: r.vx.w.unwrap_or(false),
        l,
        opcode: r.opcode[0],
        reg,
        vvvv,
        rm,
        modrm: r.reg != RegField::None,
        rm_gpr: at.and_then(|i| r.ops.get(i)).is_some_and(|c| matches!(c, Opnd::R(_))),
        aaa: aaa | if r.vx.nf { 4 } else { 0 },
        z: a.ext.zero,
        b: b || r.vx.nd,
        imm,
        n,
        mode: a.mode,
        vex3: a.ext.vex3,
    })
}

/// moffs 的字节数：行的 `id` / `io`；16 位寻址（16 位模式不带 `67`，或 32 位模式带 `67`）为 2
fn moffs_len(k: ImmKind, a: &Args, m: Option<&Arg>) -> usize {
    let a16 = match m {
        Some(Arg::Mem(m)) => m.a16 || (a.mode == Mode::M16 && !m.a32),
        _ => a.mode == Mode::M16,
    };
    if a16 { 2 } else { k.len() }
}

/// 能用 REX2 的 opcode：表 0 给 0，表 1（`0F xx`）给 1（REX2.M0）；不能用的（`0F 38` / `0F 3A`，
/// 表 0 的 40..4F / 70..7F / A0..AF / E0..EF，表 1 的 30..3F / 80..8F）给 `None`
fn rex2_map(opcode: &[u8]) -> Option<u8> {
    match opcode {
        [0x0F, 0x38 | 0x3A, ..] | [0x0F, 0x30..=0x3F | 0x80..=0x8F, ..] => None,
        [0x0F, ..] => Some(1),
        [0x40..=0x4F | 0x70..=0x7F | 0xA0..=0xAF | 0xE0..=0xEF, ..] => None,
        _ => Some(0),
    }
}

/// 行 `r` 的 REX2.M0；Opcode 列写了 `REX2` 的行（`jmpabs` 的 `A1`）不受排除表限制
fn rex2_map_of(r: &Row) -> Option<u8> {
    if r.deco & REX2 != 0 {
        return Some(u8::from(r.opcode.first() == Some(&0x0F)));
    }
    rex2_map(&r.opcode)
}

/// 编码：取一行（见 [`choose`]）写出
pub(super) fn encode(rows: &[Row], a: &Args, out: &mut McOut, op: &str) -> Result<(), PrintError> {
    let a = &a.in_mode(out.mode("x86"));
    let i = choose(rows, a, op)?;
    let (b, fixups) = bytes(&rows[i], a, op)?;
    out.bytes(&b);
    for (at, kind, t, addend) in fixups {
        out.fixup(at, kind, t, addend);
    }
    if let Some(f) = a.falls {
        out.falls_to(f);
    }
    Ok(())
}

/// 按行 `r` 读出的操作数的种类（行里写的；内存为行定的宽度）
fn row_cls(r: &Row) -> Vec<Opnd> {
    r.ops
        .iter()
        .map(|c| match *c {
            Opnd::MB(n, _) => Opnd::M(n),
            Opnd::VM(e, _) => Opnd::M(u16::from(e)),
            c => c,
        })
        .collect()
}

/// 按行 `r` 读 `b`：给出操作数、条件码、掩码等与字节数（不合这一行为 `None`）
///
/// `mode` 只看 [`Args::mode`]；`a67`：前缀串里有 `67`（64 位模式照 64 位读，由 `decode` 补记 32 位寻址）
fn read_row(r: &Row, b: &[u8], mode: &Args, a67: bool) -> Option<(Vec<Arg>, u8, Ext, usize)> {
    let no_rex = mode.mode.no_rex();
    // 读 ModRM 用的地址宽度
    let abits = match (mode.mode.bits(), a67) {
        (64, _) => 64,
        (32, true) => 16,
        (16, true) => 32,
        (bits, _) => bits,
    };
    if r.vx.esc != Esc::Legacy {
        return read_vrow(r, b, abits);
    }
    // 行里的 `67`（地址宽度由寄存器定的行）由 `decode` 从前缀串里取走，这里不比
    let prefix = row_prefix(r, mode.mode);
    let pre = prefix.iter().filter(|x| **x != 0x67);
    let mut at = pre.clone().count();
    if !b.get(..at)?.iter().eq(pre) {
        return None;
    }
    // rex：低 4 位 W R X B，第 4..6 位 B4 X4 R4（REX2）
    let mut opcode: &[u8] = &r.opcode;
    let rex = match b.get(at) {
        // 32 位模式里 40..4F 是 inc / dec
        Some(&x) if x & 0xF0 == 0x40 && !no_rex && r.deco & REX2 == 0 => {
            at += 1;
            x & 0x0F
        }
        // REX2：M0 须与行的表一致（M0 代替 `0F`）
        Some(0xD5) if !no_rex => {
            let p = *b.get(at + 1)?;
            let m0 = p >> 7;
            if rex2_map_of(r) != Some(m0) {
                return None;
            }
            opcode = &opcode[usize::from(m0)..];
            at += 2;
            p & 0x7F
        }
        _ if r.deco & REX2 != 0 => return None,
        _ => 0,
    };
    if (rex & 8 != 0) != r.w {
        return None;
    }
    let n = opcode.len();
    let got = b.get(at..at + n)?;
    let (head, last) = (&opcode[..n - 1], opcode[n - 1]);
    if got[..n - 1] != *head {
        return None;
    }
    let (low, cc) = match r.plus {
        Plus::None if got[n - 1] == last => (0, 0),
        Plus::R if got[n - 1] & !7 == last => (got[n - 1] & 7 | (rex & 1) << 3 | (rex >> 4 & 1) << 4, 0),
        Plus::Cc if got[n - 1] & !15 == last => (0, got[n - 1] & 15),
        _ => return None,
    };
    at += n;
    let mut reg = None;
    let mut rm = None;
    if r.reg != RegField::None {
        let (rg, m, len) = modrm(b.get(at..)?, rex, abits, 0)?;
        if let RegField::Digit(d) = r.reg
            && rg != d
        {
            return None;
        }
        reg = Some(rg);
        rm = Some(m);
        at += len;
    }
    // 两个立即数：都按无符号读
    let mut imm2 = None;
    let imm = match r.imm {
        ImmKind::None => None,
        k @ (ImmKind::IwIb | ImmKind::IbIb | ImmKind::IwIw | ImmKind::IdIw) => {
            let n = k.len() - k.len2();
            let le = |x: &[u8]| x.iter().rev().fold(0i64, |acc, x| acc << 8 | i64::from(*x));
            let v = le(b.get(at..at + n)?);
            imm2 = Some(le(b.get(at + n..at + k.len())?));
            at += k.len();
            Some(v)
        }
        k => {
            let n = if r.en.contains(&Slot::Moffs) && abits == 16 {
                2
            } else if k == ImmKind::Cd && mode.mode == Mode::M16 && r.osz != 32 {
                2
            } else {
                k.len()
            };
            let v = read_imm(b.get(at..)?, n)?;
            at += n;
            Some(v)
        }
    };
    let ops = r
        .en
        .iter()
        .enumerate()
        .map(|(i, s)| match s {
            Slot::Str => {
                let dst = matches!(r.ops.get(i), Some(Opnd::Str(_, true)));
                let base = Some(if dst { 7 } else { 6 });
                Some(Arg::Mem(MemPhys { base, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, a32: abits == 32, seg: dst.then_some(0), vsib: 0, a16: abits == 16 }))
            }
            Slot::Reg => Some(Arg::Reg(reg?)),
            Slot::Rm => Some(match rm.clone()? {
                Rm::Reg(n) => Arg::Reg(n),
                Rm::Mem(m) => Arg::Mem(m),
            }),
            Slot::Opc => Some(Arg::Reg(low)),
            Slot::Acc => Some(Arg::Reg(0)),
            // 按位宽解释（64 位的 `id` 符号扩展，`iw` / `ib` 已是有符号）
            Slot::Imm if imm2.is_some() => Some(Arg::Imm(imm?)),
            Slot::Imm2 => Some(Arg::Imm(imm2?)),
            Slot::Imm => Some(Arg::Imm(match (r.size, r.imm) {
                (8, _) => imm? as i8 as i64,
                (16, _) => imm? as i16 as i64,
                (32, ImmKind::Ib) => imm?,
                (32, _) => imm? as i32 as i64,
                _ => imm?,
            })),
            Slot::Rel => Some(Arg::Rel(Rel::Offset(imm?))),
            Slot::Fixed => Some(Arg::Imm(0)),
            // 4 字节地址按无符号（同 llvm-mc）
            Slot::Moffs => {
                let v = if abits == 16 { i64::from(imm? as u16) } else if r.imm == ImmKind::Id { i64::from(imm? as u32) } else { imm? };
                Some(Arg::Mem(MemPhys { base: None, index: None, scale: 1, disp: Disp::Imm(v), rip: false, disp_len: 0, sib: false, a32: false, seg: None, vsib: 0, a16: abits == 16 && mode.mode != Mode::M16 }))
            }
            Slot::V | Slot::Is4 => None,
        })
        .collect::<Option<Vec<_>>>()?;
    if let Some(x) = r.suffix {
        if *b.get(at)? != x {
            return None;
        }
        at += 1;
    }
    Some((ops, cc, Ext { cls: row_cls(r), ..Ext::default() }, at))
}

/// 按 VEX / EVEX 行 `r` 读 `b`
fn read_vrow(r: &Row, b: &[u8], abits: u8) -> Option<(Vec<Arg>, u8, Ext, usize)> {
    let long = matches!(r.imm, ImmKind::Iw | ImmKind::Id);
    let has_imm = r.imm != ImmKind::None && !long;
    let vsib = r.en.iter().position(|s| *s == Slot::Rm).and_then(|i| r.ops.get(i)).map_or(0, |c| if let Opnd::VM(_, l) = c { l + 1 } else { 0 });
    let (mut raw, mut len) = vex_decode(b, has_imm, 1, abits, vsib, r.reg != RegField::None)?;
    let mut wide = None;
    if long {
        wide = Some(read_imm(b.get(len..)?, r.imm.len())?);
        len += r.imm.len();
        raw.imm = None;
    }
    if raw.evex != (r.vx.esc == Esc::Evex) || raw.map != r.vx.map || raw.pp != r.vx.pp || raw.opcode != r.opcode[0] {
        return None;
    }
    if r.vx.w.is_some_and(|w| w != raw.w) {
        return None;
    }
    if let RegField::Digit(d) = r.reg
        && raw.reg != d
    {
        return None;
    }
    // ccmp / ctest：scc 在 V̄' 与 aaa，dfv 在 vvvv（不取反）
    let mut dfv = None;
    if let Some(scc) = r.vx.scc {
        if (raw.aaa & 7) | ((raw.vvvv >> 4 & 1) ^ 1) << 3 != scc {
            return None;
        }
        dfv = Some(!raw.vvvv & 15);
        raw.aaa = 0;
        raw.vvvv = 0;
    }
    // APX 的 ND / NF 位须与行一致，读过就清掉（不是舍入 / 广播 / 掩码）
    if r.vx.nd || r.vx.nf || r.vx.map == 4 {
        if raw.b != r.vx.nd || (raw.aaa & 4 != 0) != r.vx.nf {
            return None;
        }
        raw.b = false;
        raw.aaa &= !4;
    }
    // 没有 ModRM 的行（`vzeroupper`）：没有操作数
    if r.reg == RegField::None {
        return (raw.vvvv == 0 && raw.l == r.vx.l.unwrap_or(0) && !raw.evex).then(|| (Vec::new(), 0, Ext { cls: row_cls(r), vex3: raw.vex3, ..Ext::default() }, len));
    }
    let at = r.en.iter().position(|s| *s == Slot::Rm)?;
    let mem = matches!(raw.rm, Rm::Mem(_));
    let mut ext = Ext { cls: row_cls(r), mask: raw.aaa, zero: raw.z, rc: Rc::None, vex3: raw.vex3, dfv, loose: 0 };
    let bcst = raw.b && mem;
    if (raw.aaa != 0 && r.deco & MASK == 0) || (raw.z && r.deco & ZERO == 0) || (raw.b && !mem && r.deco & (ER | SAE) == 0) {
        return None;
    }
    if raw.b && !mem {
        ext.rc = if r.deco & ER != 0 { Rc::ALL[usize::from(raw.l) + 1] } else { Rc::Sae };
    } else if raw.l != r.vx.l.unwrap_or(0) {
        return None;
    }
    if bcst {
        let Some(Opnd::MB(n, e)) = r.ops.get(at) else { return None };
        ext.cls[at] = Opnd::B(*n, *e);
    }
    // 位移：disp8 乘 N；EVEX 的 disp32 能压缩时记 `disp_len = 4`
    let rm = match raw.rm.clone() {
        Rm::Mem(mut m) if raw.evex => {
            let n = i64::from(disp_n(r, r.ops.get(at), bcst));
            let pre = match b[0] {
                0xC5 => 2,
                0xC4 => 3,
                _ => 4,
            };
            if let Disp::Imm(v) = m.disp {
                match b.get(pre + 1).map(|x| x >> 6) {
                    Some(1) => {
                        m.disp = Disp::Imm(v * n);
                        m.disp_len = 0;
                    }
                    Some(2) => m.disp_len = if v != 0 && v % n == 0 && i8::try_from(v / n).is_ok() { 4 } else { 0 },
                    _ => {}
                }
            }
            Rm::Mem(m)
        }
        rm => rm,
    };
    // sibmem：须有 SIB 字节；编码总带它，读出的不再记
    let rm = match rm {
        Rm::Mem(m) if r.deco & FSIB != 0 => {
            if m.rip || (m.index.is_none() && !m.sib && m.base.is_some_and(|x| x & 7 != 4)) {
                return None;
            }
            Rm::Mem(MemPhys { sib: false, ..m })
        }
        rm => rm,
    };
    let imm = raw.imm.unwrap_or(0);
    let is4 = r.en.contains(&Slot::Is4);
    let ops = r
        .en
        .iter()
        .map(|s| match s {
            Slot::Reg => Some(Arg::Reg(raw.reg)),
            Slot::V => Some(Arg::Reg(raw.vvvv)),
            Slot::Rm => Some(match rm.clone() {
                Rm::Reg(n) => Arg::Reg(n),
                Rm::Mem(m) => Arg::Mem(m),
            }),
            Slot::Imm => Some(Arg::Imm(wide.unwrap_or_else(|| i64::from(if is4 { imm & 15 } else { imm })))),
            Slot::Is4 => Some(Arg::Reg(imm >> 4)),
            Slot::Fixed => Some(Arg::Imm(0)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some((ops, 0, ext, len))
}

/// 解码：依次试各行，读得出、按同一行重新编码逐字节一致的第一行
pub(super) fn decode(rows: &[Row], p: &McCursor<'_>, op: &str) -> Result<Decoded, ParseError> {
    let all = p.peek_bytes();
    let mode = Args::default().in_mode(p.mode());
    // 开头的前缀串里取出段超越与 `67`（64 位模式里是 32 位寻址），其余（`66` `F2` `F3`）照样按行读
    let (mut seg, mut a67, mut skipped) = (None, false, 0);
    let mut b: Vec<u8> = Vec::with_capacity(all.len());
    let mut prefix = true;
    for &x in all {
        if prefix {
            if let Some(s) = [0x26, 0x2E, 0x36, 0x3E, 0x64, 0x65].iter().position(|p| *p == x) {
                if seg.is_some() {
                    return p.err(format!("{op}: 段前缀重复"));
                }
                seg = Some(s as u8);
                skipped += 1;
                continue;
            }
            if x == 0x67 && !a67 {
                a67 = true;
                skipped += 1;
                continue;
            }
            prefix = matches!(x, 0x66 | 0xF2 | 0xF3 | 0xF0);
        }
        b.push(x);
    }
    // `notrack`（3E）的行：3E 是行的前缀，不是段超越
    let with_3e: Vec<u8> = if seg == Some(3) { core::iter::once(0x3E).chain(b.iter().copied()).collect() } else { Vec::new() };
    // 有 3E 时先试 `notrack` 的行（同 llvm-mc：间接调用 / 跳转前的 3E 读成 notrack，不是 `ds:`）
    let is_notrack = |r: &Row| r.vx.esc == Esc::Legacy && (r.prefix.contains(&0x3E) || (r.opcode.len() > 1 && r.opcode[0] == 0x3E));
    let order = rows.iter().enumerate().filter(|(_, r)| seg == Some(3) && is_notrack(r)).chain(rows.iter().enumerate().filter(|(_, r)| !(seg == Some(3) && is_notrack(r))));
    for (i, r) in order {
        let notrack = is_notrack(r);
        if notrack && seg != Some(3) {
            continue;
        }
        let (src, seg) = if notrack { (&with_3e, None) } else { (&b, seg) };
        let Some((mut ops, cc, ext, len)) = read_row(r, src, &mode, a67) else { continue };
        let len = if notrack { len - 1 } else { len };
        if let Some(s) = seg {
            // r/m 的内存，或串指令的源
            let at = r.en.iter().position(|x| matches!(x, Slot::Rm | Slot::Moffs)).or_else(|| r.en.iter().zip(&r.ops).position(|(x, c)| *x == Slot::Str && matches!(c, Opnd::Str(_, false))));
            let Some(Arg::Mem(m)) = at.and_then(|k| ops.get_mut(k)) else { continue };
            m.seg = Some(s);
        }
        if a67 && mode.mode == Mode::M16 {
            // 16 位模式里的 `67` 是 32 位寻址
            for x in &mut ops {
                if let Arg::Mem(m) = x
                    && r.en.contains(&Slot::Rm)
                {
                    m.a32 = true;
                }
            }
        } else if a67 && mode.mode == Mode::M32 {
            // 32 位模式里的 `67` 是 16 位寻址：由读出的 ModRM / 串 / moffs 定；寄存器定宽的行不收
            if a32_row(r) {
                continue;
            }
        } else if a67 {
            let mut regs = false;
            for x in &mut ops {
                if let Arg::Mem(m) = x {
                    if m.base.is_some() || m.index.is_some() || m.rip {
                        // `[eip]`：rip 相对的 32 位寻址
                        m.a32 = true;
                        regs = true;
                    } else if r.en.contains(&Slot::Rm) && !a32_row(r) {
                        // 没有寄存器：`[1*eiz + N]`（带 SIB）
                        m.a32 = true;
                        m.sib = true;
                        regs = true;
                    }
                }
            }
            if !regs && !a32_row(r) {
                continue;
            }
        } else if a32_row(r) && mode.mode != Mode::M32 {
            continue;
        }
        let len = len + skipped;
        let a = Args { size: r.size, ops, cc, row: Some(i), group: r.group, falls: None, ext, ..mode.clone() };
        if bytes(r, &a, op).is_ok_and(|(again, _)| again == all[..len]) {
            let canonical = choose(rows, &Args { row: None, ..a.clone() }, op) == Ok(i);
            return Ok(Decoded { row: i, canonical, size: r.size, ops: a.ops, cc, len, ext: a.ext, stack: 0 });
        }
    }
    p.err(format!("不是 {op} 的编码"))
}


/// [`EncVariant`] 的最高位：`{vex3}`
const VEX3: u8 = 0x80;

/// 行的前缀里写了 `67`：地址宽度 32 位由寄存器定（`enqcmd r32, m512`、`umonitor r32`）；
/// 64 位模式出 `67`，32 位模式不出
fn a32_row(r: &Row) -> bool {
    r.prefix.contains(&0x67)
}

/// 系统寄存器（[`Opnd::Sys`]）的名字
fn sys_name(k: u8, n: u8) -> String {
    match k {
        0 => String::from(SEGS.get(usize::from(n)).copied().unwrap_or("?")),
        1 => format!("cr{n}"),
        _ => format!("dr{n}"),
    }
}

/// 汇编里的系统寄存器：（种类，编号）
fn sys_of(w: &str) -> Option<(u8, u8)> {
    if let Some(n) = SEGS.iter().position(|s| *s == w) {
        return Some((0, n as u8));
    }
    let (k, num) = if let Some(n) = w.strip_prefix("cr") { (1, n) } else { (2, w.strip_prefix("dr")?) };
    let n: u8 = num.parse().ok().filter(|n| *n < 16)?;
    (num == format!("{n}")).then_some((k, n))
}

/// 行里写死的操作数 `r` 与读到的一致（不是写死的总是一致）
fn lit_fits(r: Opnd, c: Opnd, x: &Arg) -> bool {
    let Opnd::Lit(s) = r else { return true };
    match x {
        Arg::Imm(v) => s.parse::<i64>().ok() == Some(*v),
        Arg::Reg(n) => match c {
            Opnd::R(_) => Gpr::from_asm(s).is_some_and(|g| (Opnd::R(g.size.bits() as u8), g.num) == (c, Some(*n))),
            Opnd::V(0) => Vreg::from_asm(s).is_some_and(|v| v.num == Some(*n) && v.width.bits() == 128),
            Opnd::ST => s == "st" && *n == 0,
            Opnd::Sys(k) => sys_of(s) == Some((k, *n)),
            _ => false,
        },
        _ => false,
    }
}

/// 汇编里内存宽度关键字（`xmmword ptr`）的字节数
fn ptr_bytes(w: &str) -> Option<u16> {
    Some(match w {
        "byte" => 1,
        "word" => 2,
        "dword" => 4,
        "fword" => 6,
        "qword" => 8,
        "tbyte" => 10,
        "xmmword" => 16,
        "ymmword" => 32,
        "zmmword" => 64,
        _ => return None,
    })
}

/// 字节数对应的宽度关键字
fn ptr_name(n: u16) -> &'static str {
    match n {
        1 => "byte",
        2 => "word",
        4 => "dword",
        6 => "fword",
        8 => "qword",
        10 => "tbyte",
        16 => "xmmword",
        32 => "ymmword",
        _ => "zmmword",
    }
}

/// 汇编里的一个操作数（寄存器、内存或立即数）
fn asm_operand(p: &mut AsmCursor<'_>) -> Result<(Opnd, Arg), ParseError> {
    p.ws();
    let save = p.pos();
    if p.eat("[") {
        p.reset(save);
        return Ok((Opnd::M(0), Arg::Mem(Mem::asm_phys(p)?)));
    }
    if p.eat("-") {
        p.reset(save);
        return Ok((Opnd::Ib, Arg::Imm(asm_int(p)?)));
    }
    let w = p.word()?;
    if w.starts_with(|c: char| c.is_ascii_digit()) {
        p.reset(save);
        return Ok((Opnd::Ib, Arg::Imm(asm_int(p)?)));
    }
    // 不写宽度、带段超越的内存（`gs:[rax]`）
    if SEGS.contains(&w) && p.eat(":") {
        p.reset(save);
        return Ok((Opnd::M(0), Arg::Mem(Mem::asm_phys(p)?)));
    }
    if let Some(n) = ptr_bytes(w) {
        p.expect("ptr")?;
        return Ok((Opnd::M(n), Arg::Mem(Mem::asm_phys(p)?)));
    }
    if let Some(v) = Vreg::from_asm(w) {
        let l = match v.width.bits() {
            128 => 0,
            256 => 1,
            _ => 2,
        };
        return Ok((Opnd::V(l), Arg::Reg(v.num.unwrap_or(0))));
    }
    if let Some(k) = Kreg::from_asm(w) {
        return Ok((Opnd::K, Arg::Reg(k.num.unwrap_or(0))));
    }
    if let Some(m) = Mmx::from_asm(w) {
        return Ok((Opnd::MM, Arg::Reg(m.num.unwrap_or(0))));
    }
    if let Some(t) = Tmm::from_asm(w) {
        return Ok((Opnd::T, Arg::Reg(t.num.unwrap_or(0))));
    }
    // x87：`st(i)`，`st` 即 `st(0)`
    if w == "st" {
        if !p.eat("(") {
            return Ok((Opnd::ST, Arg::Reg(0)));
        }
        let i = asm_int(p)?;
        p.expect(")")?;
        return match u8::try_from(i) {
            Ok(i) if i < 8 => Ok((Opnd::ST, Arg::Reg(i))),
            _ => p.err("st(i) 的 i 只能是 0..7"),
        };
    }
    if let Some(g) = Gpr::from_asm(w) {
        return Ok((Opnd::R(g.size.bits() as u8), Arg::Reg(g.num.unwrap_or(0))));
    }
    if let Some((k, n)) = sys_of(w) {
        return Ok((Opnd::Sys(k), Arg::Reg(n)));
    }
    p.reset(save);
    p.err(format!("不认识的操作数 `{w}`"))
}

/// `{..}` 里的修饰（已吃掉 `{`）：写进 `e`，广播的份数写进 `bcst`
fn asm_deco(p: &mut AsmCursor<'_>, e: &mut Ext, bcst: &mut Option<u16>) -> Result<(), ParseError> {
    let w = p.word()?;
    match w {
        "z" => e.zero = true,
        "sae" => e.rc = Rc::Sae,
        "rn" | "rd" | "ru" | "rz" => {
            p.expect("-")?;
            if p.word()? != "sae" {
                return p.err("应为 `-sae`");
            }
            e.rc = match w {
                "rn" => Rc::Rn,
                "rd" => Rc::Rd,
                "ru" => Rc::Ru,
                _ => Rc::Rz,
            };
        }
        _ => {
            if let Some(n) = w.strip_prefix("1to").and_then(|n| n.parse::<u16>().ok()) {
                *bcst = Some(n);
            } else if let Some(k) = Kreg::from_asm(w) {
                e.mask = k.num.unwrap_or(0);
                if e.mask == 0 {
                    return p.err("k0 不能作写掩码");
                }
            } else {
                return p.err(format!("不认识的修饰 `{{{w}}}`"));
            }
        }
    }
    p.expect("}")
}

/// 汇编读入（行带 Instruction 列的 op）：读一条指令，结果同 [`decode`]（`len` 为 0）。
/// 可带 `{vex}` / `{evex}` 前缀强制编码方式（记成 `enc`）。
pub(super) fn asm_parse(rows: &[Row], p: &mut AsmCursor<'_>, op: &str) -> Result<Decoded, ParseError> {
    let disp = asm_disp_hint(p);
    let vex3 = p.eat("{vex3}");
    let nf = p.eat("{nf}");
    let force = if p.eat("{vex}") || vex3 {
        Some(Esc::Vex)
    } else if p.eat("{evex}") {
        Some(Esc::Evex)
    } else {
        None
    };
    let first = p.word()?;
    // `rep` / `repne`（及别名 `repe` `repz` `repnz`）连同后面的助记符
    let mn = match first {
        "rep" | "repe" | "repz" => format!("rep {}", p.word()?),
        "repne" | "repnz" => format!("repne {}", p.word()?),
        "lock" => format!("lock {}", p.word()?),
        "notrack" => format!("notrack {}", p.word()?),
        w => String::from(w),
    };
    let mn = mn.as_str();
    let mut ops: Vec<(Opnd, Arg)> = Vec::new();
    let mut e = Ext::default();
    // APX `ccmp` / `ctest` 的 `{dfv=of,sf}`（不成立时写的标志）：在操作数之前，后面不跟逗号
    if p.eat("{dfv") {
        p.expect("=")?;
        let mut bits = 0;
        if !p.eat("}") {
            loop {
                bits |= match p.word()? {
                    "of" => 8,
                    "sf" => 4,
                    "zf" => 2,
                    "cf" => 1,
                    w => return p.err(format!("dfv 里不认识 `{w}`")),
                };
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("}")?;
        }
        e.dfv = Some(bits);
    }
    let save = p.pos();
    if p.end_line().is_err() {
        p.reset(save);
        loop {
            if p.eat("{") {
                let mut b = None;
                asm_deco(p, &mut e, &mut b)?;
            } else {
                ops.push(asm_operand(p)?);
                while p.eat("{") {
                    let mut b = None;
                    asm_deco(p, &mut e, &mut b)?;
                    if let (Some(n), Some((c, _))) = (b, ops.last_mut())
                        && let Opnd::M(m) = *c
                    {
                        *c = Opnd::B(m * n, u8::try_from(m).unwrap_or(0));
                    }
                }
            }
            if !p.eat(",") {
                break;
            }
        }
        p.end_line()?;
    }
    let mem = ops.iter().any(|(_, x)| matches!(x, Arg::Mem(_)));
    for (_, x) in &mut ops {
        if let Arg::Mem(m) = x {
            m.force_disp(disp);
        }
    }
    e.vex3 = vex3;
    let given = ops;
    // 内存不写宽度（`jmp [addr]`）时几种宽度的行都合用：取编码最短的（模式的缺省宽度，同 llvm-mc）
    let no_width = given.iter().any(|(c, x)| *c == Opnd::M(0) && matches!(x, Arg::Mem(_)));
    let mut shortest: Option<((usize, usize), Decoded)> = None;
    let mut first: Option<Decoded> = None;
    // 强制编码方式时：合用的强制行里取最短的（同长取立即数短的，同 [`choose`]）
    let mut best: Option<((usize, usize), Decoded)> = None;
    // 合用的行里取编码时会取的那行（`push 1000` 不取 `{alt}` 的 16 位行）；不是它就记下读到的第一行
    for (i, r) in rows.iter().enumerate() {
        if force.is_some_and(|f| r.vx.esc != f) || (force.is_none() && r.deco & FORCE != 0) || (r.deco & NFASM != 0) != nf {
            continue;
        }
        // 谓词写在助记符里：立即数补在 Op/En 的立即数位置
        let mut ops = given.clone();
        if r.mnemonic != mn {
            let (Some(v), Some(at)) = (r.cc.alias(mn, &r.mnemonic), r.en.iter().position(|s| *s == Slot::Imm)) else { continue };
            if at > ops.len() {
                continue;
            }
            ops.insert(at, (Opnd::Ib, Arg::Imm(i64::from(v))));
        }
        if r.ops.len() != ops.len() {
            continue;
        }
        let ok = ops.iter().zip(&r.ops).zip(&r.en).all(|(((c, x), rc), s)| class_fits(*rc, *c) && fits(r, *s, Some(*rc), x, false) && lit_fits(*rc, *c, x));
        if !ok || !deco_fits(r, &e, mem) {
            continue;
        }
        let cls = ops
            .iter()
            .zip(&r.ops)
            .map(|((c, _), rc)| match (c, rc) {
                (Opnd::M(0), Opnd::M(n) | Opnd::MB(n, _)) => Opnd::M(*n),
                (Opnd::M(0), Opnd::VM(e, _)) => Opnd::M(u16::from(*e)),
                (c, _) => *c,
            })
            .collect();
        let a = Args { size: r.size, ops: ops.iter().map(|(_, x)| x.clone()).collect(), row: force.map(|_| i), group: r.group, ext: Ext { cls, ..e.clone() }, ..Args::default().in_mode(p.mode()) };
        let Ok((len, _)) = bytes(r, &a, op).map(|(b, _)| (b.len(), ())) else { continue };
        // 同样的操作数编码时会取别的行（如只差写死的段寄存器 `push cs` / `push ds`）：记下这一行
        let canonical = choose(rows, &Args { row: None, ..a.clone() }, op) == Ok(i);
        // `{alt}` 的行汇编里不取（llvm-mc 也取不到，如 64 位模式的 `push imm16`）：让同助记符的别的 op 读
        if r.deco & ALT != 0 && force.is_none() {
            continue;
        }
        let stack = if no_width { a.mode.bits() } else { 0 };
        let d = Decoded { row: i, canonical, size: r.size, ops: a.ops, cc: 0, len: 0, ext: a.ext, stack };
        if force.is_some() {
            let key = (len, r.imm.len());
            if best.as_ref().is_none_or(|(k, _)| key < *k) {
                best = Some((key, d));
            }
            continue;
        }
        if canonical && no_width {
            let key = (len, r.imm.len());
            if shortest.as_ref().is_none_or(|(k, _)| key < *k) {
                shortest = Some((key, d));
            }
            continue;
        }
        if canonical {
            return Ok(d);
        }
        first.get_or_insert(d);
    }
    if let Some(d) = best.or(shortest).map(|(_, d)| d).or(first) {
        return Ok(d);
    }
    p.reset(save);
    p.err(format!("{op}: 操作数不合 `{mn}` 的任何一种写法"))
}

/// 汇编打印（行带 Instruction 列的 op）：按编码时会取的那行写
pub(super) fn asm_print(rows: &[Row], a: &Args, p: &AsmPrinter, op: &str) -> Result<String, PrintError> {
    // 按方言的模式取行；不知道模式时（单条打印）64 位模式编不了的（`N.E.` 的行、32 位寻址的绝对地址）按 32 位模式取行
    let a = &a.in_mode(p.mode("x86"));
    let m32 = Args { mode: Mode::M32, ..a.clone() };
    let a = if a.mode.no_rex() || choose(rows, a, op).is_ok() { a } else { &m32 };
    let i = choose(rows, a, op)?;
    let r = &rows[i];
    // 强制的行与缺省不同时写 `{vex}` / `{evex}`
    let forced = |esc: Esc| match esc {
        Esc::Vex => "{vex} ",
        Esc::Evex => "{evex} ",
        Esc::Legacy => "",
    };
    let prefix = match (a.row, choose(rows, &Args { row: None, ..a.clone() }, op)) {
        _ if a.ext.vex3 && r.vx.esc == Esc::Vex => "{vex3} ",
        // 强制的行只在汇编写了前缀时取
        _ if r.deco & FORCE != 0 => forced(r.vx.esc),
        (Some(_), Ok(j)) if rows[j].vx.esc != r.vx.esc => forced(r.vx.esc),
        _ => "",
    };
    let prefix = if r.deco & NFASM != 0 { format!("{{nf}} {prefix}") } else { String::from(prefix) };
    let imm_at = r.en.iter().position(|s| *s == Slot::Imm);
    // 谓词能写进助记符就写进去，不写立即数
    let alias = match imm_at.and_then(|k| a.ops.get(k)) {
        Some(Arg::Imm(v)) => r.cc.spell(&r.mnemonic, *v),
        _ => None,
    };
    let mut parts: Vec<String> = Vec::new();
    for (k, (c, x)) in r.ops.iter().zip(&a.ops).enumerate() {
        if Some(k) == imm_at && a.ext.rc != Rc::None {
            parts.push(String::from(a.ext.rc.text()));
        }
        if Some(k) == imm_at && alias.is_some() {
            continue;
        }
        let mut t = match (x, c) {
            (Arg::Reg(n), Opnd::V(l)) => format!("{}{n}", ["xmm", "ymm", "zmm"][usize::from(*l).min(2)]),
            (Arg::Reg(n), Opnd::K) => format!("k{n}"),
            (Arg::Reg(n), Opnd::MM) => format!("mm{n}"),
            (Arg::Reg(n), Opnd::T) => format!("tmm{n}"),
            (Arg::Reg(n), Opnd::ST) => format!("st({n})"),
            (Arg::Reg(n), Opnd::Sys(k)) => sys_name(*k, *n),
            (Arg::Reg(n), Opnd::R(bits)) => {
                let size = Size::from_bits(i64::from(*bits)).ok_or_else(|| PrintError::new(format!("{op}: 位宽不对")))?;
                String::from(Gpr::new(size, *n).asm_name().unwrap_or("?"))
            }
            (Arg::Mem(m), Opnd::Str(n, _)) => format!("{} ptr {}", ptr_name(*n), m.asm()),
            (Arg::Mem(m), Opnd::M(0)) => m.asm(),
            (Arg::Mem(m), Opnd::M(n)) => format!("{} ptr {}", ptr_name(*n), m.asm()),
            // 变址的位宽按行写（值可能是同一寄存器另一位宽的）
            (Arg::Mem(m), Opnd::VM(e, l)) => format!("{} ptr {}", ptr_name(u16::from(*e)), MemPhys { vsib: l + 1, ..m.clone() }.asm()),
            (Arg::Mem(m), Opnd::MB(n, e)) => match a.ext.cls.get(k) {
                Some(Opnd::B(..)) => format!("{} ptr {}{{1to{}}}", ptr_name(u16::from(*e)), m.asm(), n / u16::from((*e).max(1))),
                _ => format!("{} ptr {}", ptr_name(*n), m.asm()),
            },
            (_, Opnd::Lit(s)) => String::from(*s),
            (Arg::Imm(v), Opnd::I(_)) => format!("{v}"),
            (Arg::Imm(v), _) => format!("{}", *v as u8),
            _ => return Err(PrintError::new(format!("{op}: 第 {} 个操作数与写法不合", k + 1))),
        };
        if k == 0 && a.ext.mask != 0 {
            t.push_str(&format!(" {{k{}}}", a.ext.mask));
        }
        if k == 0 && a.ext.zero {
            t.push_str(" {z}");
        }
        parts.push(t);
    }
    if imm_at.is_none() && a.ext.rc != Rc::None {
        parts.push(String::from(a.ext.rc.text()));
    }
    // ccmp / ctest：`{dfv=of,sf}` 在操作数之前
    let dfv = match (r.vx.scc, a.ext.dfv) {
        (Some(_), Some(d)) => {
            let names: Vec<&str> = [(8, "of"), (4, "sf"), (2, "zf"), (1, "cf")].iter().filter(|(b, _)| d & b != 0).map(|(_, n)| *n).collect();
            format!("{{dfv={}}} ", names.join(","))
        }
        _ => String::new(),
    };
    Ok(format!("{prefix}{} {dfv}{}", alias.as_deref().unwrap_or(&r.mnemonic), parts.join(", ")).trim_end().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(opcode: &[u8], reg: RegField, imm: ImmKind, en: &[Slot]) -> Row {
        Row { size: 32, prefix: Vec::new(), w: false, opcode: opcode.to_vec(), plus: Plus::None, reg, imm, en: en.to_vec(), vx: LEGACY, mnemonic: String::new(), ops: Vec::new(), deco: 0, osz: 32, n: 0, cc: Cc::None, suffix: None, group: 0 }
    }

    fn add() -> [Row; 3] {
        [
            row(&[0x05], RegField::None, ImmKind::Id, &[Slot::Acc, Slot::Imm]),
            row(&[0x81], RegField::Digit(0), ImmKind::Id, &[Slot::Rm, Slot::Imm]),
            row(&[0x83], RegField::Digit(0), ImmKind::Ib, &[Slot::Rm, Slot::Imm]),
        ]
    }

    fn args(r: u8, v: i64) -> Args {
        Args { size: 32, ops: alloc::vec![Arg::Reg(r), Arg::Imm(v)], ..Args::default() }
    }

    #[test]
    fn shortest() {
        let add = add();
        assert_eq!(choose(&add, &args(0, 1), "t"), Ok(2));
        assert_eq!(choose(&add, &args(0, 1000), "t"), Ok(0));
        assert_eq!(choose(&add, &args(1, 1000), "t"), Ok(1));
        assert_eq!(bytes(&add[1], &args(9, 1000), "t").map(|b| b.0), Ok(alloc::vec![0x41, 0x81, 0xC1, 0xE8, 0x03, 0, 0]));
    }
}

/// 带 `op_en` 的 op 的编码串：op 宏原样给出（不在编译期解析），[`X86::register_sdm`](super::X86::register_sdm) 登记，第一次用到时解析
pub(super) trait SdmSource {
    const SDM_SRC: SdmSrc;
}

const NO_TABLE: &str = "x86 编码表没有设上：SDM 形式的 op 须经注册的方言读写（分派时设表），且方言要带编解码（X86::default()，不是 X86::ir()）";

impl AsmPrinter {
    /// 当前 op 的编码表（第一次用到时解析、分派时设上）
    pub(super) fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        self.sdm().expect(NO_TABLE)
    }
}

impl AsmCursor<'_> {
    /// 当前 op 的编码表（第一次用到时解析、分派时设上）
    pub(super) fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        self.sdm().expect(NO_TABLE)
    }
}

impl McCursor<'_> {
    /// 当前 op 的编码表（第一次用到时解析、分派时设上）
    pub(super) fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        self.sdm().expect(NO_TABLE)
    }
}

impl McOut<'_> {
    /// 当前 op 的编码表（第一次用到时解析、分派时设上）
    pub(super) fn sdm_rows(&self) -> alloc::sync::Arc<SdmTable> {
        self.sdm().expect(NO_TABLE)
    }
}

// 带 Instruction 列的 op（SdmInsn）同时是 SdmOp：机器码读写对两种一样
impl<'a, T: SdmInsn<'a>> SdmOp<'a> for T {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        <T as SdmInsn<'a>>::sdm_args(self, ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        <T as SdmInsn<'a>>::from_sdm(d, ssa, p)
    }
}

// 机器码读写：按编码表解码 / 编码，字段转换由 op 的 SdmOp 给出。判定模式在编码表里，常量为空
impl<'a, T: SdmOp<'a>> MCParse<'a> for T {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let t = p.sdm_rows();
        let d = decode(&t, p, t.op)?;
        p.advance(d.len);
        <T as SdmOp<'a>>::from_sdm(d, ssa, p)
    }
}

impl<T: for<'a> SdmOp<'a>> MCPrint for T {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let a = <T as SdmOp<'_>>::sdm_args(self, ssa)?;
        let t = out.sdm_rows();
        encode(&t, &a, out, t.op)
    }
}

// 汇编读写（带 Instruction 列的 op）：助记符在编码表里，常量为空
impl<'a, T: SdmInsn<'a>> AsmParse<'a> for T {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let t = p.sdm_rows();
        let d = asm_parse(&t, p, t.op)?;
        <T as SdmInsn<'a>>::from_sdm(d, ssa, p)
    }
}

impl<T: for<'a> SdmInsn<'a>> AsmPrint for T {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        let a = <T as SdmInsn<'_>>::sdm_args(self, ssa)?;
        let t = p.sdm_rows();
        asm_print(&t, &a, p, t.op)
    }
}
