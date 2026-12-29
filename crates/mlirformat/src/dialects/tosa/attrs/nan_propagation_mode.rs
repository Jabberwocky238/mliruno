use crate::mlir;

/// NaN 的传播方式（`#tosa.nan_mode<PROPAGATE>`）；缺省 `PROPAGATE`
#[mlir::attr(
    "tosa.nan_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum NanPropagationMode {
    PROPAGATE = 1,
    IGNORE = 2,
}
