use super::*;

/// `setzuns`（寄存器）
#[mlir::op(
    "x86.setzuns_r",
    asmfmt = "setzuns $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 49 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzunsR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
