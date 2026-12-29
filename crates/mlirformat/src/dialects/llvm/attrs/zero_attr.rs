use crate::mlir;

/// `#llvm.zero`：全零的值
#[mlir::attr(
    "llvm.zero",
    format = ""
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeroAttr;
