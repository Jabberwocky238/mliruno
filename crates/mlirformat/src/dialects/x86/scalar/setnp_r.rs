use super::*;

/// `setnp`（寄存器）
#[mlir::op(
    "x86.setnp_r",
    asmfmt = "setnp $dst:r8",
    mcfmt = "0F 9B /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnpR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
