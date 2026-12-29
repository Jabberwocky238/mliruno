use super::*;

/// `packsswb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.packsswb_xx",
    asmfmt = "packsswb $dst:mm1, $src2:mm2",
    mcfmt = "0F 63 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PacksswbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
