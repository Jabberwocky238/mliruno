use super::*;

/// `setge`（寄存器）
#[mlir::op(
    "x86.setge_r",
    asmfmt = "setge $dst:r8",
    mcfmt = "0F 9D /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetgeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
