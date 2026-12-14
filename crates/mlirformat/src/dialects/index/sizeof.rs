use super::*;

/// 目标上 index 的位宽
#[mlir::op(
    "index.sizeof",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Index(result))
)]
pub struct SizeOfOp {
    #[dtype(is = index)]
    pub result: Type<'static>,
}
