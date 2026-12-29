use super::*;

#[mlir::op(
    "tensor.yield",
    format = "$value attr-dict `:` type($value)",
    traits(Pure, IsTerminator, ReturnLike, AnyType(value)),
    verify(ParentOneOf(GenerateOp, PadOp))
)]
pub struct YieldOp {
    pub value: ValueId,
}
