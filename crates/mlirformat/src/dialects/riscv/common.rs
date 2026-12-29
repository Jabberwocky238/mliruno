//! riscv 各 op 共用的小工具：属性读写、寄存器取用、汇编读写的零件、统一 IR 文字形式。不是 op。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{Gpr, Reg};
use crate::{AsmCursor, ParseError, PrintError};

/// 值 `v` 的通用寄存器（取自它的类型）
pub(super) fn gpr_of(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<Gpr, PrintError> {
    Gpr::from_ty(ssa.cfg().interners(), ssa.value(v).ty()).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !riscv.x")))
}

/// 物理编号；虚拟寄存器报错
pub(super) fn phys(g: Gpr, op: &str) -> Result<u32, PrintError> {
    g.num.map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编名；虚拟寄存器报错
pub(super) fn name(g: Gpr, op: &str) -> Result<&'static str, PrintError> {
    g.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 值 `v` 的 `R` 类寄存器（取自它的类型）
pub(super) fn reg_of<R: Reg>(ssa: &StaticSingleAssignment<'_>, v: ValueId, op: &str) -> Result<R, PrintError> {
    R::from_ty(ssa.cfg().interners(), ssa.value(v).ty()).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !{}", R::TYPE)))
}

/// `R` 类寄存器的物理编号；虚拟寄存器报错
pub(super) fn reg_phys<R: Reg>(r: R, op: &str) -> Result<u32, PrintError> {
    r.num().map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// `R` 类寄存器的汇编名；虚拟寄存器报错
pub(super) fn reg_name<R: Reg>(r: R, op: &str) -> Result<&'static str, PrintError> {
    r.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个 `R` 类寄存器名
pub(super) fn asm_reg<R: Reg>(p: &mut AsmCursor<'_>) -> Result<R, ParseError> {
    let w = p.word()?;
    R::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 汇编里读一个通用寄存器名
pub(super) fn asm_gpr(p: &mut AsmCursor<'_>) -> Result<Gpr, ParseError> {
    let w = p.word()?;
    Gpr::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 汇编里的整数（riscv 不带 `#`）：十进制或 `0x` 十六进制，可带负号
pub(super) fn asm_int(p: &mut AsmCursor<'_>) -> Result<i64, ParseError> {
    // 同 llvm-mc，可带正号：`+4`
    let neg = p.eat("-");
    if !neg {
        p.eat("+");
    }
    let w = p.word()?;
    let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
        Some(h) => i64::from_str_radix(h, 16),
        None => w.parse(),
    };
    let v = v.or_else(|_| p.err(format!("整数 `{w}` 无效")))?;
    Ok(if neg { -v } else { v })
}

/// 字 `w` 从 `lsb` 起 `bits` 位按有符号数取出
pub(super) const fn sext(w: u32, lsb: u32, bits: u32) -> i64 {
    let v = (w >> lsb) & ((1u32 << bits) - 1);
    let shift = 32 - bits;
    ((v << shift) as i32 >> shift) as i64
}

/// I 型立即数（位 31:20）
pub(super) const fn imm_i(w: u32) -> i64 {
    sext(w, 20, 12)
}

/// S 型立即数（位 31:25、11:7）
pub(super) const fn imm_s(w: u32) -> i64 {
    (sext(w, 25, 7) << 5) | ((w >> 7) & 31) as i64
}

/// I 型立即数编进位 31:20
pub(super) const fn enc_i(v: i64) -> u32 {
    ((v as u32) & 0xFFF) << 20
}

/// S 型立即数编进位 31:25、11:7
pub(super) const fn enc_s(v: i64) -> u32 {
    let v = v as u32;
    ((v >> 5) & 0x7F) << 25 | (v & 31) << 7
}

/// rd（位 11:7）
pub(super) const fn rd_of(w: u32) -> Gpr {
    Gpr::x(((w >> 7) & 31) as u8)
}

/// rs1（位 19:15）
pub(super) const fn rs1_of(w: u32) -> Gpr {
    Gpr::x(((w >> 15) & 31) as u8)
}

/// rs2（位 24:20）
pub(super) const fn rs2_of(w: u32) -> Gpr {
    Gpr::x(((w >> 20) & 31) as u8)
}

/// 有几个结果的机器指令打印时不给结果起名（op 宏 `asm_names`），写成 `%1:2 = ..`
pub(super) fn unnamed<T>(_: &T, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    Vec::new()
}
