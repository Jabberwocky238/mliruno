use super::*;

#[mlir::op(
    "gpu.ballot",
    format = "$predicate attr-dict `:` type($result)",
    results(result),
    traits(NoMemoryEffect)
)]
pub struct BallotOp {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'static>,
    pub result: Type<'static>,
}
