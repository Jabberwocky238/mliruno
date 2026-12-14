use super::*;

/// Vote across thread group
#[mlir::op(
    "rocdl.ballot",
    format = "$pred attr-dict `:` type($res)",
    traits(I1(pred), LLVM_Type(res))
)]
pub struct BallotOp {
    #[dtype(is = i1)]
    pub pred: ValueId,
    pub res: Type<'static>,
}
