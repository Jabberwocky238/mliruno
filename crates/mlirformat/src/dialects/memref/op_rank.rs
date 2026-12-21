use super::*;

#[mlir::op(
    "memref.rank",
    format = "$memref attr-dict `:` type($memref)",
    traits(Pure, AnyRankedOrUnrankedMemRef(memref), Index(result))
)]
pub struct RankOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}
