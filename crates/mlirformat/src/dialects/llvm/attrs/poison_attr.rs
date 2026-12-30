use crate::mlir;

/// `#llvm.poison`：`llvm.mlir.poison` 折叠出的值（与 `#ub.poison` 不同）
#[mlir::attr(
    "llvm.poison",
    format = ""
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoisonAttr;
