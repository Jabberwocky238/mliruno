use super::*;

/// `setzuge`（寄存器）
#[mlir::op(
    "x86.setzuge_r",
    asmfmt = "setzuge $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4D /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzugeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
