use super::*;

/// `pmulhrsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmulhrsw_xx",
    asmfmt = "pmulhrsw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 0B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhrswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
