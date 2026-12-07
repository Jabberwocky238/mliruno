use super::*;

#[mlir::op(
    "math.fpowi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs) `,` type($rhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, result))
)]
pub struct FPowIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
