use crate::mlir;

/// 上游 `MFMANegModifier`：`#rocdl<mfma_neg_modifier neg_a>`
#[mlir::attr(
    "rocdl.mfma_neg_modifier",
    format = "$value",
    bits = "|",
    groups = false
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MFMANegModifier {
    none = 0,
    neg_a = 1,
    neg_b = 2,
    neg_c = 4,
}
