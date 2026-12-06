use super::*;

#[mlir::op(
    "llvm.mlir.poison",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct PoisonOp {
    pub res: Type<'static>,
}
