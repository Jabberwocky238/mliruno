use super::*;

#[mlir::op("func.constant", format = "$value attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}
