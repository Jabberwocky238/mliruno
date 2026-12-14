use super::*;

#[mlir::op(
    "sparse_tensor.yield",
    format = "$results attr-dict `:` type($results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, AnyType(results), HasParent(BinaryOp, UnaryOp, ReduceOp, SelectOp, ForeachOp))
)]
pub struct YieldOp {
    pub results: Vec<ValueId>,
}
