use super::*;

#[mlir::op("index.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    #[attr(int = "index")]
    pub value: i64,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
