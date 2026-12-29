use super::*;

/// `kortestb`（寄存器、寄存器）
#[mlir::op(
    "x86.kortestb_rr",
    asmfmt = "kortestb $src1:k1, $src2:k2",
    mcfmt = "VEX.128.66.0F.W0 98 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KortestbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
