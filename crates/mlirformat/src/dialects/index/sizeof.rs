use super::*;

#[mlir::op("index.sizeof", format = "attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SizeOfOp<'a> {
    #[dtype(is = index)]
    pub result: Type<'a>,
}
