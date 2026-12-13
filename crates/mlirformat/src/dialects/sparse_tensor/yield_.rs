use super::*;

#[mlir::op(
    "sparse_tensor.yield",
    format = "$results attr-dict `:` type($results)",
)]
pub struct YieldOp {
    pub results: Vec<ValueId>,
}
