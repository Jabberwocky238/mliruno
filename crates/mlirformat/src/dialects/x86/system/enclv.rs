use super::*;

/// `enclv`（无操作数）
#[mlir::op(
    "x86.enclv",
    asmfmt = "enclv",
    mcfmt = "0F 01 C0"
)]
#[derive(PartialEq)]
pub struct Enclv {}
