use super::*;

#[mlir::op(
    "llvm.mlir.zero",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct ZeroOp {
    pub res: Type<'static>,
}
