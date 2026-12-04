use super::*;

#[mlir::op("complex.neg", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct NegOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}
