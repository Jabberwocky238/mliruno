use super::*;

/// `paddw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddw_xx",
    asmfmt = "paddw $dst:mm1, $src2:mm2",
    mcfmt = "0F FD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
