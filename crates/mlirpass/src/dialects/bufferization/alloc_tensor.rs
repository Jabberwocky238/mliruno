//! `bufferization.alloc_tensor`: its canonicalization patterns (upstream
//! `AllocTensorOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Shaped, Type, ValueId};
use mlirformat::{bufferization, tensor};

use super::_canonicalize::{const_int, def_of, BufferizationRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::AllocTensorOp<'a> {
    type Patterns = (FoldDimOfAllocTensorOp, (ReplaceStaticShapeDims, ()));
}

/// A `tensor.dim` of a dynamic dimension of an `alloc_tensor` (of no copy) the size it was given.
/// TODO (phase 4): one of a copy, the dim of the copy (upstream `tensor::getMixedSize`)
pub struct FoldDimOfAllocTensorOp;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for FoldDimOfAllocTensorOp {
    const NAME: &'static str = "FoldDimOfAllocTensorOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(a) = def_of::<O, bufferization::AllocTensorOp<'a>>(b, b.operand(op, 0)) else { return false };
        let Some(i) = const_int(b, b.operand(op, 1)) else { return false };
        let parts = bufferization::AllocTensorOp::parts(b, a);
        if !parts.copy.is_empty() {
            return false;
        }
        let dims = parts.result.dims().unwrap_or_default();
        let Some(d) = usize::try_from(i).ok().filter(|i| *i < dims.len()) else { return false };
        if dims[d] != Dim::DYNAMIC {
            return false;
        }
        let Some(&v) = parts.dynamic_sizes.get(dims[..d].iter().filter(|x| **x == Dim::DYNAMIC).count()) else { return false };
        rw.replace_op(op, &[v]);
        true
    }
}

/// Constant dynamic sizes of an `alloc_tensor` (of no copy) made static, a `tensor.cast` back
pub struct ReplaceStaticShapeDims;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for ReplaceStaticShapeDims {
    const NAME: &'static str = "ReplaceStaticShapeDims";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::AllocTensorOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let parts = bufferization::AllocTensorOp::parts(b, op);
        if !parts.copy.is_empty() {
            return false;
        }
        let ty = parts.result.clone();
        let Type::Shaped(t) = &ty else { return false };
        let mut shape = t.dims().unwrap_or_default();
        let mut dynamic: Vec<ValueId> = Vec::new();
        let mut sizes = parts.dynamic_sizes.iter();
        for d in shape.iter_mut() {
            if *d != Dim::DYNAMIC {
                continue;
            }
            let Some(&v) = sizes.next() else { return false };
            match const_int(b, v) {
                Some(c) if c >= 0 => *d = c,
                _ => dynamic.push(v),
            }
        }
        let new_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape.iter().map(|d| Dim::from(*d)).collect()), ..*t.clone() }));
        if new_ty == ty {
            return false;
        }
        let Some(old) = b.get::<bufferization::AllocTensorOp<'a>>(op).cloned() else { return false };
        let new = bufferization::AllocTensorOpParts { dynamic_sizes: dynamic, result: new_ty.clone(), ..parts };
        rw.set_before(op);
        let nv = rw.put(old, bufferization::AllocTensorOp::state(new, Vec::new(), None));
        let cast = tensor::CastOpParts { source: nv, source_ty: new_ty, dest: ty };
        let cv = rw.put(tensor::CastOp::default(), tensor::CastOp::state(cast, Vec::new(), None));
        rw.replace_op(op, &[cv]);
        true
    }
}
