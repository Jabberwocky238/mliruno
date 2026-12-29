use super::*;

/// `vcvttss2sis`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttss2sis_rr",
    asmfmt = "vcvttss2sis $dst:r64, $src1:xmm2 {sae} \
        | vcvttss2sis $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 6D /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 6D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttss2sisRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
