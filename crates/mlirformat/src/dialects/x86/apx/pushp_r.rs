use super::*;

/// `pushp`（寄存器）
#[mlir::op(
    "x86.pushp_r",
    asmfmt = "pushp $src1:r64",
    mcfmt = "REX2 REX.W 50+rd(src1)"
)]
#[derive(PartialEq)]
pub struct PushpR {
    pub src1: ValueId,
    pub rsp: ValueId,
    #[dtype]
    pub rsp_out: Gpr,
}
