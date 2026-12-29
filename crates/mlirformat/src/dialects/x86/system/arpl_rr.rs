use super::*;

/// `arpl`（寄存器、寄存器）
#[mlir::op(
    "x86.arpl_rr",
    asmfmt = "arpl $dst:r16, $src2:r16",
    mcfmt = "63 /r(src2, {dst, src1}) N.E."
)]
#[derive(PartialEq)]
pub struct ArplRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Gpr,
}
