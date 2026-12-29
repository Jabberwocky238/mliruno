use super::*;

/// `movq`（通用寄存器、MMX 寄存器）
#[mlir::op(
    "x86.movq_gx",
    asmfmt = "movq $dst:r64, $src1:mm2",
    mcfmt = "REX.W 0F 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovqGx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
