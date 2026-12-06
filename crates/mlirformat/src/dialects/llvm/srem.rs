use super::*;

#[mlir::op(
    "llvm.srem",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SRemOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub res: Type<'static>,
}
