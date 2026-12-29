//! 通用寄存器成对访存的汇编：`ldp`/`stp`/`ldpsw` 的偏移、前变址、后变址形式，`ldnp`/`stnp`。不是 op。
//!
//! 机器码由各 op 的 `mcfmt` 写；汇编手写，因为偏移 0 在偏移形式里省略，取数还要拒收结果不可预测的寄存器组合：
//! 取数的 Rt 与 Rt2 不能相同；变址形式的 Rn 不能与 Rt / Rt2 相同（同 llvm-mc）。
//! Rn 编号 31 是 SP，Rt / Rt2 编号 31 是零寄存器。取数写 Rt、Rt2；变址形式另把新基址写回 Rn（结果 `wb`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::ldst_imm::{Addr, asm_addr};
use super::reg::GprXSp;
use crate::{AsmCursor, PairOff, ParseError, PrintError, Reg};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PairMode {
    /// 偏移（含不分配缓存提示的 `ldnp` / `stnp`）
    Offset,
    /// 前变址
    Pre,
    /// 后变址
    Post,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) mnemonic: &'static str,
    pub(super) mode: PairMode,
}

impl Form {
    /// 读 `助记符 rt, rt2, 地址`；`load` 时两个数据寄存器不能相同
    fn parse<R: Reg, const S: i64>(&self, p: &mut AsmCursor<'_>, load: bool) -> Result<(R, R, GprXSp, PairOff<S>), ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_reg::<R>(p)?;
        p.expect(",")?;
        let rt2 = asm_reg::<R>(p)?;
        p.expect(",")?;
        let (rn, addr) = asm_addr(p)?;
        let offset = match (self.mode, addr) {
            (PairMode::Offset, Addr::Plain(o)) | (PairMode::Pre, Addr::Pre(o)) | (PairMode::Post, Addr::Post(o)) => o,
            _ => return p.err("寻址形式不符"),
        };
        if !PairOff::<S>::fits(offset) {
            return p.err("偏移放不下");
        }
        let (n, n2, base) = (rt.num(), rt2.num(), rn.num.map(u32::from));
        if load && n == n2 {
            return p.err("两个目的寄存器相同，结果不可预测");
        }
        if self.mode != PairMode::Offset && base != Some(31) && (base == n || base == n2) {
            return p.err("回写的基址同时是数据寄存器，结果不可预测");
        }
        p.end_line()?;
        Ok((rt, rt2, rn.into(), PairOff(offset)))
    }

    /// 取数：（基址，偏移，Rt，Rt2，回写的基址）；偏移形式的最后一项不用
    pub(super) fn parse_load<'a, R: Reg, const S: i64>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(ValueId, PairOff<S>, R, R, GprXSp), ParseError> {
        let (rt, rt2, rn, offset) = self.parse::<R, S>(p, true)?;
        let ty = rn.ty(ssa.cfg().interners());
        let base = p.read_reg(ssa, rn.unit(), ty);
        p.def_reg(rt.def_unit());
        p.def_reg(rt2.def_unit());
        self.def_wb(p, rn);
        Ok((base, offset, rt, rt2, rn))
    }

    /// 存数：（Rt，Rt2，基址，偏移，回写的基址）；偏移形式的最后一项不用
    pub(super) fn parse_store<'a, R: Reg, const S: i64>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<(ValueId, ValueId, ValueId, PairOff<S>, GprXSp), ParseError> {
        let (rt, rt2, rn, offset) = self.parse::<R, S>(p, false)?;
        let ty = rt.ty(ssa.cfg().interners());
        let data = p.read_reg(ssa, rt.unit(), ty);
        let ty = rt2.ty(ssa.cfg().interners());
        let data2 = p.read_reg(ssa, rt2.unit(), ty);
        let ty = rn.ty(ssa.cfg().interners());
        let base = p.read_reg(ssa, rn.unit(), ty);
        self.def_wb(p, rn);
        Ok((data, data2, base, offset, rn))
    }

    fn def_wb(&self, p: &mut AsmCursor<'_>, rn: GprXSp) {
        if self.mode != PairMode::Offset {
            p.def_reg(rn.def_unit());
        }
    }

    /// 写取数
    pub(super) fn print_load<R: Reg>(&self, ssa: &StaticSingleAssignment<'_>, rt: R, rt2: R, rn: ValueId, offset: i64) -> Result<String, PrintError> {
        let m = self.mnemonic;
        let (t, t2, n) = (reg_name(rt, m)?, reg_name(rt2, m)?, reg_name(reg_read::<GprXSp>(ssa, rn, m)?, m)?);
        let addr = match self.mode {
            PairMode::Offset if offset == 0 => format!("[{n}]"),
            PairMode::Offset => format!("[{n}, #{offset}]"),
            PairMode::Pre => format!("[{n}, #{offset}]!"),
            PairMode::Post => format!("[{n}], #{offset}"),
        };
        Ok(format!("{m} {t}, {t2}, {addr}"))
    }

    /// 写存数：数据按 `R` 读
    pub(super) fn print_store<R: Reg>(&self, ssa: &StaticSingleAssignment<'_>, rt: ValueId, rt2: ValueId, rn: ValueId, offset: i64) -> Result<String, PrintError> {
        self.print_load(ssa, reg_read::<R>(ssa, rt, self.mnemonic)?, reg_read::<R>(ssa, rt2, self.mnemonic)?, rn, offset)
    }
}

/// 值 `v` 的寄存器，按 `R` 读
pub(super) fn reg_read<R: Reg>(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<R, PrintError> {
    R::from_type(ssa.cfg().interners(), ssa.value(v).ty()).map_err(|()| PrintError::new(format!("{op}: 操作数不是通用寄存器")))
}

/// 寄存器的汇编名；虚拟寄存器报错
pub(super) fn reg_name<R: Reg>(r: R, op: &str) -> Result<String, PrintError> {
    r.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个 `R` 类寄存器名
pub(super) fn asm_reg<R: Reg>(p: &mut AsmCursor<'_>) -> Result<R, ParseError> {
    let w = p.word()?;
    R::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}
