use super::*;

/// `vmcall`（无操作数）
#[mlir::op(
    "x86.vmcall",
    asmfmt = "vmcall",
    mcfmt = "0F 01 C1"
)]
#[derive(PartialEq)]
pub struct Vmcall {}
