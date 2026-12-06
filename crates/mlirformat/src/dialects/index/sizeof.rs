use super::*;

/// 目标上 index 的位宽
#[mlir::op("index.sizeof", format = "attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct SizeOfOp {
    #[dtype(is = index)]
    pub result: Type<'static>,
}
