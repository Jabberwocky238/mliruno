use super::*;

/// `kortestd`（寄存器、寄存器）
#[mlir::op(
    "x86.kortestd_rr",
    asmfmt = "kortestd $src1:k1, $src2:k2",
    mcfmt = "VEX.128.66.0F.W1 98 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KortestdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
