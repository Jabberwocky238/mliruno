use super::*;

#[mlir::op(
    "scf.reduce.return",
    format = "$result attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct ReduceReturnOp {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'static>,
}
