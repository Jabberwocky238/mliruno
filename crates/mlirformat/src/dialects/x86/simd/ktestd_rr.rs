use super::*;

/// `ktestd`（寄存器、寄存器）
#[mlir::op(
    "x86.ktestd_rr",
    asmfmt = "ktestd $src1:k1, $src2:k2",
    mcfmt = "VEX.128.66.0F.W1 99 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KtestdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
