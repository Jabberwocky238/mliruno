use super::*;

/// `vcvtsi2ss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsi2ss_rrr",
    asmfmt = "vcvtsi2ss $dst:xmm1, $src1:xmm2, $src2:r32 \
        | vcvtsi2ss $dst:xmm1, $src1:xmm2, $src2:r64 \
        | vcvtsi2ss $dst:xmm1, $src1:xmm2, $src2:r32 {er} \
        | vcvtsi2ss $dst:xmm1, $src1:xmm2, $src2:r64 {er}",
    mcfmt = "VEX.LIG.F3.0F.W0(src1) 2A /r(dst, src2) \
        | VEX.LIG.F3.0F.W1(src1) 2A /r(dst, src2) \
        | EVEX.LIG.F3.0F.W0(src1) 2A /r(dst, src2) \
        | EVEX.LIG.F3.0F.W1(src1) 2A /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vcvtsi2ssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
