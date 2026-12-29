//! tensor 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `TensorOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, Context, OpId, RegionId, StaticSingleAssignment, Ty, ValueId};

use crate::{Const, ContextConstraint};
use crate::dialects::scf;
use crate::dialects::tensor::YieldOp;
use crate::shaped::Shaped;
use crate::traits::TensorTy;

/// `tensor.generate`：`GenerateOp::verifyRegions`
pub struct GenerateBody;

impl ContextConstraint<(&RegionId, Ty)> for GenerateBody {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (body, result): (&RegionId, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(&b) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(b).args();
        if args.iter().any(|a| ssa.value(*a).ty() != Ty::INDEX) {
            return Err(String::from("all body arguments must be index"));
        }
        if Some(args.len()) != TensorTy::dims(itn, result).map(|d| d.len()) {
            return Err(String::from("must have one body argument per input dimension"));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty());
        if yielded.is_some_and(|t| t != Shaped::elem_of(result, itn)) {
            return Err(String::from("body must be terminated with a `yield` operation of the tensor element type"));
        }
        Ok(())
    }
}

/// `tensor.parallel_insert_slice`：父 op 是 `scf.forall.in_parallel`、目标是 forall 的输出块参数（上游 `InParallelOp::verify`
/// 对着本 op 报），再同 `insert_slice`
pub struct ParallelInsertSlice;

impl ContextConstraint<(&ValueId, &ValueId, &Attr, &Attr, &Attr)> for ParallelInsertSlice {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (source, dest, so, ss, st): (&ValueId, &ValueId, &Attr, &Attr, &Attr)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(parent) = ssa.op(op).parent_op().filter(|p| ssa.op(*p).is::<scf::InParallelOp>()) else {
            return Err(String::from("expected InParallelOpInterface parent"));
        };
        if let Some(forall) = ssa.op(parent).parent_op().and_then(|f| ssa.op(f).get::<scf::ForallOp>()) {
            let rank = Const::ints_of(itn, forall.static_step).map_or(0, |v| v.len());
            let body = ssa.region(forall.region).blocks().first().map_or(&[][..], |b| ssa.block(*b).args());
            if !body.get(rank..).is_some_and(|outs| outs.contains(dest)) {
                return Err(String::from("may only insert into an output block argument"));
            }
        }
        TensorTy::slice(itn, ssa.value(*dest).ty(), ssa.value(*source).ty(), *so, *ss, *st)
    }
}

/// `tensor.pad`：`PadOp::verifyRegions`
pub struct PadBody;

impl ContextConstraint<(&RegionId, Ty)> for PadBody {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (region, result): (&RegionId, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(&b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        let rank = TensorTy::dims(itn, result).map_or(0, |d| d.len());
        let args = ssa.block(b).args();
        if args.len() != rank {
            return Err(format!("expected the block to have {rank} arguments"));
        }
        if let Some(i) = args.iter().position(|a| ssa.value(*a).ty() != Ty::INDEX) {
            return Err(format!("expected block argument {} to be an index", i + 1));
        }
        let yielded = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<YieldOp>()).map(|y| ssa.value(y.value).ty());
        if yielded.is_some_and(|t| t != Shaped::elem_of(result, itn)) {
            return Err(String::from("expected yield type to match shape element type"));
        }
        Ok(())
    }
}
