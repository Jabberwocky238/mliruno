use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// `!llvm.func<ret (args, ...)>`
#[mlir::ty(
    "llvm.func",
    format = "`<` llvm_result($result) ` ` llvm_args($inputs, $variadic) `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmFunc {
    pub inputs: Vec<Ty>,
    /// 写成 `void` 的为 `None`
    pub result: Option<Ty>,
    pub variadic: bool,
}
