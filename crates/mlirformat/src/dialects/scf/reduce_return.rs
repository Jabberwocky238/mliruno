use super::*;

#[mlir::op(
    "scf.reduce.return",
    format = "$result attr-dict `:` type($result)",
    traits(Pure, IsTerminator),
    verify(HasParent(ReduceOp), ReduceReturnType(result))
)]
pub struct ReduceReturnOp {
    pub result: ValueId,
}
