use super::*;

/// `movd`（通用寄存器、MMX 寄存器）
#[mlir::op(
    "x86.movd_gx",
    asmfmt = "movd $dst:r32, $src1:mm2",
    mcfmt = "0F 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovdGx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
