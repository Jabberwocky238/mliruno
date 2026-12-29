use super::*;

/// `seamret`（无操作数）
#[mlir::op(
    "x86.seamret",
    asmfmt = "seamret",
    mcfmt = "66 0F 01 CD"
)]
#[derive(PartialEq)]
pub struct Seamret {}
