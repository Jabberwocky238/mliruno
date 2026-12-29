use super::*;

/// `vmlaunch`（无操作数）
#[mlir::op(
    "x86.vmlaunch",
    asmfmt = "vmlaunch",
    mcfmt = "0F 01 C2"
)]
#[derive(PartialEq)]
pub struct Vmlaunch {}
