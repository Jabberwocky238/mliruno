use super::*;

/// `phaddw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.phaddw_xx",
    asmfmt = "phaddw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 01 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhaddwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
