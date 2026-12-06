use super::*;

#[mlir::op(
    "tosa.yield",
    format = "$inputs attr-dict `:` type($inputs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct YieldOp {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'static>>,
}
