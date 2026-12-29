use super::*;

/// `seta`（寄存器）
#[mlir::op(
    "x86.seta_evex_r",
    asmfmt = "{evex} seta $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 47 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetaEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
