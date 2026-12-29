use super::*;

/// `palignr`（MMX 寄存器、MMX 寄存器、立即数）
#[mlir::op(
    "x86.palignr_xxi",
    asmfmt = "palignr $dst:mm1, $src2:mm2, $imm:imm8",
    mcfmt = "0F 3A 0F /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PalignrXxi {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
