use super::*;

#[mlir::op(
    "gpu.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(values))
)]
pub struct YieldOp {
    pub values: Vec<ValueId>,
}
