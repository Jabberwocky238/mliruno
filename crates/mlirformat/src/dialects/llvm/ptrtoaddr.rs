use super::*;

#[mlir::op(
    "llvm.ptrtoaddr",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct PtrToAddrOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
