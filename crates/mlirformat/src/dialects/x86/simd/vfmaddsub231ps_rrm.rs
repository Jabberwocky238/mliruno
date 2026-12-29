use super::*;

/// `vfmaddsub231ps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vfmaddsub231ps_rrm",
    asmfmt = "vfmaddsub231ps $dst:xmm1, $src2:xmm2, $addr:m128 \
        | vfmaddsub231ps $dst:ymm1, $src2:ymm2, $addr:m256 \
        | vfmaddsub231ps $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst \
        | vfmaddsub231ps $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst \
        | vfmaddsub231ps $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.66.0F38.W0(src2) B6 /r({dst, src1}, addr) \
        | VEX.256.66.0F38.W0(src2) B6 /r({dst, src1}, addr) \
        | EVEX.128.66.0F38.W0(src2) B6 /r({dst, src1}, addr) \
        | EVEX.256.66.0F38.W0(src2) B6 /r({dst, src1}, addr) \
        | EVEX.512.66.0F38.W0(src2) B6 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfmaddsub231psRrm {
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
