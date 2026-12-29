use super::*;

/// `pmulhrw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmulhrw_rr",
    asmfmt = "pmulhrw $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) B7"
)]
#[derive(PartialEq)]
pub struct PmulhrwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
