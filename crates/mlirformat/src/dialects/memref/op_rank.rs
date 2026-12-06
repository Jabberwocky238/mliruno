use super::*;

#[mlir::op(
    "memref.rank",
    format = "$memref attr-dict `:` type($memref)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct RankOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
