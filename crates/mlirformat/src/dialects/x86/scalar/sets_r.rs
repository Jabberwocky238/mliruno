use super::*;

/// `sets`（寄存器）
#[mlir::op(
    "x86.sets_r",
    asmfmt = "sets $dst:r8",
    mcfmt = "0F 98 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetsR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
