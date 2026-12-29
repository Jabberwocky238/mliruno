use super::*;

/// `vfpclassph`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclassph_rmi",
    asmfmt = "vfpclassph $dst:k1 {k1}, $addr:m128/m16bcst, $imm:imm8 \
        | vfpclassph $dst:k1 {k1}, $addr:m256/m16bcst, $imm:imm8 \
        | vfpclassph $dst:k1 {k1}, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.256.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.512.0F3A.W0 66 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassphRmi {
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
