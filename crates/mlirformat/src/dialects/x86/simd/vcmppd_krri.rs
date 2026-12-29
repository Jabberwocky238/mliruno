use super::*;

/// `vcmppd`（掩码寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmppd_krri",
    asmfmt = "vcmppd $dst:k1 {k1}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vcmppd $dst:k1 {k1}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vcmppd $dst:k1 {k1}, $src1:zmm2, $src2:zmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.66.0F.W1(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.256.66.0F.W1(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F.W1(src1) C2 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmppdKrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
