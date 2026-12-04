//! `gpu.memcpy`: its fold (memref casts of its operands) and its canonicalization pattern
//! (upstream `EraseTrivialCopyOp`): a copy into a buffer that is only allocated and freed goes

use mlircontext::{Contains, EffectKind, OpId, SSA};
use mlirformat::gpu::MemcpyOp;

use super::_canonicalize::{fold_memref_cast, single, GpuRegistry};
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: GpuRegistry<'a>> Fold<'a, O> for MemcpyOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_memref_cast(ssa, op)
    }
}

/// `EraseTrivialCopyOp`
pub struct EraseTrivialCopyOp;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for EraseTrivialCopyOp {
    const NAME: &'static str = "EraseTrivialCopyOp";

    fn matches(op: &O) -> bool {
        Contains::<MemcpyOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (deps, dst) = (MemcpyOp::async_dependencies(b, op).to_vec(), MemcpyOp::dst(b, op));
        let Some(def) = b.defining_op(dst) else { return false };
        if !single(b, def, EffectKind::Allocate, dst) || b.uses(dst).iter().any(|u| u.op != op && !single(b, u.op, EffectKind::Free, dst)) {
            return false;
        }
        let token = !b.results(op).is_empty();
        if deps.len() > 1 || deps.is_empty() == token {
            return false;
        }
        rw.replace_op(op, &deps);
        true
    }
}

impl<'a, O: GpuRegistry<'a>> Canonicalize<'a, O> for MemcpyOp<'a> {
    type Patterns = (EraseTrivialCopyOp, ());
}
