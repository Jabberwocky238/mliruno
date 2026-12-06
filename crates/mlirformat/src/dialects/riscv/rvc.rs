//! 压缩指令（C 扩展，RV64C）的编码表与读写。不是 op。
//!
//! 压缩编码只是编码不同（SPEC 6.9）：每种 16 位形式（[`Rvc`]）展开成一条普通指令，归到那个 op，
//! 用 op 的选项 `c` 记下怎么编：
//!
//! - 没有 `c`：随方言——方言开了 C（[`C`]）且编得出就压（优先次序与 llvm-mc 相同），否则 4 字节；
//! - `c = 0`：不压；`c = 1`：必须压（汇编写成 `c.addi` 一类；编不出或方言没开 C 时报错）。
//!
//! 读机器码时 16 位字需要方言开 C；读出的 op 只在"随方言"编出的字节与原文不同时才记 `c`，保证逐字节读回。
//! 压缩跳转 `c.j` / `c.beqz` / `c.bnez` 射程不同，是单独的 op（`c_j`、`c_bcond`），不在这里的表里。

use alloc::format;
use alloc::string::String;

use mlircontext::{NamedAttr, Operation};

use super::common::{asm_int, int, int_attr};
use super::reg::{Fpr, Gpr, Reg};
use crate::{AsmCursor, ParseError, PrintError};

/// 方言机器码选项（[`Dialect::features`](crate::Dialect::features)）里的 C 扩展位
pub(super) const C: u64 = 1;

/// 方言开了 C
pub(super) const fn has_c(features: u64) -> bool {
    features & C != 0
}

/// 机器码开头是 16 位压缩指令（最低两位不是 11）
pub(super) const fn is_compressed(word: u64) -> bool {
    word & 3 != 3
}

/// 一种 16 位形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Rvc {
    Addi4spn,
    Fld,
    Lw,
    Ld,
    Fsd,
    Sw,
    Sd,
    Nop,
    Addi,
    Addiw,
    Li,
    Addi16sp,
    Lui,
    Srli,
    Srai,
    Andi,
    Sub,
    Xor,
    Or,
    And,
    Subw,
    Addw,
    Slli,
    Fldsp,
    Lwsp,
    Ldsp,
    Jr,
    Mv,
    Ebreak,
    Jalr,
    Add,
    Fsdsp,
    Swsp,
    Sdsp,
}

/// 展开后的操作数（物理编号；用不到的为 0）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ops {
    pub(super) rd: u8,
    pub(super) rs1: u8,
    pub(super) rs2: u8,
    pub(super) imm: i64,
}

/// 汇编写法
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// `c.nop`
    None,
    /// `c.addi rd, imm`
    RdImm,
    /// `c.addi4spn rd, sp, imm`
    RdSpImm,
    /// `c.add rd, rs2`
    RdRs2,
    /// `c.lw rd, imm(rs1)` / `c.sw rs2, imm(rs1)`（`sp` 形式同）
    Load,
    Store,
    /// `c.jr rs1`
    Rs1,
}

/// 立即数的位段：（立即数高位，低位，在指令中的最低位）
type Layout = &'static [(u32, u32, u32)];

const L_ADDI4SPN: Layout = &[(5, 4, 11), (9, 6, 7), (2, 2, 6), (3, 3, 5)];
const L_D: Layout = &[(5, 3, 10), (7, 6, 5)];
const L_W: Layout = &[(5, 3, 10), (2, 2, 6), (6, 6, 5)];
const L_CI: Layout = &[(5, 5, 12), (4, 0, 2)];
const L_ADDI16SP: Layout = &[(9, 9, 12), (4, 4, 6), (6, 6, 5), (8, 7, 3), (5, 5, 2)];
const L_DSP: Layout = &[(5, 5, 12), (4, 3, 5), (8, 6, 2)];
const L_WSP: Layout = &[(5, 5, 12), (4, 2, 4), (7, 6, 2)];
const L_SDSP: Layout = &[(5, 3, 10), (8, 6, 7)];
const L_SWSP: Layout = &[(5, 2, 9), (7, 6, 7)];
/// `c.j` 的位移
pub(super) const L_J: Layout = &[(11, 11, 12), (4, 4, 11), (9, 8, 9), (10, 10, 8), (6, 6, 7), (7, 7, 6), (3, 1, 3), (5, 5, 2)];
/// `c.beqz` / `c.bnez` 的位移
pub(super) const L_B: Layout = &[(8, 8, 12), (4, 3, 10), (7, 6, 5), (2, 1, 3), (5, 5, 2)];

