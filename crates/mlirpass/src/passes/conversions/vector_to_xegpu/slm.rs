//! 把不在共享内存的 `memref.alloca` 搬进地址空间 3，并沿着无副作用、产出 memref 的使用者（`memref.cast`、
//! `memref.subview` 等）传下去（MLIR `promoteAllocasToSLM`），让后面的 `load_matrix` / `store_matrix` 有合适的操作数类型。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::memref;

use super::shared_memory;
use crate::behaviors::MemEffects;
use crate::PassRewriter;

/// 换成地址空间 3：去掉原有的内存空间、追加 `3 : i64`
fn in_slm(ctx: &Context, ty: Ty) -> Option<Ty> {
    Shaped::memref(ty, ctx)?;
    let s = Shaped::of(ty, ctx)?;
    let extras: Vec<_> = s.layout(ctx).into_iter().chain([ctx.integer(3, Ty::I64)]).collect();
    Some(ctx.shaped(Shaped { extras: &extras, ..s }))
}

pub(super) fn promote_allocas(rw: &mut PassRewriter<'_, '_>, root: OpId) {
    let ctx = rw.ctx();
    let allocas: Vec<OpId> = rw.ssa().op(root).preorder().filter(|&o| rw.ssa().op(o).get::<memref::AllocaOp>().is_some_and(|a| !shared_memory(ctx, a.memref))).collect();
    let mut work: Vec<ValueId> = Vec::new();
    for a in allocas {
        let v = rw.ssa().op(a).results()[0];
        let Some(t) = in_slm(ctx, rw.ssa().value(v).ty()) else { continue };
        rw.set_type(v, t);
        work.push(v);
    }
    // 沿着产出 memref 的无副作用使用者传播
    while let Some(v) = work.pop() {
        let users: Vec<OpId> = rw.ssa().value(v).uses().iter().map(|u| u.op).collect();
        for u in users {
            let results = rw.ssa().op(u).results().to_vec();
            if !rw.dialects().is_free(rw.ctx(), rw.ssa(), u) || !results.iter().any(|&r| Shaped::memref(rw.ssa().value(r).ty(), ctx).is_some()) {
                continue;
            }
            for r in results {
                let ty = rw.ssa().value(r).ty();
                if shared_memory(ctx, ty) {
                    continue;
                }
                let Some(t) = in_slm(ctx, ty) else { continue };
                rw.set_type(r, t);
                work.push(r);
            }
        }
    }
}
