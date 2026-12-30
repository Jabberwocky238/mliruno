use alloc::string::String;

use crate::mlir;

/// 原样写进 C++ 的值：`#emitc.opaque<"NULL">`
#[mlir::attr(
    "emitc.opaque",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpaqueAttr {
    pub value: String,
}
