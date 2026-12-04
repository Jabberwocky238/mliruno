use super::*;

#[mlir::op("arith.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value)]
    pub result: Type<'a>,
}
