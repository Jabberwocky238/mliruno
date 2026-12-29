//! `ReifyResultShapes`：`tensor.pad` / `tensor.concat` 的结果类型按推出的形状补成更静态的，再 `tensor.cast` 回原类型
//! （MLIR 的 `-reify-result-shapes`，`ReifyResultShapes.cpp`）。推形状时建的 op 留着（同上游）。

use mlirformat::Shaped;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{OpId, Ty, TypeData};
use mlirformat::dialects::tensor;
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::{Ofr, Reifier};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 按推出的形状细化结果类型
pub struct ReifyResultShapes {
    behaviors: Behaviors,
}

impl Default for ReifyResultShapes {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for ReifyResultShapes {
    fn name(&self) -> &str {
        "reify-result-shapes"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<tensor::PadOp>() || ssa.op(o).is::<tensor::ConcatOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let r = rw.ssa().op(o).results()[0];
            let old_id = rw.ssa().value(r).ty();
            let old = rw.ty_of(r);
            let Some(dims) = Shaped::dims_of(old, ctx) else { continue };
            let Some(shape) = Reifier::new(&mut rw, o).shape(ctx, r) else { continue };
            let new_dims: Vec<i64> = shape.iter().map(|x| if let Ofr::C(k) = x { *k } else { i64::MIN }).collect();
            if new_dims == dims {
                continue;
            }
            let Some(s) = Shaped::of(old, ctx) else { continue };
            let Some(t) = Shaped::of(ctx.tensor(&new_dims, (*s.elem).clone()), ctx) else { continue };
            let new_ty = TypeData::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { extras: s.extras.clone(), ..t }));
            let n = rw.clone(o, &mut Mapping::default(), At::Before(o));
            let nr = rw.ssa().op(n).results()[0];
            let h_ty = new_ty;
            rw.set_result_type(n, nr, h_ty);
            let c = rw.create_value(&tensor::CastOp { source: nr, dest: old_id, ..Default::default() }, o);
            rw.replace(o, &[c]);
        }
        Ok(())
    }
}
