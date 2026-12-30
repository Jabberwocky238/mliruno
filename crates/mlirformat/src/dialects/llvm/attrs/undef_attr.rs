use crate::mlir;

/// `#llvm.undef`：`llvm.mlir.undef` 折叠出的值
#[mlir::attr(
    "llvm.undef",
    format = ""
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndefAttr;
