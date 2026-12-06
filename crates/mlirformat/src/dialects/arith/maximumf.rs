use super::*;

#[mlir::op(
    "arith.maximumf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MaximumF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmath"]
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
