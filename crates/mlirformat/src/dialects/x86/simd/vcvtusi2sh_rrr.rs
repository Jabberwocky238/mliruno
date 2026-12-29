use super::*;

/// `vcvtusi2sh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtusi2sh_rrr",
    asmfmt = "vcvtusi2sh $dst:xmm1, $src1:xmm2, $src2:r32 {er} \
        | vcvtusi2sh $dst:xmm1, $src1:xmm2, $src2:r64 {er}",
    mcfmt = "EVEX.LIG.F3.MAP5.W0(src1) 7B /r(dst, src2) \
        | EVEX.LIG.F3.MAP5.W1(src1) 7B /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vcvtusi2shRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
