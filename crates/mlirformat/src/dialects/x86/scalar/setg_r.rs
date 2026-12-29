use super::*;

/// `setg`（寄存器）
#[mlir::op(
    "x86.setg_r",
    asmfmt = "setg $dst:r8",
    mcfmt = "0F 9F /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetgR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
