use super::*;

/// `vfpclassps`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vfpclassps_rmi",
    asmfmt = "vfpclassps $dst:k1 {k1}, $addr:m128/m32bcst, $imm:imm8 \
        | vfpclassps $dst:k1 {k1}, $addr:m256/m32bcst, $imm:imm8 \
        | vfpclassps $dst:k1 {k1}, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0 66 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0 66 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclasspsRmi {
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
