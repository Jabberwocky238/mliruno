//! `amdgpu.gather_to_lds`: its canonicalization pattern (upstream `FoldGatherToLDSOfCast`): a source
//! or destination that is a foldable `memref.cast` is the cast's source

use mlircontext::{Contains, OpId, Part};
use mlirformat::{amdgpu::GatherToLDSOp, memref};

use super::_canonicalize::{def_of, AmdgpuRegistry};
use crate::analysis::memref_cast_foldable;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldGatherToLdsOfCast`
pub struct FoldGatherToLdsOfCast;

impl<'a, O: AmdgpuRegistry<'a> + Contains<GatherToLDSOp<'a>> + Contains<memref::CastOp<'a>>> Pattern<'a, O> for FoldGatherToLdsOfCast {
    const NAME: &'static str = "FoldGatherToLdsOfCast";

    fn matches(op: &O) -> bool {
        Contains::<GatherToLDSOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let uncast = |v| {
            let cast = def_of::<O, memref::CastOp<'a>>(b, v)?;
            let src = b.operand(cast, 0);
            memref_cast_foldable(b.value_type(src), b.value_type(v)).then_some(src)
        };
        let (src, dst) = (GatherToLDSOp::src(b, op), GatherToLDSOp::dst(b, op));
        let (new_src, new_dst) = (uncast(src), uncast(dst));
        if new_src.is_none() && new_dst.is_none() {
            return false;
        }
        // the groups as declared: src (0), srcIndices (1), dst (2), dstIndices (3)
        let (at_src, at_dst) = (b.group_range(op, Part::Operands, 0).start, b.group_range(op, Part::Operands, 2).start);
        if let Some(v) = new_src {
            rw.set_operand(op, at_src, v);
        }
        if let Some(v) = new_dst {
            rw.set_operand(op, at_dst, v);
        }
        true
    }
}

impl<'a, O: AmdgpuRegistry<'a> + Contains<GatherToLDSOp<'a>> + Contains<memref::CastOp<'a>>> Canonicalize<'a, O> for GatherToLDSOp<'a> {
    type Patterns = (FoldGatherToLdsOfCast, ());
}
