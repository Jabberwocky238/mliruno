use super::*;

/// `seamops`（无操作数）
#[mlir::op(
    "x86.seamops",
    asmfmt = "seamops",
    mcfmt = "66 0F 01 CE"
)]
#[derive(PartialEq)]
pub struct Seamops {}
