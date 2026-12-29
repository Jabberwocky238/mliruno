use super::*;

/// `pextrw`（通用寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pextrw_gri",
    asmfmt = "pextrw $dst:r32, $src1:xmm2, $imm:imm8 \
        | pextrw $dst:r32, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F C5 /r(dst, src1) ib(imm) \
        | 66 0F 3A 15 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PextrwGri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
