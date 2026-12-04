use mlirformat::{bufferization, tensor, Error};

use crate::{pass, Body, GreedyConfig, OpId, PatternSet, Rewriter, Run};

/// `empty-tensor-to-alloc-tensor` (EmptyTensorToAllocTensor.cpp): each `tensor.empty` becomes a
/// `bufferization.alloc_tensor` of its type and dynamic sizes
#[pass("empty-tensor-to-alloc-tensor")]
pub struct EmptyTensorToAllocTensor;

struct EmptyToAlloc;

#[crate::patterns]
impl EmptyToAlloc {
    #[rewrite(tensor::EmptyOp)]
    fn empty_tensor_lowering<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, e: tensor::EmptyOp<'a>) -> bool {
        rw.replace_by(op, bufferization::AllocTensorOp { dynamic_sizes: e.dynamic_sizes, result: e.result, ..Default::default() });
        true
    }
}

impl Run for EmptyTensorToAllocTensor {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut set = PatternSet::default();
        EmptyToAlloc::patterns(&mut set);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        Ok(())
    }
}
