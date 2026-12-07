use super::*;

#[mlir::op(
    "vector.step",
    format = "attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct StepOp {
    pub result: Type<'static>,
}
