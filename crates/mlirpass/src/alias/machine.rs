//! 机器方言的地址（SPEC 12.17.2）：选指令之后、寄存器分配之前的 SSA 机器 IR 上，把地址拆成基对象 + 常量偏移，
//! 供调度判断两条访存会不会重叠。
//!
//! - 地址算术：riscv `addi rd, rs1, 立即数` 是 `rs1 + 立即数`；
//! - 帧：入口块的 live-in 参数 `sp_in`（riscv `x2`）——帧对象是 `sp_in - 偏移`，同一基址按偏移区间区分；
//! - 全局量：riscv `auipc %pcrel_hi(符号)`（及其上的 `addi %pcrel_lo`）。

use alloc::string::String;

use mlircontext::{Str, ValueId};
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12};
use mlirformat::{Def, SsaCfg};

use super::Base;

/// `p = base + k`（常量 `k`）时的（`base`，`k`）
pub(super) fn derive(ssa: &SsaCfg<'_>, p: ValueId) -> Option<(ValueId, i64)> {
    let a = ssa.value(p).defining::<riscv::Addi>()?;
    match a.imm {
        Lo12::Imm(k) => Some((a.rs1, k)),
        _ => None,
    }
}

/// 机器层的根对象：帧（`sp_in`）或全局量；别的为 `None`
pub(super) fn root(ssa: &SsaCfg<'_>, p: ValueId) -> Option<Base> {
    if let Some(a) = ssa.value(p).defining::<riscv::Addi>()
        && let Lo12::PcrelLo(hi) = a.imm
    {
        return root(ssa, hi);
    }
    if let Some(Hi20::Symbol(s)) = ssa.value(p).defining::<riscv::Auipc>().map(|a| a.imm) {
        return Some(Base::Global(Str::from(String::from(s.name))));
    }
    let entry_arg = matches!(ssa.value(p).def(), Def::Arg(b, _) if ssa.block(b).parent().and_then(|r| ssa.region(r).blocks().first().copied()) == Some(b));
    (entry_arg && Gpr::try_from(ssa.value(p).ty()) == Ok(Gpr::x(2))).then_some(Base::Frame)
}
