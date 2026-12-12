use super::*;

#[mlir::op(
    "scf.reduce.return",
    format = "$result attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, HasParent(ReduceOp), ReduceReturnType(result))
)]
pub struct ReduceReturnOp {
    pub result: ValueId,
}
