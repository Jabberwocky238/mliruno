use super::*;

#[mlir::op(
    "memref.rank",
    format = "$memref attr-dict `:` type($memref)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct RankOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
