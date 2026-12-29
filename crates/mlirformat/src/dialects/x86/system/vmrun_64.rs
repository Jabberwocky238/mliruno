use super::*;

/// `vmrun`（无操作数）
#[mlir::op(
    "x86.vmrun",
    asmfmt = "vmrun",
    mcfmt = "0F 01 D8"
)]
#[derive(PartialEq)]
pub struct Vmrun64 {
    pub rax: ValueId,
}