/// 按位段把立即数散进指令
pub(super) const fn scatter(layout: Layout, imm: i64) -> u16 {
    let mut w = 0u32;
    let mut i = 0;
    while i < layout.len() {
        let (hi, lo, at) = layout[i];
        let width = hi - lo + 1;
        w |= ((imm as u32 >> lo) & ((1 << width) - 1)) << at;
        i += 1;
    }
    w as u16
}

/// 从指令里按位段收回立即数（`signed` 时最高位为符号位）
pub(super) const fn gather(layout: Layout, w: u16, signed: bool) -> i64 {
    let mut v = 0u32;
    let mut top = 0;
    let mut i = 0;
    while i < layout.len() {
        let (hi, lo, at) = layout[i];
        let width = hi - lo + 1;
        v |= ((w as u32 >> at) & ((1 << width) - 1)) << lo;
        if hi + 1 > top {
            top = hi + 1;
        }
        i += 1;
    }
    if signed {
        let s = 32 - top;
        ((v << s) as i32 >> s) as i64
    } else {
        v as i64
    }
}

/// 立即数放得进位段（散进去再收回来不变）
fn fits(layout: Layout, signed: bool, imm: i64) -> bool {
    gather(layout, scatter(layout, imm), signed) == imm
}

/// x8..=x15 的 3 位编号
const fn creg(n: u8) -> Option<u16> {
    if n >= 8 && n < 16 { Some((n - 8) as u16) } else { None }
}

const SP: u8 = 2;

