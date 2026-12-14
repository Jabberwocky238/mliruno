use super::*;

#[mlir::op(
    "llvm.intr.vaend",
    format = "$arg_list attr-dict `:` qualified(type($arg_list))",
    traits(LLVM_AnyPointer(arg_list))
)]
pub struct VaEndOp {
    pub arg_list: ValueId,
}
