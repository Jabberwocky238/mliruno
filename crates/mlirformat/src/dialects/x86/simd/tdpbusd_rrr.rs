use super::*;

/// `tdpbusd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tdpbusd_rrr",
    asmfmt = "tdpbusd $dst:tmm1, $src2:tmm2, $src3:tmm3",
    mcfmt = "VEX.128.66.0F38.W0(src3) 5E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct TdpbusdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Tmm,
}
