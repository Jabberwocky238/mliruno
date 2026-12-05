//! `vector.create_mask`: its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::CreateMaskOp<'a> {
    type Patterns = (CreateMaskFolder, ());
}

// ---- canonicalization patterns ----

/// `CreateMaskFolder` (upstream's canonicalization pattern of the name)
pub struct CreateMaskFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for CreateMaskFolder {
    const NAME: &'static str = "CreateMaskFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::CreateMaskOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = b.result_ty(op);
        let (mut shape, mut scal) = vshape(&rt).unwrap_or_default();
        if shape.is_empty() {
            shape = vec![1];
            scal = vec![false];
        }
        let mut dims = Vec::new();
        for (i, v) in b.operands(op).to_vec().iter().enumerate() {
            if let Some(c) = b.const_index(*v) {
                if scal[i] && c >= 0 {
                    return false;
                }
                dims.push(c);
            } else if let Some(m) = vscale_multiplier(b, *v) {
                if m < shape[i] {
                    return false;
                }
                dims.push(m);
            } else {
                return false;
            }
        }
        for (d, s) in dims.iter_mut().zip(&shape) {
            *d = (*d).clamp(0, *s);
        }
        if dims.contains(&0) {
            dims = vec![0; dims.len()];
        }
        replace_by(rw, op, (vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims), ..Default::default() }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: rt }, Vec::new(), None)));
        true
    }
}
