use super::*;

/// `setae`（寄存器）
#[mlir::op(
    "x86.setae_evex_r",
    asmfmt = "{evex} setae $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 43 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetaeEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
