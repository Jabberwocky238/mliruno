//! `X86ExtElim`（`x86-ext-elim`）：删掉多余的整数扩展。跑在选指令之后、寄存器分配之前，只看 x86 方言（机器层）。
//!
//! 同 `aarch64-ext-elim` 的核心（[`BitsTable::eliminate`]）：各 op 的已知位 / 是不是扩展是行为 [`Bits`](crate::behaviors::Bits)
//! （`behaviors/bits/x86.rs`）——
//! - 32 位形式的写（结果 `x86.r32`）清高 32 位，`movzx` 零扩展、`movsx` / `movsxd` 符号扩展；
//! - 源值高位已经是 0 时零扩展（`movzx`、`mov r32, r32`）是空操作，源值已是从不多于这些位符号扩展来的时符号扩展是空操作；
//! - 扩展套扩展：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源。
//!
//! 只替换虚拟寄存器（结果与源都是），不碰物理寄存器。64 位的使用者可以读 32 位形式的值（分配器当同一物理寄存器、
//! 打印按 op 自己的宽度起名），所以结果是 r32 / r64、源是任一宽度的通用寄存器都能换。

use alloc::vec::Vec;

use mlirformat::dialects::x86::Gpr;
use mlirformat::{Exec, SsaCfg};
use mlircontext::{OpId, ValueId};

use crate::behaviors::BitsTable;
use crate::{BranchTable, Pass, PassCx, PassError};

/// x86 的多余扩展消除
#[derive(Default)]
pub struct X86ExtElim;

impl X86ExtElim {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for X86ExtElim {
    fn name(&self) -> &str {
        "x86-ext-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        let (table, branches) = (BitsTable::x86(), BranchTable::machine());
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            // 删一个扩展可能让另一个也能删（链），做到不再变
            for _ in 0..8 {
                if !table.eliminate(ssa, region, &branches, replaceable) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 扩展的结果能直接换成源值：都是虚拟的通用寄存器，结果是 32 / 64 位（源宽由已知位保证）
fn replaceable(ssa: &SsaCfg<'_>, r: ValueId, src: ValueId) -> bool {
    let (Ok(a), Ok(b)) = (Gpr::try_from(ssa.value(r).ty()), Gpr::try_from(ssa.value(src).ty())) else { return false };
    a.num.is_none() && b.num.is_none() && matches!(a.size, mlirformat::dialects::x86::Size::D | mlirformat::dialects::x86::Size::Q)
}
