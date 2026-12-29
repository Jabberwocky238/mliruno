use crate::mlir;

/// `#llvm.zero`：全零的值
#[mlir::attr("llvm.zero")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeroAttr;
