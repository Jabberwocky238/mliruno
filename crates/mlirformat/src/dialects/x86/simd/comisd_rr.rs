use super::*;

/// `comisd`（寄存器、寄存器）
#[mlir::op(
    "x86.comisd_rr",
    asmfmt = "comisd $src1:xmm1, $src2:xmm2",
    mcfmt = "66 0F 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct ComisdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