impl Rvc {
    pub(super) const fn mnemonic(self) -> &'static str {
        match self {
            Self::Addi4spn => "c.addi4spn",
            Self::Fld => "c.fld",
            Self::Lw => "c.lw",
            Self::Ld => "c.ld",
            Self::Fsd => "c.fsd",
            Self::Sw => "c.sw",
            Self::Sd => "c.sd",
            Self::Nop => "c.nop",
            Self::Addi => "c.addi",
            Self::Addiw => "c.addiw",
            Self::Li => "c.li",
            Self::Addi16sp => "c.addi16sp",
            Self::Lui => "c.lui",
            Self::Srli => "c.srli",
            Self::Srai => "c.srai",
            Self::Andi => "c.andi",
            Self::Sub => "c.sub",
            Self::Xor => "c.xor",
            Self::Or => "c.or",
            Self::And => "c.and",
            Self::Subw => "c.subw",
            Self::Addw => "c.addw",
            Self::Slli => "c.slli",
            Self::Fldsp => "c.fldsp",
            Self::Lwsp => "c.lwsp",
            Self::Ldsp => "c.ldsp",
            Self::Jr => "c.jr",
            Self::Mv => "c.mv",
            Self::Ebreak => "c.ebreak",
            Self::Jalr => "c.jalr",
            Self::Add => "c.add",
            Self::Fsdsp => "c.fsdsp",
            Self::Swsp => "c.swsp",
            Self::Sdsp => "c.sdsp",
        }
    }

    /// 固定位（掩码，值）
    const fn fixed(self) -> (u16, u16) {
        match self {
            Self::Addi4spn => (0xE003, 0x0000),
            Self::Fld => (0xE003, 0x2000),
            Self::Lw => (0xE003, 0x4000),
            Self::Ld => (0xE003, 0x6000),
            Self::Fsd => (0xE003, 0xA000),
            Self::Sw => (0xE003, 0xC000),
            Self::Sd => (0xE003, 0xE000),
            Self::Nop => (0xFFFF, 0x0001),
            Self::Addi => (0xE003, 0x0001),
            Self::Addiw => (0xE003, 0x2001),
            Self::Li => (0xE003, 0x4001),
            Self::Addi16sp => (0xEF83, 0x6101),
            Self::Lui => (0xE003, 0x6001),
            Self::Srli => (0xEC03, 0x8001),
            Self::Srai => (0xEC03, 0x8401),
            Self::Andi => (0xEC03, 0x8801),
            Self::Sub => (0xFC63, 0x8C01),
            Self::Xor => (0xFC63, 0x8C21),
            Self::Or => (0xFC63, 0x8C41),
            Self::And => (0xFC63, 0x8C61),
            Self::Subw => (0xFC63, 0x9C01),
            Self::Addw => (0xFC63, 0x9C21),
            Self::Slli => (0xE003, 0x0002),
            Self::Fldsp => (0xE003, 0x2002),
            Self::Lwsp => (0xE003, 0x4002),
            Self::Ldsp => (0xE003, 0x6002),
            Self::Jr => (0xF07F, 0x8002),
            Self::Mv => (0xF003, 0x8002),
            Self::Ebreak => (0xFFFF, 0x9002),
            Self::Jalr => (0xF07F, 0x9002),
            Self::Add => (0xF003, 0x9002),
            Self::Fsdsp => (0xE003, 0xA002),
            Self::Swsp => (0xE003, 0xC002),
            Self::Sdsp => (0xE003, 0xE002),
        }
    }

    /// 机器码读入的模式（低 16 位）
    pub(super) const fn pattern(self) -> (u64, u64) {
        let (m, b) = self.fixed();
        (m as u64, b as u64)
    }

    /// 立即数的位段与是否有符号（没有立即数时为空）
    const fn layout(self) -> (Layout, bool) {
        match self {
            Self::Addi4spn => (L_ADDI4SPN, false),
            Self::Fld | Self::Ld | Self::Fsd | Self::Sd => (L_D, false),
            Self::Lw | Self::Sw => (L_W, false),
            Self::Nop | Self::Addi | Self::Addiw | Self::Li | Self::Andi | Self::Lui => (L_CI, true),
            Self::Srli | Self::Srai | Self::Slli => (L_CI, false),
            Self::Addi16sp => (L_ADDI16SP, true),
            Self::Fldsp | Self::Ldsp => (L_DSP, false),
            Self::Lwsp => (L_WSP, false),
            Self::Fsdsp | Self::Sdsp => (L_SDSP, false),
            Self::Swsp => (L_SWSP, false),
            _ => (&[], false),
        }
    }

    /// 立即数不能为 0
    const fn nonzero_imm(self) -> bool {
        matches!(self, Self::Addi4spn | Self::Addi | Self::Addi16sp | Self::Lui | Self::Srli | Self::Srai | Self::Slli)
    }

    pub(super) const fn shape(self) -> Shape {
        match self {
            Self::Nop | Self::Ebreak => Shape::None,
            Self::Addi4spn => Shape::RdSpImm,
            Self::Fld | Self::Lw | Self::Ld | Self::Fldsp | Self::Lwsp | Self::Ldsp => Shape::Load,
            Self::Fsd | Self::Sw | Self::Sd | Self::Fsdsp | Self::Swsp | Self::Sdsp => Shape::Store,
            Self::Sub | Self::Xor | Self::Or | Self::And | Self::Subw | Self::Addw | Self::Mv | Self::Add => Shape::RdRs2,
            Self::Jr | Self::Jalr => Shape::Rs1,
            _ => Shape::RdImm,
        }
    }

    /// 数据寄存器（取数的 rd、存数的 rs2）是浮点寄存器
    pub(super) const fn fp_data(self) -> bool {
        matches!(self, Self::Fld | Self::Fsd | Self::Fldsp | Self::Fsdsp)
    }

    /// 编成 16 位；编不出（寄存器、立即数不合）返回 `None`
    pub(super) fn encode(self, o: &Ops) -> Option<u16> {
        let (layout, signed) = self.layout();
        if !fits(layout, signed, o.imm) || (self.nonzero_imm() && o.imm == 0) {
            return None;
        }
        let regs = match self {
            Self::Addi4spn => (o.rs1 == SP).then_some(creg(o.rd)? << 2)?,
            Self::Fld | Self::Lw | Self::Ld => creg(o.rs1)? << 7 | creg(o.rd)? << 2,
            Self::Fsd | Self::Sw | Self::Sd => creg(o.rs1)? << 7 | creg(o.rs2)? << 2,
            Self::Nop => (o.rd == 0 && o.rs1 == 0 && o.imm == 0).then_some(0)?,
            Self::Addi | Self::Addiw | Self::Slli => (o.rd != 0 && o.rd == o.rs1).then_some(u16::from(o.rd) << 7)?,
            Self::Li => (o.rd != 0 && o.rs1 == 0).then_some(u16::from(o.rd) << 7)?,
            Self::Addi16sp => (o.rd == SP && o.rs1 == SP).then_some(0)?,
            Self::Lui => (o.rd != 0 && o.rd != SP).then_some(u16::from(o.rd) << 7)?,
            Self::Srli | Self::Srai | Self::Andi => (o.rd == o.rs1).then_some(creg(o.rd)? << 7)?,
            Self::Sub | Self::Xor | Self::Or | Self::And | Self::Subw | Self::Addw => {
                (o.rd == o.rs1).then_some(creg(o.rd)? << 7 | creg(o.rs2)? << 2)?
            }
            Self::Fldsp => (o.rs1 == SP).then_some(u16::from(o.rd) << 7)?,
            Self::Lwsp | Self::Ldsp => (o.rs1 == SP && o.rd != 0).then_some(u16::from(o.rd) << 7)?,
            Self::Jr => (o.rs1 != 0 && o.rd == 0 && o.imm == 0).then_some(u16::from(o.rs1) << 7)?,
            Self::Jalr => (o.rs1 != 0 && o.rd == 1 && o.imm == 0).then_some(u16::from(o.rs1) << 7)?,
            Self::Mv => (o.rd != 0 && o.rs1 == 0 && o.rs2 != 0).then_some(u16::from(o.rd) << 7 | u16::from(o.rs2) << 2)?,
            Self::Add => (o.rd != 0 && o.rd == o.rs1 && o.rs2 != 0).then_some(u16::from(o.rd) << 7 | u16::from(o.rs2) << 2)?,
            Self::Ebreak => 0,
            Self::Fsdsp | Self::Swsp | Self::Sdsp => (o.rs1 == SP).then_some(u16::from(o.rs2) << 2)?,
        };
        Some(self.fixed().1 | regs | scatter(layout, o.imm))
    }

    /// 读 16 位字；不是本形式或是保留 / 提示编码返回 `None`
    pub(super) fn decode(self, w: u16) -> Option<Ops> {
        let (mask, bits) = self.fixed();
        if w & mask != bits {
            return None;
        }
        let (layout, signed) = self.layout();
        let imm = gather(layout, w, signed);
        let r_hi = ((w >> 7) & 31) as u8;
        let r_lo = ((w >> 2) & 31) as u8;
        let c_hi = ((w >> 7) & 7) as u8 + 8;
        let c_lo = ((w >> 2) & 7) as u8 + 8;
        let o = match self {
            Self::Addi4spn => Ops { rd: c_lo, rs1: SP, imm, ..Ops::default() },
            Self::Fld | Self::Lw | Self::Ld => Ops { rd: c_lo, rs1: c_hi, imm, ..Ops::default() },
            Self::Fsd | Self::Sw | Self::Sd => Ops { rs1: c_hi, rs2: c_lo, imm, ..Ops::default() },
            Self::Nop | Self::Ebreak => Ops::default(),
            Self::Addi | Self::Addiw | Self::Slli => Ops { rd: r_hi, rs1: r_hi, imm, ..Ops::default() },
            Self::Li | Self::Lui => Ops { rd: r_hi, imm, ..Ops::default() },
            Self::Addi16sp => Ops { rd: SP, rs1: SP, imm, ..Ops::default() },
            Self::Srli | Self::Srai | Self::Andi => Ops { rd: c_hi, rs1: c_hi, imm, ..Ops::default() },
            Self::Sub | Self::Xor | Self::Or | Self::And | Self::Subw | Self::Addw => Ops { rd: c_hi, rs1: c_hi, rs2: c_lo, imm: 0 },
            Self::Fldsp | Self::Lwsp | Self::Ldsp => Ops { rd: r_hi, rs1: SP, imm, ..Ops::default() },
            Self::Jr => Ops { rs1: r_hi, ..Ops::default() },
            Self::Jalr => Ops { rd: 1, rs1: r_hi, ..Ops::default() },
            Self::Mv => Ops { rd: r_hi, rs2: r_lo, ..Ops::default() },
            Self::Add => Ops { rd: r_hi, rs1: r_hi, rs2: r_lo, imm: 0 },
            Self::Fsdsp | Self::Swsp | Self::Sdsp => Ops { rs1: SP, rs2: r_lo, imm, ..Ops::default() },
        };
        // 保留 / 提示编码：重新编码不得回原字
        (self.encode(&o) == Some(w)).then_some(o)
    }

    /// 读汇编操作数（助记符已读过）
    pub(super) fn asm_parse(self, p: &mut AsmCursor<'_>) -> Result<Ops, ParseError> {
        let mut o = Ops::default();
        match self.shape() {
            Shape::None => {}
            Shape::RdImm => {
                o.rd = gpr_num(p)?;
                p.expect(",")?;
                o.imm = asm_int(p)?;
                // `c.lui` 的立即数按 20 位无符号写（同 `lui`）
                if self == Self::Lui && o.imm >= 0x8_0000 {
                    o.imm -= 0x10_0000;
                }
                o.rs1 = if self == Self::Li || self == Self::Lui { 0 } else { o.rd };
            }
            Shape::RdSpImm => {
                o.rd = gpr_num(p)?;
                p.expect(",")?;
                o.rs1 = gpr_num(p)?;
                p.expect(",")?;
                o.imm = asm_int(p)?;
            }
            Shape::RdRs2 => {
                o.rd = gpr_num(p)?;
                p.expect(",")?;
                o.rs2 = gpr_num(p)?;
                o.rs1 = if self == Self::Mv { 0 } else { o.rd };
            }
            Shape::Load | Shape::Store => {
                let data = if self.fp_data() { fpr_num(p)? } else { gpr_num(p)? };
                p.expect(",")?;
                o.imm = asm_int(p)?;
                p.expect("(")?;
                o.rs1 = gpr_num(p)?;
                p.expect(")")?;
                if self.shape() == Shape::Load { o.rd = data } else { o.rs2 = data }
            }
            Shape::Rs1 => {
                o.rs1 = gpr_num(p)?;
                o.rd = u8::from(self == Self::Jalr);
            }
        }
        p.end_line()?;
        if self.encode(&o).is_none() {
            return p.err(format!("{} 编不出这些操作数", self.mnemonic()));
        }
        Ok(o)
    }

    /// 汇编文字
    pub(super) fn asm_print(self, o: &Ops) -> Result<String, PrintError> {
        let g = |n: u8| Gpr::x(n).asm_name().unwrap_or("?");
        let data = |n: u8| if self.fp_data() { Fpr::f(n).asm_name().unwrap_or("?") } else { g(n) };
        let m = self.mnemonic();
        Ok(match self.shape() {
            Shape::None => String::from(m),
            Shape::RdImm if self == Self::Lui => format!("{m} {}, {}", g(o.rd), o.imm & 0xF_FFFF),
            Shape::RdImm => format!("{m} {}, {}", g(o.rd), o.imm),
            Shape::RdSpImm => format!("{m} {}, {}, {}", g(o.rd), g(o.rs1), o.imm),
            Shape::RdRs2 => format!("{m} {}, {}", g(o.rd), g(o.rs2)),
            Shape::Load => format!("{m} {}, {}({})", data(o.rd), o.imm, g(o.rs1)),
            Shape::Store => format!("{m} {}, {}({})", data(o.rs2), o.imm, g(o.rs1)),
            Shape::Rs1 => format!("{m} {}", g(o.rs1)),
        })
    }
}

