use super::*;

#[mlir::op(
    "complex.im",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct ImOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    #[dtype(map(complex, part_type))]
    pub imaginary: Type<'static>,
}
