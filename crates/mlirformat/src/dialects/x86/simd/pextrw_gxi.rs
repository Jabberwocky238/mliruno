use super::*;

/// `pextrw`（通用寄存器、MMX 寄存器、立即数）
#[mlir::op(
    "x86.pextrw_gxi",
    asmfmt = "pextrw $dst:r32, $src1:mm2, $imm:imm8",
    mcfmt = "0F C5 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PextrwGxi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Gpr,
}
