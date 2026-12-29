use super::*;

/// `vcvttss2usi`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttss2usi_rr",
    asmfmt = "vcvttss2usi $dst:r64, $src1:xmm2 {sae} \
        | vcvttss2usi $dst:r32, $src1:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.0F.W1 78 /r(dst, src1) \
        | EVEX.LIG.F3.0F.W0 78 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vcvttss2usiRr {
    pub src1: ValueId,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
