use super::*;

/// `vfpclasspd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfpclasspd_rri",
    asmfmt = "vfpclasspd $dst:k1 {k1}, $src1:xmm2, $imm:imm8 \
        | vfpclasspd $dst:k1 {k1}, $src1:ymm2, $imm:imm8 \
        | vfpclasspd $dst:k1 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W1 66 /r(dst, src1) ib(imm) \
        | EVEX.256.66.0F3A.W1 66 /r(dst, src1) ib(imm) \
        | EVEX.512.66.0F3A.W1 66 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclasspdRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
