use crate::mlir;

/// 上游 `UWTableKind`：`#llvm.uwtableKind<none>`
#[mlir::attr(
    "llvm.uwtableKind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum UWTableKind {
    none,
    sync,
    #[case = "async"]
    async_,
}
