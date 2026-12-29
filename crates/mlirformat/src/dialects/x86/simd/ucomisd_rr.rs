use super::*;

/// `ucomisd`（寄存器、寄存器）
#[mlir::op(
    "x86.ucomisd_rr",
    asmfmt = "ucomisd $src1:xmm1, $src2:xmm2",
    mcfmt = "66 0F 2E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct UcomisdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
