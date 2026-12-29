use super::*;

/// `seta`（寄存器）
#[mlir::op(
    "x86.seta_r",
    asmfmt = "seta $dst:r8",
    mcfmt = "0F 97 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetaR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
