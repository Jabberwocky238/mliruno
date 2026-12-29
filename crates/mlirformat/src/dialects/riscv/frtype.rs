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

use mlircontext::{StaticSingleAssignment, ValueId};

use super::common::{asm_reg, reg_name, reg_of};
use super::reg::{Fpr, Reg};
use crate::{AsmCursor, ParseError, PrintError};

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
    pub(super) alias: Alias,
}

impl Form {
    pub(super) fn asm_parse<'a, D: Reg>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, D), ParseError> {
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
        let ty = rs1.ty(ssa.cfg().interners());
        let v1 = p.read_reg(ssa, rs1.unit(), ty);
        let ty = rs2.ty(ssa.cfg().interners());
        let v2 = p.read_reg(ssa, rs2.unit(), ty);
        p.def_reg(rd.def_unit());
        Ok((v1, v2, rd))
    }

    pub(super) fn asm_print<D: Reg>(&self, rs1: ValueId, rs2: ValueId, rd: D, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let src = |v| reg_name(reg_of::<Fpr>(ssa, v, self.op)?, self.op);
        let (rd, rs1, rs2) = (reg_name(rd, self.op)?, src(rs1)?, src(rs2)?);
        Ok(match self.alias {
            Alias::Same(a) if rs1 == rs2 => format!("{a} {rd}, {rs1}"),
            _ => format!("{} {rd}, {rs1}, {rs2}", self.mnemonic),
        })
    }
}
