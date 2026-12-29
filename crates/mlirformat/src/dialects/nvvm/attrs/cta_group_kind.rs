use crate::mlir;

/// 上游 `CTAGroupKind`：`#nvvm.cta_group<cta_1>`
#[mlir::attr(
    "nvvm.cta_group",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CTAGroupKind {
    cta_1,
    cta_2,
}
