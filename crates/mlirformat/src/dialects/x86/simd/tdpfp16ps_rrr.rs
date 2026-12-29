use super::*;

/// `tdpfp16ps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tdpfp16ps_rrr",
    asmfmt = "tdpfp16ps $dst:tmm1, $src2:tmm2, $src3:tmm3",
    mcfmt = "VEX.128.F2.0F38.W0(src3) 5C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Tdpfp16psRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Tmm,
}
