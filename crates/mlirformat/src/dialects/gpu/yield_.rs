use super::*;

#[mlir::op(
    "gpu.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'static>>,
}