fn gpr_num(p: &mut AsmCursor<'_>) -> Result<u8, ParseError> {
    let r: Gpr = super::common::asm_reg(p)?;
    Ok(r.num.unwrap_or(0))
}

fn fpr_num(p: &mut AsmCursor<'_>) -> Result<u8, ParseError> {
    let r: Fpr = super::common::asm_reg(p)?;
    Ok(r.num.unwrap_or(0))
}

/// 选编码：`cands` 为（形式，展开）按优先次序；返回要用的 16 位字（`None`：用 4 字节）
pub(super) fn choose(c: Option<bool>, features: u64, op: &str, cands: &[(Rvc, Ops)]) -> Result<Option<u16>, PrintError> {
    let first = || cands.iter().find_map(|(r, o)| r.encode(o));
    match c {
        Some(false) => Ok(None),
        None if has_c(features) => Ok(first()),
        None => Ok(None),
        Some(true) if !has_c(features) => Err(PrintError::new(format!("{op}: 要求压缩编码，但方言没开 C 扩展"))),
        Some(true) => first().map(Some).ok_or_else(|| PrintError::new(format!("{op}: 这些操作数编不成压缩指令"))),
    }
}

/// 读机器码时定 `c`：`auto` 是"随方言"会编出的 16 位字，`got` 是实际读到的（`None`：读到 4 字节）
pub(super) fn c_of(auto: Option<u16>, got: Option<u16>) -> Option<bool> {
    match (auto, got) {
        (a, Some(g)) if a == Some(g) => None,
        (_, Some(_)) => Some(true),
        (Some(_), None) => Some(false),
        (None, None) => None,
    }
}

