use super::*;

/// `vpermpd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpermpd_rmi",
    asmfmt = "vpermpd $dst:ymm1, $addr:m256, $imm:imm8 \
        | vpermpd $dst:ymm1 {k1}{z}, $addr:m256/m64bcst, $imm:imm8 \
        | vpermpd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W1 01 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W1 01 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1 01 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermpdRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
