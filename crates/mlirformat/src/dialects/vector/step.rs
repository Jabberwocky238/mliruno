use super::*;

#[mlir::op(
    "vector.step",
    format = "attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct StepOp {
    pub result: Type<'static>,
}
