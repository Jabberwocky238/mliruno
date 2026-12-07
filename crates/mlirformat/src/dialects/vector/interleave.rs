use super::*;

#[mlir::op(
    "vector.interleave",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(lhs, rhs), NoMemoryEffect)
)]
pub struct InterleaveOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
