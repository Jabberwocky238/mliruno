use super::*;

#[mlir::op("ub.poison", format = "attr-dict (`<` $value^ `>`)? `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct PoisonOp<'a> {
    #[attr(dialect = "ub.poison", default = "")]
    pub value: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
