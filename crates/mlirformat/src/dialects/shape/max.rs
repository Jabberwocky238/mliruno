use super::*;

/// Elementwise maximum
#[mlir::op(
    "shape.max",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect)
)]
pub struct MaxOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
