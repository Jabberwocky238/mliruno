use super::*;

/// `packssdw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.packssdw_xx",
    asmfmt = "packssdw $dst:mm1, $src2:mm2",
    mcfmt = "0F 6B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PackssdwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
