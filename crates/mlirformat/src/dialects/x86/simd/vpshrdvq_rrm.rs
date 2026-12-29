use super::*;

/// `vpshrdvq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpshrdvq_rrm",
    asmfmt = "vpshrdvq $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m64bcst \
        | vpshrdvq $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m64bcst \
        | vpshrdvq $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.66.0F38.W1(src2) 73 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W1(src2) 73 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W1(src2) 73 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshrdvqRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
