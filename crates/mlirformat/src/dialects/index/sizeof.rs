use super::*;

#[mlir::op("index.sizeof", format = "attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Index]))]
pub struct SizeOfOp<'a> {
    #[dtype(is = index)]
    pub result: Type<'a>,
}
