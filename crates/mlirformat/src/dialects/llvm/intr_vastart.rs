use super::*;

#[mlir::op(
    "llvm.intr.vastart",
    format = "$arg_list attr-dict `:` qualified(type($arg_list))",
    traits(LLVM_AnyPointer(arg_list))
)]
pub struct VaStartOp {
    pub arg_list: ValueId,
}
