use super::*;

/// An operation that returns a statically known witness value
#[mlir::op(
    "shape.const_witness",
    format = "$passing attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct ConstWitnessOp {
    pub passing: Attribute<'static>,
    pub result: Type<'static>,
}
