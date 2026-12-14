use super::*;

/// Return a logical AND of all witnesses
#[mlir::op(
    "shape.assuming_all",
    format = "$inputs attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, AssumingAllInputs(inputs))
)]
pub struct AssumingAllOp {
    pub inputs: Vec<ValueId>,
    pub result: Type<'static>,
}
