use super::*;

/// `setns`（寄存器）
#[mlir::op(
    "x86.setns_r",
    asmfmt = "setns $dst:r8",
    mcfmt = "0F 99 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnsR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
