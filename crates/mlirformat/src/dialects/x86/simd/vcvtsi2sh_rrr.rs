use super::*;

/// `vcvtsi2sh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtsi2sh_rrr",
    asmfmt = "vcvtsi2sh $dst:xmm1, $src1:xmm2, $src2:r32 {er} \
        | vcvtsi2sh $dst:xmm1, $src1:xmm2, $src2:r64 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W0(src1) 2A /r(dst, src2) \
        | EVEX.LIG.F3.MAP5.W1(src1) 2A /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vcvtsi2shRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
