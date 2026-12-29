use crate::mlir;

/// 不带尖括号的枚举 `#t<mode fast>`
#[mlir::attr(
    "t.mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Mode {
    fast,
    slow,
}
