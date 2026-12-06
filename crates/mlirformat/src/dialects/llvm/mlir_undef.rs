use super::*;

#[mlir::op(
    "llvm.mlir.undef",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct UndefOp {
    pub res: Type<'static>,
}
