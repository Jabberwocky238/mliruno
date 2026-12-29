use super::*;

/// `setzuo`（寄存器）
#[mlir::op(
    "x86.setzuo_r",
    asmfmt = "setzuo $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 40 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzuoR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
