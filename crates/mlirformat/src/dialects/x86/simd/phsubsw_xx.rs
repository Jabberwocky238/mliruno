use super::*;

/// `phsubsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.phsubsw_xx",
    asmfmt = "phsubsw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 07 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhsubswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
