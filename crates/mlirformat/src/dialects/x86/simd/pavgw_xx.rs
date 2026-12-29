use super::*;

/// `pavgw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pavgw_xx",
    asmfmt = "pavgw $dst:mm1, $src2:mm2",
    mcfmt = "0F E3 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PavgwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
