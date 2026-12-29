use super::*;

/// `pmulhuw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmulhuw_xx",
    asmfmt = "pmulhuw $dst:mm1, $src2:mm2",
    mcfmt = "0F E4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhuwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
