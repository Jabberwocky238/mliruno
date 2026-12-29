use super::*;

/// `vpmadd52luq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpmadd52luq_rrm",
    asmfmt = "{vex} vpmadd52luq $dst:xmm1, $src2:xmm2, $addr:m128 \
        | {vex} vpmadd52luq $dst:ymm1, $src2:ymm2, $addr:m256 \
        | vpmadd52luq $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m64bcst \
        | vpmadd52luq $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m64bcst \
        | vpmadd52luq $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m64bcst",
    mcfmt = "VEX.128.66.0F38.W1(src2) B4 /r({dst, src1}, addr) \
        | VEX.256.66.0F38.W1(src2) B4 /r({dst, src1}, addr) \
        | EVEX.128.66.0F38.W1(src2) B4 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W1(src2) B4 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W1(src2) B4 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpmadd52luqRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
