use super::*;

/// `setnp`（寄存器）
#[mlir::op(
    "x86.setnp_evex_r",
    asmfmt = "{evex} setnp $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4B /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnpEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
