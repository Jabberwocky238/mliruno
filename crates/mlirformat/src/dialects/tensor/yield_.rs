use super::*;

#[mlir::op(
    "tensor.yield",
    format = "$value attr-dict `:` type($value)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'static>,
}
