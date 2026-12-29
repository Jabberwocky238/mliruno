use super::*;

/// `vsubsd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsubsd_rrm",
    asmfmt = "vsubsd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vsubsd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 5C /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1(src1) 5C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsubsdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
