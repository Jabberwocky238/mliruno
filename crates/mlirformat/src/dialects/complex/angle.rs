use super::*;

#[mlir::op(
    "complex.angle",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct AngleOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    #[dtype(map(complex, part_type))]
    pub result: Type<'static>,
}
