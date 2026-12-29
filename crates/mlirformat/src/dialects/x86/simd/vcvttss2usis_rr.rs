use super::*;

/// `vcvttss2usis`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttss2usis_rr",
    asmfmt = "vcvttss2usis $dst:r64, $src1:xmm2 {sae} \
        | vcvttss2usis $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.MAP5.W1 6C /r(dst, src1) \
        | EVEX.LIG.F3.MAP5.W0 6C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttss2usisRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
