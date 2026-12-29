use super::*;

/// `vpermps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpermps_rrm",
    asmfmt = "vpermps $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vpermps $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst \
        | vpermps $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.256.66.0F38.W0(src1) 16 /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) 16 /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) 16 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermpsRrm {
    pub src1: ValueId,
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
