use super::*;

/// `push2`（寄存器、寄存器）
#[mlir::op(
    "x86.push2_rr",
    asmfmt = "push2 $src1:r64, $src2:r64",
    mcfmt = "EVEX.128.MAP4.W0.ND(src1) FF /6(src2)"
)]
#[derive(PartialEq)]
pub struct Push2Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rsp: ValueId,
    #[dtype]
    pub rsp_out: Gpr,
}
