use crate::mlir;

/// 上游 `MemScopeKind`：`#nvvm.mem_scope<cta>`
#[mlir::attr(
    "nvvm.mem_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemScopeKind {
    cta,
    cluster,
    gpu,
    sys,
}
