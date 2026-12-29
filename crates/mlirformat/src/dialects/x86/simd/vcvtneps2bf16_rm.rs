use super::*;

/// `vcvtneps2bf16`（寄存器、内存）
#[mlir::op(
    "x86.vcvtneps2bf16_rm",
    asmfmt = "{vex} vcvtneps2bf16 $dst:xmm1, $addr:m128 \
        | {vex} vcvtneps2bf16 $dst:xmm1, $addr:m256 \
        | vcvtneps2bf16 $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtneps2bf16 $dst:xmm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtneps2bf16 $dst:ymm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "VEX.128.F3.0F38.W0 72 /r(dst, addr) \
        | VEX.256.F3.0F38.W0 72 /r(dst, addr) \
        | EVEX.128.F3.0F38.W0 72 /r(dst, addr) \
        | EVEX.256.F3.0F38.W0 72 /r(dst, addr) \
        | EVEX.512.F3.0F38.W0 72 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneps2bf16Rm {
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
