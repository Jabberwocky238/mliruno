use super::*;

/// `setzus`（寄存器）
#[mlir::op(
    "x86.setzus_r",
    asmfmt = "setzus $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 48 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzusR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
