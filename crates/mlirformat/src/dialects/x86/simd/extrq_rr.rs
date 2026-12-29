use super::*;

/// `extrq`（寄存器、寄存器）
#[mlir::op(
    "x86.extrq_rr",
    asmfmt = "extrq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 79 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct ExtrqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
