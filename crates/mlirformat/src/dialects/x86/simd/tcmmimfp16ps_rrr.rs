use super::*;

/// `tcmmimfp16ps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcmmimfp16ps_rrr",
    asmfmt = "tcmmimfp16ps $dst:tmm1, $src2:tmm2, $src3:tmm3",
    mcfmt = "VEX.128.66.0F38.W0(src3) 6C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Tcmmimfp16psRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Tmm,
}
