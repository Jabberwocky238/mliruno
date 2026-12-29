use super::*;

/// `rdsspq`（寄存器）
#[mlir::op(
    "x86.rdsspq_r",
    asmfmt = "rdsspq $dst:r64",
    mcfmt = "F3 REX.W 0F 1E /1({dst, src1})"
)]
#[derive(PartialEq)]
pub struct RdsspqR {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
