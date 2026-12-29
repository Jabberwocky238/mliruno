use super::*;

/// `setzub`（寄存器）
#[mlir::op(
    "x86.setzub_r",
    asmfmt = "setzub $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 42 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzubR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
