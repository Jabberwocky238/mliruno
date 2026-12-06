use super::*;

#[mlir::op(
    "complex.im",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(imaginary),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct ImOp {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub ty: Type<'static>,
    #[dtype(map(ty, part_type))]
    pub imaginary: Type<'static>,
}
