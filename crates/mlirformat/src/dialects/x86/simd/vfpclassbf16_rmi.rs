use super::*;

/// `vfpclassbf16`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclassbf16_rmi",
    asmfmt = "vfpclassbf16 $dst:k1 {k1}, $addr:m128/m16bcst, $imm:imm8 \
        | vfpclassbf16 $dst:k1 {k1}, $addr:m256/m16bcst, $imm:imm8 \
        | vfpclassbf16 $dst:k1 {k1}, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.256.F2.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.512.F2.0F3A.W0 66 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfpclassbf16Rmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
