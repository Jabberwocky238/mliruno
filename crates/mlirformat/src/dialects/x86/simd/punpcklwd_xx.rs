use super::*;

/// `punpcklwd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpcklwd_xx",
    asmfmt = "punpcklwd $dst:mm1, $src2:mm2",
    mcfmt = "0F 61 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpcklwdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
