//! 机器方言的地址（SPEC 12.17.2）：选指令之后、寄存器分配之前的 SSA 机器 IR 上，把地址拆成基对象 + 常量偏移，
//! 供调度判断两条访存会不会重叠。
//!
//! - 地址算术：riscv `addi rd, rs1, 立即数`、aarch64 `add` / `sub rd, rn, #立即数{, lsl #12}` 是基址加常量；
//! - 帧：入口块的 live-in 参数 `sp_in`（riscv `x2`；aarch64 第一个 `x31`）——帧对象是 `sp_in - 偏移`，同一基址按偏移区间区分；
//! - 全局量：riscv `auipc %pcrel_hi(符号)`（及其上的 `addi %pcrel_lo`）、aarch64 `adrp 符号`（及其上的 `add :lo12:符号`）。

use mlirformat::Reg;
use alloc::string::String;

use mlircontext::{Sym, ValueId};
#[cfg(feature = "dialect-aarch64")]
use mlirformat::dialects::aarch64;
#[cfg(feature = "dialect-riscv")]
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12};
use mlircontext::{Def, StaticSingleAssignment};

use super::Base;

/// `p = base + k`（常量 `k`）时的（`base`，`k`）
pub(super) fn derive(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Option<(ValueId, i64)> {
    #[cfg(feature = "dialect-riscv")]
    if let Some(a) = ssa.value(p).defining::<riscv::Addi>() {
        return if let Lo12::Imm(k) = a.imm { Some((a.rs1, k)) } else { None };
    }
    #[cfg(feature = "dialect-aarch64")]
    {
        let shift = |k: i64, lsl12: bool| if lsl12 { k.checked_mul(4096) } else { Some(k) };
        if let Some(a) = ssa.value(p).defining::<aarch64::AddImm>() {
            return if let aarch64::Lo12::Imm(k) = a.imm { Some((a.rn, shift(k, a.lsl12)?)) } else { None };
        }
        if let Some(s) = ssa.value(p).defining::<aarch64::SubImm>() {
            return Some((s.rn, shift(-i64::from(s.imm12), s.lsl12)?));
        }
    }
    None
}

/// 机器层的根对象：帧（`sp_in`）或全局量；别的为 `None`
pub(super) fn root(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Option<Base> {
    let ctx = ssa.ctx();
    #[cfg(feature = "dialect-riscv")]
    if let Some(a) = ssa.value(p).defining::<riscv::Addi>()
        && let (Lo12::PcrelLo, Some(hi)) = (a.imm, a.pair)
    {
        return root(ssa, hi);
    }
    #[cfg(feature = "dialect-riscv")]
    if let Some(Hi20::Symbol(s)) = ssa.value(p).defining::<riscv::Auipc>().map(|a| a.imm) {
        return Some(Base::Global(ctx.sym(&s.name)));
    }
    #[cfg(feature = "dialect-aarch64")]
    if let Some(a) = ssa.value(p).defining::<aarch64::AddImm>()
        && matches!(a.imm, aarch64::Lo12::Symbol(_))
    {
        return root(ssa, a.rn);
    }
    #[cfg(feature = "dialect-aarch64")]
    if let Some(aarch64::PcRel::Symbol(s)) = ssa.value(p).defining::<aarch64::Adrp>().map(|a| a.target) {
        return Some(Base::Global(ctx.sym(&s.name)));
    }
    // 入口块参数：riscv 的 x2、aarch64 的第一个 x31 是 sp_in
    let Def::Arg(b, _) = ssa.value(p).def() else { return None };
    if ssa.block(b).parent().and_then(|r| ssa.region(r).blocks().first().copied()) != Some(b) {
        return None;
    }
    let ty = |v: ValueId| ssa.value(v).ty();
    #[cfg(feature = "dialect-riscv")]
    if Gpr::from_type(ctx, ty(p)) == Ok(Gpr::x(2)) {
        return Some(Base::Frame);
    }
    #[cfg(feature = "dialect-aarch64")]
    if ssa.block(b).args().iter().copied().find(|&v| aarch64::Gpr::from_type(ctx, ty(v)) == Ok(aarch64::Gpr::x(31))) == Some(p) {
        return Some(Base::Frame);
    }
    None
}
