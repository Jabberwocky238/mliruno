//! 单个通用寄存器、前 / 后变址访存的汇编：`ldrb x, [n, #i]!`、`ldrb x, [n], #i` 等。不是 op。
//!
//! 机器码由各 op 的 `mcfmt` 写；汇编手写，因为要拒收 Rt 与 Rn 同一寄存器（结果不可预测，同 llvm-mc）。
//! Rn 编号 31 是 SP，Rt 编号 31 是零寄存器。取数写 Rt，再把新基址写回 Rn（结果 `wb`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::ldst_imm::{Addr, asm_addr};
use super::ldst_pair::{asm_reg, reg_name, reg_read};
use super::reg::GprXSp;
use crate::{AsmCursor, ImmIn, ParseError, PrintError, Reg};

/// 变址的字节偏移：9 位有符号数
pub type Off9 = ImmIn<-256, 255>;

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) mnemonic: &'static str,
    /// 前变址；否则后变址
    pub(super) pre: bool,
}

impl Form {
    fn parse<R: Reg>(&self, p: &mut AsmCursor<'_>) -> Result<(R, GprXSp, Off9), ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_reg::<R>(p)?;
        p.expect(",")?;
        let (rn, addr) = asm_addr(p)?;
        let offset = match (self.pre, addr) {
            (true, Addr::Pre(o)) | (false, Addr::Post(o)) => o,
            _ => return p.err("寻址形式不符"),
        };
        let Some(offset) = Off9::new(offset) else { return p.err("偏移超出 -256..=255") };
        if rn.num != Some(31) && rn.num.map(u32::from) == rt.num() {
            return p.err("回写的基址同时是数据寄存器，结果不可预测");
        }
        p.end_line()?;
        Ok((rt, rn.into(), offset))
    }

    /// 取数：（Rt，基址，回写的基址，偏移）
    pub(super) fn parse_load<'a, R: Reg>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(R, ValueId, GprXSp, Off9), ParseError> {
        let (rt, rn, offset) = self.parse::<R>(p)?;
        let ty = rn.ty(ssa.cfg().interners());
        let base = p.read_reg(ssa, rn.unit(), ty);
        p.def_reg(rt.def_unit());
        p.def_reg(rn.def_unit());
        Ok((rt, base, rn, offset))
    }

    /// 存数：（数据，基址，回写的基址，偏移）
    pub(super) fn parse_store<'a, R: Reg>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, GprXSp, Off9), ParseError> {
        let (rt, rn, offset) = self.parse::<R>(p)?;
        let ty = rt.ty(ssa.cfg().interners());
        let data = p.read_reg(ssa, rt.unit(), ty);
        let ty = rn.ty(ssa.cfg().interners());
        let base = p.read_reg(ssa, rn.unit(), ty);
        p.def_reg(rn.def_unit());
        Ok((data, base, rn, offset))
    }

    /// 写取数
    pub(super) fn print_load<R: Reg>(&self, ssa: &StaticSingleAssignment<'_>, rt: R, rn: ValueId, offset: Off9) -> Result<String, PrintError> {
        let m = self.mnemonic;
        let (t, n, off) = (reg_name(rt, m)?, reg_name(reg_read::<GprXSp>(ssa, rn, m)?, m)?, offset.0);
        Ok(if self.pre { format!("{m} {t}, [{n}, #{off}]!") } else { format!("{m} {t}, [{n}], #{off}") })
    }

    /// 写存数：数据按 `R` 读
    pub(super) fn print_store<R: Reg>(&self, ssa: &StaticSingleAssignment<'_>, data: ValueId, rn: ValueId, offset: Off9) -> Result<String, PrintError> {
        self.print_load(ssa, reg_read::<R>(ssa, data, self.mnemonic)?, rn, offset)
    }
}
