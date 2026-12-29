use super::*;

/// `pmaddubsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmaddubsw_xx",
    asmfmt = "pmaddubsw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 04 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaddubswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
