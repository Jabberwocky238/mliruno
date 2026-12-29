use super::*;

/// `punpcklbw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpcklbw_xx",
    asmfmt = "punpcklbw $dst:mm1, $src2:mm2",
    mcfmt = "0F 60 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpcklbwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
