use super::*;

#[mlir::op(
    "llvm.mlir.poison",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct PoisonOp {
    pub res: Type<'static>,
}
