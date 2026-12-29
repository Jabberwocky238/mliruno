use alloc::string::String;

use crate::mlir;

/// 原样写进 C++ 的类型名
#[mlir::ty(
    "emitc.opaque",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueType {
    pub value: String,
}
