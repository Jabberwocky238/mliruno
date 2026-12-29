use super::*;

/// `vsqrtsd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsqrtsd_rrm",
    asmfmt = "vsqrtsd $dst:xmm1, $src1:xmm2, $addr:m64 \
        | vsqrtsd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m64",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 51 /r(dst, addr) \
        | EVEX.LIG.F2.0F.W1(src1) 51 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsqrtsdRrm {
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
