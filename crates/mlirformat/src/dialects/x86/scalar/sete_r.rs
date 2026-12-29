use super::*;

/// `sete`（寄存器）
#[mlir::op(
    "x86.sete_r",
    asmfmt = "sete $dst:r8",
    mcfmt = "0F 94 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SeteR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
