use super::*;

/// `pmullw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmullw_xx",
    asmfmt = "pmullw $dst:mm1, $src2:mm2",
    mcfmt = "0F D5 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmullwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
