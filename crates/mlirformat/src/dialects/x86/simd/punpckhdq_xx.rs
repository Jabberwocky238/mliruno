use super::*;

/// `punpckhdq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpckhdq_xx",
    asmfmt = "punpckhdq $dst:mm1, $src2:mm2",
    mcfmt = "0F 6A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhdqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
