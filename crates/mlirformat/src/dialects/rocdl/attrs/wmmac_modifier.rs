use crate::mlir;

/// 上游 `WMMACModifier`：`#rocdl<wmma_c_modifier neg>`
#[mlir::attr(
    "rocdl.wmma_c_modifier",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMACModifier {
    none = 0,
    neg = 1,
    abs = 2,
    neg_abs = 3,
}
