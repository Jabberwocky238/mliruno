use super::*;

/// `vpsrldq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpsrldq_rri",
    asmfmt = "vpsrldq $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vpsrldq $dst:ymm1, $src1:ymm2, $imm:imm8 \
        | vpsrldq $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vpsrldq $dst:ymm1, $src1:ymm2, $imm:imm8 \
        | vpsrldq $dst:zmm1, $src1:zmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(dst) 73 /3(src1) ib(imm) \
        | VEX.256.66.0F.WIG(dst) 73 /3(src1) ib(imm) \
        | EVEX.128.66.0F.W0(dst) 73 /3(src1) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 73 /3(src1) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 73 /3(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VpsrldqRri {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
