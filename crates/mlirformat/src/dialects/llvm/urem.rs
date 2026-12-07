use super::*;

#[mlir::op(
    "llvm.urem",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct URemOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub res: Type<'static>,
}
