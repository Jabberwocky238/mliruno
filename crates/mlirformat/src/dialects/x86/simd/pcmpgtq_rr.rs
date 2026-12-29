use super::*;

/// `pcmpgtq`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpgtq_rr",
    asmfmt = "pcmpgtq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 37 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
