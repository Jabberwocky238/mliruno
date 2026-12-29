use super::*;

/// `setzug`（寄存器）
#[mlir::op(
    "x86.setzug_r",
    asmfmt = "setzug $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4F /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzugR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
