//! 浮点两源运算一族（F / D / Q / Zfh 扩展）里带汇编别名的：符号注入 `fsgnj*`、比较 `flt` / `fle`。不是 op。
//!
//! ```text
//! 31     25 24 20 19 15 14 12 11  7 6      0
//!   funct7    rs2   rs1  funct3  rd  1010011      OP-FP；funct7 低 2 位是格式（00 s，01 d，10 h，11 q）
//! ```
//!
//! - 比较的结果在通用寄存器，符号注入的在浮点寄存器（各函数的类型参数 `D`）。
//! - 别名（按 llvm-mc）：两源相同的 `fsgnj` / `fsgnjn` / `fsgnjx` 打印成 `fmv` / `fneg` / `fabs`；
//!   读入时 `fgt` / `fge` 换成源次序对调的 `flt` / `fle`。
//! - IR 文字：` %rs1, %rs2 : !riscv.f<11>, !riscv.f<12> -> !riscv.f<10>`

use alloc::format;
use alloc::string::String;

use mlircontext::ValueId;

use super::common::{asm_reg, reg_name, reg_of, reg_phys};
use super::reg::{Fpr, Reg};
use crate::{AsmCursor, McCursor, ParseError, PrintError, SsaCfg};

/// 别名
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Alias {
    /// 两源相同时打印成 `mnemonic rd, rs`（读入亦然）
    Same(&'static str),
    /// 只读入：`mnemonic rd, a, b` 即本 op 的 `rd, b, a`
    Swap(&'static str),
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 固定的位：opcode、funct7、funct3
    pub(super) bits: u32,
    pub(super) alias: Alias,
}

const MASK: u32 = 0xFE00_707F;

impl Form {
    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits as u64)
    }

    pub(super) fn asm_parse<'a, D: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, D), ParseError> {
        let m = p.word()?;
        let alias = match self.alias {
            Alias::Same(a) | Alias::Swap(a) if a == m => Some(self.alias),
            _ if m == self.mnemonic => None,
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        let rd: D = asm_reg(p)?;
        p.expect(",")?;
        let a: Fpr = asm_reg(p)?;
        let b = if matches!(alias, Some(Alias::Same(_))) {
            a
        } else {
            p.expect(",")?;
            asm_reg(p)?
        };
        p.end_line()?;
        let (rs1, rs2) = if matches!(alias, Some(Alias::Swap(_))) { (b, a) } else { (a, b) };
        let v1 = p.read_reg(ssa, rs1.unit(), rs1.ty());
        let v2 = p.read_reg(ssa, rs2.unit(), rs2.ty());
        p.def_reg(rd.def_unit());
        Ok((v1, v2, rd))
    }

    pub(super) fn asm_print<D: Reg>(&self, rs1: ValueId, rs2: ValueId, rd: D, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let src = |v| reg_name(reg_of::<Fpr>(ssa, v, self.op)?, self.op);
        let (rd, rs1, rs2) = (reg_name(rd, self.op)?, src(rs1)?, src(rs2)?);
        Ok(match self.alias {
            Alias::Same(a) if rs1 == rs2 => format!("{a} {rd}, {rs1}"),
            _ => format!("{} {rd}, {rs1}, {rs2}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a, D: Reg>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<(ValueId, ValueId, D), ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let num = |lsb: u32| ((w >> lsb) & 31) as u8;
        let (rs1, rs2, rd) = (Fpr::f(num(15)), Fpr::f(num(20)), D::phys(num(7)));
        let v1 = p.read_reg(ssa, rs1.unit(), rs1.ty());
        let v2 = p.read_reg(ssa, rs2.unit(), rs2.ty());
        p.def_reg(rd.def_unit());
        Ok((v1, v2, rd))
    }

    pub(super) fn mc_print<D: Reg>(&self, rs1: ValueId, rs2: ValueId, rd: D, ssa: &SsaCfg<'_>) -> Result<u32, PrintError> {
        let src = |v| reg_phys(reg_of::<Fpr>(ssa, v, self.op)?, self.op);
        Ok(self.bits | src(rs2)? << 20 | src(rs1)? << 15 | reg_phys(rd, self.op)? << 7)
    }
}
