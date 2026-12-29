use super::*;

/// `vcvtusi2sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtusi2sd_rrr",
    asmfmt = "vcvtusi2sd $dst:xmm1, $src1:xmm2, $src2:r32 \
        | vcvtusi2sd $dst:xmm1, $src1:xmm2, $src2:r64 {er}",
    mcfmt = "EVEX.LIG.F2.0F.W0(src1) 7B /r(dst, src2) \
        | EVEX.LIG.F2.0F.W1(src1) 7B /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct Vcvtusi2sdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
