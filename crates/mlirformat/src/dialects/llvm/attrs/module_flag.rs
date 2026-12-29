use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::ModFlagBehavior;

/// 一项模块标志：`#llvm.mlir.module_flag<max, "PIE Level", 2 : i32>`
#[mlir::attr(
    "llvm.mlir.module_flag",
    format = "`<` $behavior `,` $key `,` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleFlag {
    pub behavior: ModFlagBehavior,
    pub key: String,
    pub value: Attr,
}
