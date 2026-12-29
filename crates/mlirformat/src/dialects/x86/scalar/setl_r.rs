use super::*;

/// `setl`（寄存器）
#[mlir::op(
    "x86.setl_r",
    asmfmt = "setl $dst:r8",
    mcfmt = "0F 9C /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetlR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
