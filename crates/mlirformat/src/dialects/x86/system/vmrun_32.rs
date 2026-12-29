use super::*;

/// `vmrun`（无操作数）
#[mlir::op(
    "x86.vmrun",
    asmfmt = "vmrun",
    mcfmt = "0F 01 D8 N.E."
)]
#[derive(PartialEq)]
pub struct Vmrun32 {
    pub eax: ValueId,
}
