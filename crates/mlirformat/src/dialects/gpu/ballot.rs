use super::*;

#[mlir::op(
    "gpu.ballot",
    format = "$predicate attr-dict `:` type($result)",
    traits(NoMemoryEffect)
)]
pub struct BallotOp {
    #[dtype(is = i1)]
    pub predicate: ValueId,
    pub result: Type<'static>,
}
