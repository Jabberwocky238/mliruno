use super::*;

#[mlir::op(
    "complex.re",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(real),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct ReOp {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub ty: Type<'static>,
    #[dtype(map(ty, part_type))]
    pub real: Type<'static>,
}
