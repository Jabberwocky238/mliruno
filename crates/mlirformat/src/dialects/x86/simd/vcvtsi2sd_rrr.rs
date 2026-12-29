use super::*;

/// `vcvtsi2sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsi2sd_rrr",
    asmfmt = "vcvtsi2sd $dst:xmm1, $src1:xmm2, $src2:r32 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $src2:r64 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $src2:r32 \
        | vcvtsi2sd $dst:xmm1, $src1:xmm2, $src2:r64 {er}",
    mcfmt = "VEX.LIG.F2.0F.W0(src1) 2A /r(dst, src2) \
        | VEX.LIG.F2.0F.W1(src1) 2A /r(dst, src2) \
        | EVEX.LIG.F2.0F.W0(src1) 2A /r(dst, src2) \
        | EVEX.LIG.F2.0F.W1(src1) 2A /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vcvtsi2sdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
