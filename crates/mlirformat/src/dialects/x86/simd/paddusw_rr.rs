use super::*;

/// `paddusw`（寄存器、寄存器）
#[mlir::op(
    "x86.paddusw_rr",
    asmfmt = "paddusw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PadduswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
