use super::*;

/// `phsubw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.phsubw_xx",
    asmfmt = "phsubw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 05 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhsubwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
