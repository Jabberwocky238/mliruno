use super::*;

/// `setb`（寄存器）
#[mlir::op(
    "x86.setb_r",
    asmfmt = "setb $dst:r8",
    mcfmt = "0F 92 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetbR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
