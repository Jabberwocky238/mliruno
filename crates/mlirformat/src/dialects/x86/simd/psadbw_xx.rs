use super::*;

/// `psadbw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psadbw_xx",
    asmfmt = "psadbw $dst:mm1, $src2:mm2",
    mcfmt = "0F F6 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsadbwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
