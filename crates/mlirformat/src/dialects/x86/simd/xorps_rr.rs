use super::*;

/// `xorps`（寄存器、寄存器）
#[mlir::op(
    "x86.xorps_rr",
    asmfmt = "xorps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 57 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct XorpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
