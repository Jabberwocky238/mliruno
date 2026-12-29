//! 副作用查询：注册表（[`Dialects`]）上的操作 trait，建在 op 声明的访存事实（[`mlirformat::MemAccess`]，
//! 合并规则见 [`Dialects::mem_access`]）之上。pass 只经这里问"这个 op 读写什么、能不能删"，不各自登记。

use alloc::vec::Vec;

use mlircontext::{Context, OpId, Traits};
use mlircontext::StaticSingleAssignment;
use mlirformat::{Access, AccessKind, AccessResource, Dialects};

/// 副作用查询
pub trait MemEffects {
    /// `op` 的全部访存（含内部 op，若有 `HasRecursiveMemoryEffects`）；volatile / 原子的访问另记一次不特定位置的读写。
    /// 不知道时为 `None`，调用方按什么都可能读写处理
    fn effects(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Access>>;

    /// `op`（连同内部的 op）没有任何副作用
    fn is_free(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.effects(ctx, ssa, op).is_some_and(|e| e.is_empty())
    }

    /// `op` 删掉也不影响程序（MLIR 的 `isOpTriviallyDead`）：结果都没人用，且 [`Self::would_be_trivially_dead`]
    fn trivially_dead(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        !ssa.op(op).results().iter().any(|&v| ssa.value(v).has_uses()) && self.would_be_trivially_dead(ctx, ssa, op)
    }

    /// 结果都没人用时 `op` 就可以删（MLIR 的 `wouldOpBeTriviallyDead`）：不是终结符，访存已知且只有读（含易变状态的读）、
    /// 或分配自己的结果
    fn would_be_trivially_dead(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        if ctx.has_trait(ssa.op(op).data(), Traits::IS_TERMINATOR) {
            return false;
        }
        dead_by_effects(self.effects(ctx, ssa, op), ssa, op)
    }
}

/// 照访存表判：已知且只有读、或分配自己的结果
fn dead_by_effects(effects: Option<Vec<Access>>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let Some(effects) = effects else { return false };
    effects.iter().all(|e| match e.kind {
        AccessKind::Read => true,
        AccessKind::Alloc => e.addr.is_some_and(|v| ssa.value(v).defining_op() == Some(op)),
        AccessKind::Write | AccessKind::Free => false,
    })
}

impl MemEffects for Dialects {
    /// 先按注册时归好的类答（`NoMemoryEffect`、只读、只分配自己的、总会写的直接定；取决于条件字段的只求条件字段，
    /// 不建访存表、不拷属性）；答不了的（region 里的 op、手写或未知的访存）再照访存表判。debug 构建核对两者一致
    fn would_be_trivially_dead(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        if ctx.has_trait(ssa.op(op).data(), Traits::IS_TERMINATOR) {
            return false;
        }
        let fast = self.dead_if_unused(ctx, ssa, op);
        #[cfg(debug_assertions)]
        if let Some(f) = fast {
            assert_eq!(f, dead_by_effects(self.effects(ctx, ssa, op), ssa, op), "{} 的判死快速路径与访存表不一致", ssa.op(op).name());
        }
        fast.unwrap_or_else(|| dead_by_effects(self.effects(ctx, ssa, op), ssa, op))
    }

    fn effects(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Access>> {
        let mut acc = self.mem_access(ctx, ssa, op)?;
        if acc.iter().any(|a| a.ordered) {
            acc.push(Access::write_any(AccessResource::Memory));
            acc.push(Access::read_any(AccessResource::Memory));
        }
        Some(acc)
    }
}
