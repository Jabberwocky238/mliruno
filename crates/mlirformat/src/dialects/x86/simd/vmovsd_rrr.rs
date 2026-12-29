use super::*;

/// `vmovsd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vmovsd_rrr",
    asmfmt = "vmovsd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vmovsd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vmovsd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vmovsd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) 10 /r(dst, src2) \
        | EVEX.LIG.F2.0F.W1(src1) 10 /r(dst, src2) \
        | VEX.LIG.F2.0F.WIG(src1) 11 /r(src2, dst) \
        | EVEX.LIG.F2.0F.W1(src1) 11 /r(src2, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovsdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
