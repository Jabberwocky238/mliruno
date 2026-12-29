use super::*;

/// `bextr`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.bextr_rri",
    asmfmt = "bextr $dst:r32, $src1:r32, $imm:imm32 \
        | bextr $dst:r64, $src1:r64, $imm:imm64",
    mcfmt = "XOP.128.0A.W0 10 /r(dst, src1) id(imm) \
        | XOP.128.0A.W1 10 /r(dst, src1) id(imm)"
)]
#[derive(PartialEq)]
pub struct BextrRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
