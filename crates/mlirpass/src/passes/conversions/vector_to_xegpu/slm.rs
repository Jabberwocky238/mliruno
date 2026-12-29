//! 把不在共享内存的 `memref.alloca` 搬进地址空间 3，并沿着无副作用、产出 memref 的使用者（`memref.cast`、
//! `memref.subview` 等）传下去（MLIR `promoteAllocasToSLM`），让后面的 `load_matrix` / `store_matrix` 有合适的操作数类型。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::memref;
use mlircontext::StaticSingleAssignment;

use super::shared_memory;
use crate::behaviors::MemEffects;
use crate::PassCx;

/// 换成地址空间 3：去掉原有的内存空间、追加 `3 : i64`
fn in_slm(ctx: &Context, ty: Ty) -> Option<Ty> {
    Shaped::memref(ty, ctx)?;
    let mut t = ty;
    let Some(s) = Shaped::of(mut t, ctx) else { return None };
    s.extras.retain(|a| a.is_layout());
    s.extras.push(ctx.integer(3, Ty::I64));
    Some(t)
}

pub(super) fn promote_allocas(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
    let ctx = cx.ctx();
    let allocas: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).get::<memref::AllocaOp>().is_some_and(|a| !shared_memory(ctx, a.memref))).collect();
    let mut work: Vec<ValueId> = Vec::new();
    for a in allocas {
        let v = ssa.op(a).results()[0];
        let Some(t) = in_slm(ctx, ssa.value(v).ty()) else { continue };
        let h_ty = t;
        ssa.value_mut(v).set_ty(h_ty);
        work.push(v);
    }
    // 沿着产出 memref 的无副作用使用者传播
    while let Some(v) = work.pop() {
        let users: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).collect();
        for u in users {
            let results = ssa.op(u).results().to_vec();
            if !cx.dialects().is_free(cx.ctx(), ssa, u) || !results.iter().any(|&r| Shaped::memref(ssa.value(r).ty(), ctx).is_some()) {
                continue;
            }
            for r in results {
                let ty = ssa.value(r).ty();
                if shared_memory(ctx, ty) {
                    continue;
                }
                let Some(t) = in_slm(ctx, ty) else { continue };
                let h_ty = t;
                ssa.value_mut(r).set_ty(h_ty);
                work.push(r);
            }
        }
    }
}
