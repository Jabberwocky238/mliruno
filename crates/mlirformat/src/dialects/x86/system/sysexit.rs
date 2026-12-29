use super::*;

/// `sysexit`（无操作数）
#[mlir::op(
    "x86.sysexit",
    asmfmt = "sysexit",
    mcfmt = "0F 35"
)]
#[derive(PartialEq)]
pub struct Sysexit {}
