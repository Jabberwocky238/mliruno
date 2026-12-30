//! `X86ExtElim`（`x86-ext-elim`）：删掉多余的整数扩展。跑在选指令之后、寄存器分配之前，只看 x86 方言（机器层）。
//!
//! 同 `aarch64-ext-elim` 的核心（`MachineBits::eliminate_funcs`）：各 op 的已知位 / 是不是扩展是行为 [`Bits`](crate::behaviors::Bits)
//! （`behaviors/bits/x86.rs`）——
//! - 32 位形式的写（结果 `x86.r32`）清高 32 位，`movzx` 零扩展、`movsx` / `movsxd` 符号扩展；
//! - 源值高位已经是 0 时零扩展（`movzx`、`mov r32, r32`）是空操作，源值已是从不多于这些位符号扩展来的时符号扩展是空操作；
//! - 扩展套扩展：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源。
//!
//! 只替换虚拟寄存器（结果与源都是），不碰物理寄存器。64 位的使用者可以读 32 位形式的值（分配器当同一物理寄存器、
//! 打印按 op 自己的宽度起名），所以结果是 r32 / r64、源是任一宽度的通用寄存器都能换。

use mlirformat::Reg;
use functable::Executor;
use mlirformat::dialects::x86::{Gpr, Size};
use mlircontext::StaticSingleAssignment;
use mlircontext::{Context, OpId, Ty, ValueId};

use crate::{Pass, PassCx, PassError};

/// x86 的多余扩展消除
#[derive(Clone, Copy, Default)]
pub struct X86ExtElim;

impl X86ExtElim {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for X86ExtElim {
    fn name(&self) -> &str {
        "x86-ext-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        cx.behaviors().bits().eliminate_funcs(ssa, op, written_width, true, replaceable);
        Ok(())
    }
}

/// 写 `r32` 清高 32 位（写 `r8` / `r16` 不清）
fn written_width(ctx: &Context, ty: Ty) -> Option<u8> {
    Gpr::from_type(ctx, ty).is_ok_and(|g| g.size == Size::D).then_some(32)
}

/// 扩展的结果能直接换成源值：都是虚拟的通用寄存器，结果是 32 / 64 位（源宽由已知位保证）
fn replaceable(ssa: &StaticSingleAssignment<'_>, r: ValueId, src: ValueId) -> bool {
    let ctx = ssa.ctx();
    let (Ok(a), Ok(b)) = (Gpr::from_type(ctx, ssa.value(r).ty()), Gpr::from_type(ctx, ssa.value(src).ty())) else { return false };
    a.num.is_none() && b.num.is_none() && matches!(a.size, Size::D | Size::Q)
}
