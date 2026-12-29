//! `Aarch64ExtElim`（`aarch64-ext-elim`）：删掉多余的整数扩展。跑在选指令与窥孔（`aarch64-peephole`）之后、调度之前，
//! 只看 aarch64 方言（机器层）。
//!
//! 各 op 的已知位 / 所需位 / 是不是扩展都是行为 [`Bits`](crate::behaviors::Bits)，实现在各 op 上
//! （`behaviors/bits/aarch64.rs`）；决定都在 `BitsTable::eliminate_funcs`（与 `x86-ext-elim` 共用）：
//! - 已知位：源值高位已经是 0 时零扩展是空操作；源值已经是从不多于这些位符号扩展来的时符号扩展是空操作；
//! - 所需位：扩展结果的所有使用者只看低 w 位时，扩展也是多余的；
//! - 扩展套扩展：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源，内层没人用了就删。
//!
//! 只替换类型相同的值（虚拟寄存器换虚拟寄存器），不碰物理寄存器。

use mlirformat::Reg;
use functable::MultiThreadExecutor;
use mlirformat::dialects::aarch64::Gpr;
use mlircontext::StaticSingleAssignment;
use mlircontext::{OpId, ValueId};

use crate::behaviors::BitsTable;
use crate::{BranchTable, Pass, PassCx, PassError};

/// aarch64 的多余扩展消除
pub struct Aarch64ExtElim {
    table: BitsTable,
    branches: BranchTable,
}

impl Aarch64ExtElim {
    pub fn new() -> Self {
        Self { table: BitsTable::aarch64(), branches: BranchTable::machine() }
    }
}

impl Default for Aarch64ExtElim {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for Aarch64ExtElim {
    fn name(&self) -> &str {
        "aarch64-ext-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.table.eliminate_funcs(ssa, op, &self.branches, replaceable);
        Ok(())
    }
}

/// 扩展的结果能直接换成源值：都是虚拟寄存器，类型相同，或结果是 `x`、源是 `w`（SPEC 12.20.1：`x` 形式的 op 直接读
/// `w` 值，整个寄存器的高 32 位由已知位 / 所需位保证不影响结果）
pub(crate) fn replaceable(ssa: &StaticSingleAssignment<'_>, r: ValueId, src: ValueId) -> bool {
    let ctx = ssa.ctx();
    let (Ok(a), Ok(b)) = (Gpr::from_type(ctx, ssa.value(r).ty()), Gpr::from_type(ctx, ssa.value(src).ty())) else { return false };
    a.num.is_none() && b.num.is_none() && (a.wide == b.wide || (a.wide && !b.wide))
}
