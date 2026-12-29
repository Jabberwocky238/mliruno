use super::*;

/// `setzup`（寄存器）
#[mlir::op(
    "x86.setzup_r",
    asmfmt = "setzup $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4A /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzupR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
