use super::*;

/// Return a logical AND of all witnesses
#[mlir::op(
    "shape.assuming_all",
    format = "$inputs attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, AssumingAllInputs(inputs), AnyTypeOf<Shape_WitnessType>(inputs, result))
)]
pub struct AssumingAllOp {
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'static>,
}
