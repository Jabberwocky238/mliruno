use super::*;

/// `psraw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psraw_xx",
    asmfmt = "psraw $dst:mm1, $src2:mm2",
    mcfmt = "0F E1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrawXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
