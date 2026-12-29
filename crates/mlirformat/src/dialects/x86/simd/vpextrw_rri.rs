use super::*;

/// `vpextrw`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpextrw_rri",
    asmfmt = "vpextrw $dst:r32, $src1:xmm2, $imm:imm8 \
        | vpextrw $dst:r32, $src1:xmm2, $imm:imm8 \
        | vpextrw $dst:r32, $src1:xmm2, $imm:imm8 \
        | vpextrw $dst:r32, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG C5 /r(dst, src1) ib(imm) \
        | EVEX.128.66.0F.W0 C5 /r(dst, src1) ib(imm) \
        | VEX.128.66.0F3A.WIG 15 /r(src1, dst) ib(imm) \
        | EVEX.128.66.0F3A.W0 15 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpextrwRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
