use super::*;

#[mlir::op(
    "tensor.yield",
    format = "$value attr-dict `:` type($value)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    pub value: ValueId,
}
