use super::*;

/// `vpcmpeqd`（掩码寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmpeqd_krm",
    asmfmt = "vpcmpeqd $dst:k1 {k1}, $src1:xmm2, $addr:m128/m32bcst \
        | vpcmpeqd $dst:k1 {k1}, $src1:ymm2, $addr:m256/m32bcst \
        | vpcmpeqd $dst:k1 {k1}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.0F.W0(src1) 76 /r(dst, addr) \
        | EVEX.256.66.0F.W0(src1) 76 /r(dst, addr) \
        | EVEX.512.66.0F.W0(src1) 76 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpeqdKrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
