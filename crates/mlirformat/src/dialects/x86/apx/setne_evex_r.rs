use super::*;

/// `setne`（寄存器）
#[mlir::op(
    "x86.setne_evex_r",
    asmfmt = "{evex} setne $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 45 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetneEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
