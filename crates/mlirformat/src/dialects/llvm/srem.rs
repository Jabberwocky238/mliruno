use super::*;

#[mlir::op(
    "llvm.srem",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SRemOp {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    pub res: Type<'static>,
}
