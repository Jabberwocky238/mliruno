use super::*;

/// `setbe`（寄存器）
#[mlir::op(
    "x86.setbe_evex_r",
    asmfmt = "{evex} setbe $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 46 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetbeEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
