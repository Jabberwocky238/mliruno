use alloc::vec::Vec;

use crate::mlir;
use crate::dialects::llvm::ProfileCountType;

/// 函数的执行次数，与它的来历
#[mlir::attr(
    "llvm.function_entry_count",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct FunctionEntryCount {
    pub entry_count: u64,
    #[param(default)]
    pub count_type: ProfileCountType,
    #[param(default)]
    pub imports: Vec<u64>,
}