/// 16 位字按 `rvcs` 依次试，第一个读得通的形式与展开
pub(super) fn decode_any(rvcs: &[Rvc], w: u16) -> Option<(Rvc, Ops)> {
    rvcs.iter().find_map(|&r| r.decode(w).map(|o| (r, o)))
}

/// 汇编助记符 `m` 是 `rvcs` 里哪一种压缩形式
pub(super) fn by_mnemonic(rvcs: &[Rvc], m: &str) -> Option<Rvc> {
    rvcs.iter().copied().find(|r| r.mnemonic() == m)
}

/// `c = 1` 时汇编的写法：候选里第一个编得出的（不看方言）
pub(super) fn asm_text(op: &str, cands: &[(Rvc, Ops)]) -> Result<String, PrintError> {
    match cands.iter().find(|(r, o)| r.encode(o).is_some()) {
        Some((r, o)) => r.asm_print(o),
        None => Err(PrintError::new(format!("{op}: 这些操作数编不成压缩指令"))),
    }
}

/// op 的属性 `c`（没有为 `None`）
pub(super) fn c_from_attrs(op: &Operation<'_>) -> Result<Option<bool>, ()> {
    if op.attr("c").is_none() {
        return Ok(None);
    }
    match int_attr(op, "c")? {
        0 => Ok(Some(false)),
        1 => Ok(Some(true)),
        _ => Err(()),
    }
}

