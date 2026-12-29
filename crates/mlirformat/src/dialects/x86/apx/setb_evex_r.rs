use super::*;

/// `setb`（寄存器）
#[mlir::op(
    "x86.setb_evex_r",
    asmfmt = "{evex} setb $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 42 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetbEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
