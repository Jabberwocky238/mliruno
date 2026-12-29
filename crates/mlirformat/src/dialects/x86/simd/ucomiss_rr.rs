use super::*;

/// `ucomiss`（寄存器、寄存器）
#[mlir::op(
    "x86.ucomiss_rr",
    asmfmt = "ucomiss $src1:xmm1, $src2:xmm2",
    mcfmt = "0F 2E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct UcomissRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
