use crate::mlir;

/// 上游 `LoadCacheModifierKind`：`#nvvm<load_cache_modifier ca>`
#[mlir::attr(
    "nvvm.load_cache_modifier",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LoadCacheModifierKind {
    ca,
    cg,
    cs,
    lu,
    cv,
}
