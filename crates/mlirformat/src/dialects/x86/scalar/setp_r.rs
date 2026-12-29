use super::*;

/// `setp`（寄存器）
#[mlir::op(
    "x86.setp_r",
    asmfmt = "setp $dst:r8",
    mcfmt = "0F 9A /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetpR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
