use super::*;

#[mlir::op(
    "llvm.xor",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct XOrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub res: Type<'static>,
}
