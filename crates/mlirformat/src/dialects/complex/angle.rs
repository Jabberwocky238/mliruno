use super::*;

#[mlir::op("complex.angle", format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects(), ods("fastmath" = C::Dialect("arith.fastmath")), kinds(results = [K::Float]))]
pub struct AngleOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}
