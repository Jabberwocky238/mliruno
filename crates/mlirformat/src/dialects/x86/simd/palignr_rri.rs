use super::*;

/// `palignr`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.palignr_rri",
    asmfmt = "palignr $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 0F /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PalignrRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
