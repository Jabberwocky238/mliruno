use super::*;

/// An operation that returns a statically known witness value
#[mlir::op(
    "shape.const_witness",
    format = "$passing attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, BoolAttr(passing), AnyTypeOf<Shape_WitnessType>(result))
)]
pub struct ConstWitnessOp {
    pub passing: Attribute<'static>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'static>,
}
