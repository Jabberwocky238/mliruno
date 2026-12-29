use super::*;

/// `psubw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubw_xx",
    asmfmt = "psubw $dst:mm1, $src2:mm2",
    mcfmt = "0F F9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
