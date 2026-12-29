use super::*;

/// `setne`（寄存器）
#[mlir::op(
    "x86.setne_r",
    asmfmt = "setne $dst:r8",
    mcfmt = "0F 95 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetneR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
