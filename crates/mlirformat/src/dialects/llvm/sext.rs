use super::*;

#[mlir::op(
    "llvm.sext",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SExtOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
