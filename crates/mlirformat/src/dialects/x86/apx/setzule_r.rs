use super::*;

/// `setzule`（寄存器）
#[mlir::op(
    "x86.setzule_r",
    asmfmt = "setzule $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4E /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzuleR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
