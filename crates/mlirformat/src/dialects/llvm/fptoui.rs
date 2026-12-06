use super::*;

#[mlir::op(
    "llvm.fptoui",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct FPToUIOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
