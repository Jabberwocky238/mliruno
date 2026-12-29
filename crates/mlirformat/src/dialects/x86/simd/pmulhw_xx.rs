use super::*;

/// `pmulhw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmulhw_xx",
    asmfmt = "pmulhw $dst:mm1, $src2:mm2",
    mcfmt = "0F E5 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
