use crate::mlir;

/// 上游 `MemScope`：`#xevm.mem_scope<lane>`
#[mlir::attr(
    "xevm.mem_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemScope {
    lane,
    subgroup,
    workgroup,
    cluster,
    device,
    system,
}