/// 属性 `c`（`None` 不写）
pub(super) fn c_attr<'a>(c: Option<bool>) -> Option<NamedAttr<'a>> {
    c.map(|c| int("c", i64::from(c)))
}

/// IR 文字里的 `c = ..`
pub(super) fn c_ir(c: Option<bool>) -> Option<(&'static str, i64)> {
    c.map(|c| ("c", i64::from(c)))
}

/// IR 文字读到的 `c`
pub(super) fn c_from_ir(v: Option<i64>) -> Result<Option<bool>, String> {
    match v {
        None => Ok(None),
        Some(0) => Ok(Some(false)),
        Some(1) => Ok(Some(true)),
        Some(v) => Err(format!("`c` 只能是 0 或 1，不是 {v}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        // c.addi16sp sp, -512 / 496
        assert_eq!(Rvc::Addi16sp.encode(&Ops { rd: 2, rs1: 2, imm: -512, ..Ops::default() }), Some(0x7101));
        assert_eq!(Rvc::Addi16sp.encode(&Ops { rd: 2, rs1: 2, imm: 8, ..Ops::default() }), None);
        // c.lw a0, 4(a1)：0x41C8
        let o = Ops { rd: 10, rs1: 11, imm: 4, ..Ops::default() };
        assert_eq!(Rvc::Lw.encode(&o), Some(0x41C8));
        assert_eq!(Rvc::Lw.decode(0x41C8), Some(o));
        // c.j / c.beqz 位移来回
        for off in [-2048i64, -2, 0, 2, 2046] {
            assert_eq!(gather(L_J, scatter(L_J, off), true), off);
        }
        for off in [-256i64, -2, 2, 254] {
            assert_eq!(gather(L_B, scatter(L_B, off), true), off);
        }
        // 保留编码：c.addi4spn 立即数为 0、c.lwsp rd = x0
        assert_eq!(Rvc::Addi4spn.decode(0x0000), None);
        assert_eq!(Rvc::Lwsp.decode(0x4002), None);
    }
}
