use super::*;

/// `wbnoinvd`（无操作数）
#[mlir::op(
    "x86.wbnoinvd",
    asmfmt = "wbnoinvd",
    mcfmt = "F3 0F 09"
)]
#[derive(PartialEq)]
pub struct Wbnoinvd {}
