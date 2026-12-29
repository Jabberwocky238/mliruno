use super::*;

#[mlir::op(
    "sparse_tensor.yield",
    format = "$results attr-dict `:` type($results)",
    traits(Pure, IsTerminator, AnyType(results)),
    verify(HasParent(BinaryOp, UnaryOp, ReduceOp, SelectOp, ForeachOp))
)]
pub struct YieldOp {
    pub results: Vec<ValueId>,
}
