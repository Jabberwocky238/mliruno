use super::*;

/// `comiss`（寄存器、寄存器）
#[mlir::op(
    "x86.comiss_rr",
    asmfmt = "comiss $src1:xmm1, $src2:xmm2",
    mcfmt = "0F 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct ComissRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
