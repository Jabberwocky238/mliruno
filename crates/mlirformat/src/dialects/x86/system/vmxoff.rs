use super::*;

/// `vmxoff`（无操作数）
#[mlir::op(
    "x86.vmxoff",
    asmfmt = "vmxoff",
    mcfmt = "0F 01 C4"
)]
#[derive(PartialEq)]
pub struct Vmxoff {}
