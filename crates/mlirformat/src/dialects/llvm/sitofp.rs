use super::*;

#[mlir::op(
    "llvm.sitofp",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SIToFPOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
