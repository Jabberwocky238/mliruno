use super::*;

#[mlir::op(
    "llvm.ptrtoint",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct PtrToIntOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
