use super::*;

#[mlir::op(
    "tensor.yield",
    format = "$value attr-dict `:` type($value)",
    traits(Pure, IsTerminator, ReturnLike, ParentOneOf(GenerateOp, PadOp), AnyType(value))
)]
pub struct YieldOp {
    pub value: ValueId,
}
