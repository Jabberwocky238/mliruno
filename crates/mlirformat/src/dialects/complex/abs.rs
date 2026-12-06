use super::*;

#[mlir::op(
    "complex.abs",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct AbsOp {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub ty: Type<'static>,
    #[dtype(map(ty, part_type))]
    pub result: Type<'static>,
}
