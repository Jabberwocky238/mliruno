use super::*;

/// `setbe`（寄存器）
#[mlir::op(
    "x86.setbe_r",
    asmfmt = "setbe $dst:r8",
    mcfmt = "0F 96 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetbeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
