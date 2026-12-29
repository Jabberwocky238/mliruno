use super::*;

/// `vmovupd`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovupd_rr",
    asmfmt = "vmovupd $dst:xmm1, $src1:xmm2 \
        | vmovupd $dst:ymm1, $src1:ymm2 \
        | vmovupd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovupd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovupd $dst:zmm1 {k1}{z}, $src1:zmm2 \
        | vmovupd $dst:xmm1, $src1:xmm2 \
        | vmovupd $dst:ymm1, $src1:ymm2 \
        | vmovupd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovupd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovupd $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "VEX.128.66.0F.WIG 10 /r(dst, src1) \
        | VEX.256.66.0F.WIG 10 /r(dst, src1) \
        | EVEX.128.66.0F.W1 10 /r(dst, src1) \
        | EVEX.256.66.0F.W1 10 /r(dst, src1) \
        | EVEX.512.66.0F.W1 10 /r(dst, src1) \
        | VEX.128.66.0F.WIG 11 /r(src1, dst) \
        | VEX.256.66.0F.WIG 11 /r(src1, dst) \
        | EVEX.128.66.0F.W1 11 /r(src1, dst) \
        | EVEX.256.66.0F.W1 11 /r(src1, dst) \
        | EVEX.512.66.0F.W1 11 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovupdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
