use super::*;

/// `phaddd`（寄存器、寄存器）
#[mlir::op(
    "x86.phaddd_rr",
    asmfmt = "phaddd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 02 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhadddRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
