use crate::mlir;

/// 上游 `TailCallKind`：`#llvm.tailcallkind<none>`
#[mlir::attr(
    "llvm.tailcallkind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TailCallKind {
    none,
    notail = 3,
    musttail = 2,
    tail = 1,
}
