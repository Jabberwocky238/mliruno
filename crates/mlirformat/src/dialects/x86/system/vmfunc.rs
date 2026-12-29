use super::*;

/// `vmfunc`（无操作数）
#[mlir::op(
    "x86.vmfunc",
    asmfmt = "vmfunc",
    mcfmt = "0F 01 D4"
)]
#[derive(PartialEq)]
pub struct Vmfunc {}
