use super::*;

/// `tcmmrlfp16ps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcmmrlfp16ps_rrr",
    asmfmt = "tcmmrlfp16ps $dst:tmm1, $src2:tmm2, $src3:tmm3",
    mcfmt = "VEX.128.0F38.WIG(src3) 6C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Tcmmrlfp16psRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Tmm,
}
