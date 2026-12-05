//! `empty-tensor-to-alloc-tensor` (upstream `EmptyTensorToAllocTensor.cpp`): each `tensor.empty`
//! becomes a `bufferization.alloc_tensor` of its type and dynamic sizes

use alloc::vec::Vec;
use mlircontext::{Contains, Error, OpId, SSA};
use mlirformat::{bufferization, tensor};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// `EmptyTensorLoweringPattern`
pub struct EmptyTensorLoweringPattern;

impl<'a, O: mlirformat::Registry<'a> + Contains<tensor::EmptyOp<'a>> + Contains<bufferization::AllocTensorOp<'a>>> Pattern<'a, O> for EmptyTensorLoweringPattern {
    const NAME: &'static str = "EmptyTensorLoweringPattern";

    fn matches(op: &O) -> bool {
        Contains::<tensor::EmptyOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let e = tensor::EmptyOp::parts(rw.ssa(), op);
        let parts = bufferization::AllocTensorOpParts { dynamic_sizes: e.dynamic_sizes, copy: Vec::new(), size_hint: Vec::new(), dynamic_sizes_ty: mlircontext::Type::Index, size_hint_ty: mlircontext::Type::Index, result: e.result };
        rw.replace_with(op, bufferization::AllocTensorOp::default(), bufferization::AllocTensorOp::state(parts, Vec::new(), None));
        true
    }
}

/// `empty-tensor-to-alloc-tensor`, on any op
pub struct EmptyTensorToAllocTensor;

impl<'a, O: Rewrites<'a> + mlirformat::Registry<'a> + Contains<tensor::EmptyOp<'a>> + Contains<bufferization::AllocTensorOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for EmptyTensorToAllocTensor {
    const NAME: &'static str = "empty-tensor-to-alloc-tensor";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (EmptyTensorLoweringPattern, ())> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
