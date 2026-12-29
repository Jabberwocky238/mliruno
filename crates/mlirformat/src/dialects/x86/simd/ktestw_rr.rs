use super::*;

/// `ktestw`（寄存器、寄存器）
#[mlir::op(
    "x86.ktestw_rr",
    asmfmt = "ktestw $src1:k1, $src2:k2",
    mcfmt = "VEX.128.0F.W0 99 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KtestwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
