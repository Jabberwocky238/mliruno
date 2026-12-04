use super::*;

#[mlir::op("index.bool.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct BoolConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
