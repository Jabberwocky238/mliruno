use super::*;

/// `packuswb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.packuswb_xx",
    asmfmt = "packuswb $dst:mm1, $src2:mm2",
    mcfmt = "0F 67 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PackuswbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
