use super::*;

/// `punpckldq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.punpckldq_xx",
    asmfmt = "punpckldq $dst:mm1, $src2:mm2",
    mcfmt = "0F 62 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckldqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
