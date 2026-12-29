use super::*;

/// `vcvtsd2ss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsd2ss_rrr",
    asmfmt = "vcvtsd2ss $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vcvtsd2ss $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 {er}",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 5A /r(dst, src2) \
        | EVEX.LIG.F2.0F.W1(src1) 5A /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsd2ssRrr {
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
