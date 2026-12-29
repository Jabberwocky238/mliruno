use super::*;

/// `kortestq`（寄存器、寄存器）
#[mlir::op(
    "x86.kortestq_rr",
    asmfmt = "kortestq $src1:k1, $src2:k2",
    mcfmt = "VEX.128.0F.W1 98 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KortestqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
