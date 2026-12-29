use super::*;

/// `vsqrtsd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsqrtsd_rrr",
    asmfmt = "vsqrtsd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vsqrtsd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 51 /r(dst, src2) \
        | EVEX.LIG.F2.0F.W1(src1) 51 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VsqrtsdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
